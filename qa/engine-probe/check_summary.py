#!/usr/bin/env python3
"""Compare actual descriptive job output against independent base-R fixtures."""
import argparse
import json
import math
import re
import subprocess
import sys
from pathlib import Path

BASE_KEYS = ('n', 'missing', 'mean', 'sample_std_dev', 'standard_error_mean',
             'min', 'q1', 'median', 'q3', 'max', 'iqr')
EXTENDED_KEYS = ('skewness', 'excess_kurtosis', 'standard_error_skewness',
                 'standard_error_excess_kurtosis', 'mean_ci_95_lower', 'mean_ci_95_upper')
KEYS = BASE_KEYS + EXTENDED_KEYS
EXTENDED_REFERENCE_ID = 'joanes-gill-1998'


def select_cases(fixtures, requested):
    """Select all fixtures, or only explicitly named summary fixture files."""
    if requested is None:
        return sorted(fixtures.glob('summary_*.json'))
    if not requested or len(requested) != len(set(requested)):
        raise ValueError('explicit summary cases must be nonempty and unique')
    cases = []
    for name in requested:
        if Path(name).name != name or not re.fullmatch(r'summary_[0-9]+\.json', name):
            raise ValueError(f'invalid explicit summary fixture name: {name}')
        case = fixtures / name
        if not case.is_file():
            raise ValueError(f'explicit summary fixture is missing: {name}')
        cases.append(case)
    return cases


def finite(value):
    if isinstance(value, bool) or not isinstance(value, (int, float)):
        return False
    try:
        return math.isfinite(value)
    except OverflowError:
        return False


def extended_reference_enabled(catalog):
    """Require shape-moment comparisons only when the real catalog advertises them."""
    methods = catalog.get('methods') if isinstance(catalog, dict) else None
    if not isinstance(methods, list):
        raise ValueError('invalid engine catalog')
    matches = [method for method in methods
               if isinstance(method, dict) and method.get('id') == 'general.descriptives.summary']
    if len(matches) != 1:
        raise ValueError('summary must occur exactly once in the engine catalog')
    references = matches[0].get('references', [])
    if not isinstance(references, list):
        raise ValueError('summary catalog references must be an array')
    return any(isinstance(reference, dict) and reference.get('id') == EXTENDED_REFERENCE_ID
               for reference in references)


def compare(fixture, poll, require_extended=False):
    try:
        if fixture['method_id'] != 'general.descriptives.summary' or fixture['request']['method_id'] != fixture['method_id']:
            raise ValueError('fixture method mismatch')
        if fixture['request']['roles'] != {'variables': ['z']} or fixture['request']['options'] != {}:
            raise ValueError('fixture request differs from the supported adapter')
        data = fixture['dataset']['columns']['z']
        if not isinstance(data, list) or len(data) < 2 or any(v is not None and not finite(v) for v in data):
            raise ValueError('invalid input data')
        expected, tolerance = fixture['expected'], fixture['tolerance']
        if set(expected) != set(KEYS):
            raise ValueError('fixture expected fields mismatch')
        if any(not finite(expected[k]) for k in KEYS):
            raise ValueError('non-finite expected value')
        if any(not finite(tolerance[k]) or tolerance[k] < 0 for k in ('abs', 'rel')):
            raise ValueError('invalid tolerance')
        if expected['n'] != sum(v is not None for v in data) or expected['missing'] != sum(v is None for v in data):
            raise ValueError('fixture count does not match data')
        if not isinstance(poll, dict) or poll.get('state') != 'succeeded':
            raise ValueError('job did not succeed')
        result = poll['result']
        if result['method_id'] != fixture['method_id']:
            raise ValueError('result method mismatch')
        tables = [block for block in result['blocks'] if block.get('type') == 'table' and block.get('id') == 'descriptives.summary']
        if len(tables) != 1:
            raise ValueError('expected exactly one summary table')
        table = tables[0]
        columns = [col['key'] for col in table['columns']]
        extended_present = bool(set(EXTENDED_KEYS).intersection(columns))
        required = KEYS if require_extended or extended_present else BASE_KEYS
        if len(columns) != len(set(columns)) or not set(required + ('variable',)).issubset(columns):
            raise ValueError('missing or duplicate required columns')
        rows = table['rows']
        if len(rows) != 1 or not isinstance(rows[0], list) or len(rows[0]) != len(columns):
            raise ValueError('expected exactly one complete row')
        values = dict(zip(columns, rows[0]))
        if values['variable'] != 'z':
            raise ValueError('wrong variable')
        differences = {}
        for key in required:
            actual, reference = values[key], expected[key]
            if not finite(actual):
                differences[key] = {'actual': None, 'expected': reference, 'reason': 'invalid number'}
                continue
            delta = abs(actual - reference)
            bound = tolerance['abs'] + tolerance['rel'] * abs(reference)
            if not finite(delta) or not finite(bound):
                differences[key] = {'actual': actual, 'expected': reference, 'reason': 'numeric overflow'}
            elif delta > bound:
                differences[key] = {'actual': actual, 'expected': reference, 'delta': delta, 'tolerance': bound}
        return {'status': 'fail' if differences else 'pass', 'differences': differences}
    except (AttributeError, KeyError, TypeError, ValueError, IndexError) as exc:
        return {'status': 'fail', 'reason': str(exc)}


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('probe', type=Path)
    parser.add_argument('fixtures', type=Path)
    parser.add_argument('--output', type=Path, required=True)
    parser.add_argument('--catalog', type=Path,
                        help='Require extended moment checks only when the real catalog includes the reference marker')
    parser.add_argument('--cases', nargs='+', metavar='FIXTURE_NAME',
                        help='Run only these explicitly named summary fixtures; default is the complete set')
    args = parser.parse_args()
    try:
        cases = select_cases(args.fixtures, args.cases)
        if args.catalog is not None:
            catalog = json.loads(args.catalog.read_text(), parse_constant=lambda value: (_ for _ in ()).throw(ValueError(f'invalid JSON: {value}')))
        else:
            catalog_run = subprocess.run([str(args.probe.resolve())], capture_output=True, text=True,
                                         timeout=20, check=False)
            if catalog_run.returncode:
                raise ValueError(f'cannot read method catalog: {catalog_run.stderr[-1500:]}')
            catalog = json.loads(catalog_run.stdout, parse_constant=lambda value: (_ for _ in ()).throw(ValueError(f'invalid JSON: {value}')))
        require_extended = extended_reference_enabled(catalog)
    except (OSError, ValueError, subprocess.TimeoutExpired) as exc:
        print(f'Summary fixture/catalog selection failed: {exc}', file=sys.stderr)
        return 1
    if not cases:
        print('No summary fixtures found', file=sys.stderr)
        return 1
    reports = {}
    for case in cases:
        try:
            fixture = json.loads(case.read_text(), parse_constant=lambda v: (_ for _ in ()).throw(ValueError(f'invalid JSON: {v}')))
            process = subprocess.run([str(args.probe.resolve()), 'run-fixture', str(case.resolve())],
                                     input=json.dumps(fixture['request'], allow_nan=False), text=True,
                                     capture_output=True, timeout=20, check=False)
            if process.returncode:
                reports[case.name] = {'status': 'fail', 'reason': process.stderr[-2000:]}
            else:
                poll = json.loads(process.stdout, parse_constant=lambda v: (_ for _ in ()).throw(ValueError(f'invalid JSON: {v}')))
                reports[case.name] = compare(fixture, poll, require_extended=require_extended)
        except (subprocess.TimeoutExpired, KeyError, TypeError, ValueError, OSError) as exc:
            reports[case.name] = {'status': 'fail', 'reason': str(exc)}
    args.output.write_text(json.dumps(reports, indent=2, allow_nan=False) + '\n')
    failed = sum(item['status'] != 'pass' for item in reports.values())
    print(f'Summary/R: {len(reports)-failed}/{len(reports)} passed; extended shape moments {"required" if require_extended else "not advertised by catalog"}; report: {args.output}')
    for name, report in reports.items():
        if report['status'] != 'pass':
            print(f'{name}: {json.dumps(report, allow_nan=False)}')
    return int(failed != 0)


if __name__ == '__main__':
    sys.exit(main())
