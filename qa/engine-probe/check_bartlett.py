#!/usr/bin/env python3
"""Compare real-engine Bartlett output with independent base-R fixtures."""
import argparse
import json
import math
import re
import subprocess
import sys
from pathlib import Path

KEYS = ('statistic', 'df', 'p_value')
COLUMNS = ('variable', 'groups', 'n', 'missing', *KEYS)


def finite(value):
    return isinstance(value, (int, float)) and not isinstance(value, bool) and math.isfinite(value)


def select_cases(fixtures, requested):
    if requested is None:
        return sorted(fixtures.glob('bartlett_*.json'))
    if not requested or len(requested) != len(set(requested)):
        raise ValueError('explicit Bartlett cases must be nonempty and unique')
    cases = []
    for name in requested:
        if Path(name).name != name or not re.fullmatch(r'bartlett_[0-9]+\.json', name):
            raise ValueError(f'invalid explicit Bartlett fixture name: {name}')
        case = fixtures / name
        if not case.is_file():
            raise ValueError(f'explicit Bartlett fixture is missing: {name}')
        cases.append(case)
    return cases


def compare(fixture, poll):
    try:
        method_id = 'general.assumptions.bartlett'
        if fixture['method_id'] != method_id or fixture['request']['method_id'] != method_id:
            raise ValueError('fixture method mismatch')
        if fixture['request']['roles'] != {'dependent': ['value'], 'group': ['group']}:
            raise ValueError('fixture roles differ from the supported adapter')
        if fixture['request']['options'] != {'na_action': 'fail'}:
            raise ValueError('fixture options differ from the supported adapter')
        values, groups = fixture['dataset']['columns']['value'], fixture['dataset']['columns']['group']
        if not isinstance(values, list) or not isinstance(groups, list) or len(values) != len(groups):
            raise ValueError('invalid Bartlett fixture columns')
        if any(not finite(value) for value in values) or any(not isinstance(group, str) for group in groups):
            raise ValueError('invalid Bartlett fixture input')
        expected = fixture['expected']
        if set(expected) != set(KEYS) or any(not finite(expected[key]) for key in KEYS):
            raise ValueError('invalid expected fields')
        tolerance = fixture['tolerance']
        if any(not finite(tolerance[key]) or tolerance[key] < 0 for key in ('abs', 'rel')):
            raise ValueError('invalid comparison tolerance')
        if not isinstance(poll, dict) or poll.get('state') != 'succeeded':
            raise ValueError('Bartlett job did not succeed')
        result = poll['result']
        if result.get('method_id') != method_id:
            raise ValueError('result method mismatch')
        if result.get('options_effective', {}).get('na_action') != 'fail':
            raise ValueError('effective missing-value option mismatch')
        tables = [block for block in result.get('blocks', [])
                  if block.get('type') == 'table' and block.get('id') == 'assumptions.bartlett']
        if len(tables) != 1:
            raise ValueError('expected exactly one Bartlett result table')
        table = tables[0]
        keys = [column['key'] for column in table.get('columns', [])]
        if len(keys) != len(set(keys)) or set(keys) != set(COLUMNS):
            raise ValueError('missing, extra, or duplicate result columns')
        if len(table.get('rows', [])) != 1 or len(table['rows'][0]) != len(keys):
            raise ValueError('expected one complete Bartlett result row')
        actual = dict(zip(keys, table['rows'][0]))
        if actual['variable'] != 'value' or actual['groups'] != len(set(groups)):
            raise ValueError('wrong analysis variable or group count')
        if actual['n'] != len(values) or actual['missing'] != 0:
            raise ValueError('analysis counts do not match input')
        differences = {}
        for key in KEYS:
            observed, reference = actual[key], expected[key]
            if not finite(observed):
                differences[key] = {'actual': None, 'expected': reference, 'reason': 'invalid numeric output'}
                continue
            bound = tolerance['abs'] + tolerance['rel'] * abs(reference)
            delta = abs(observed - reference)
            if not finite(bound) or not finite(delta) or delta > bound:
                differences[key] = {'actual': observed, 'expected': reference, 'delta': delta, 'tolerance': bound}
        return {'status': 'fail' if differences else 'pass', 'differences': differences}
    except (AttributeError, KeyError, TypeError, ValueError, IndexError) as exc:
        return {'status': 'fail', 'reason': str(exc)}


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('probe', type=Path)
    parser.add_argument('fixtures', type=Path)
    parser.add_argument('--output', type=Path, required=True)
    parser.add_argument('--cases', nargs='+', metavar='FIXTURE_NAME')
    args = parser.parse_args()
    try:
        cases = select_cases(args.fixtures, args.cases)
    except (OSError, ValueError) as exc:
        print(f'Bartlett fixture selection failed: {exc}', file=sys.stderr)
        return 1
    if not cases:
        print('No Bartlett fixtures found', file=sys.stderr)
        return 1
    reports = {}
    for case in cases:
        try:
            fixture = json.loads(case.read_text(), parse_constant=lambda value: (_ for _ in ()).throw(ValueError(f'invalid JSON: {value}')))
            process = subprocess.run([str(args.probe.resolve()), 'run-fixture', str(case.resolve())],
                                     input=json.dumps(fixture['request'], allow_nan=False), text=True,
                                     capture_output=True, timeout=20, check=False)
            if process.returncode:
                reports[case.name] = {'status': 'fail', 'reason': process.stderr[-2000:]}
            else:
                poll = json.loads(process.stdout, parse_constant=lambda value: (_ for _ in ()).throw(ValueError(f'invalid JSON: {value}')))
                reports[case.name] = compare(fixture, poll)
        except (subprocess.TimeoutExpired, KeyError, TypeError, ValueError, OSError) as exc:
            reports[case.name] = {'status': 'fail', 'reason': str(exc)}
    args.output.write_text(json.dumps(reports, indent=2, allow_nan=False) + '\n', encoding='utf-8')
    failed = sum(item['status'] != 'pass' for item in reports.values())
    print(f'Bartlett/R: {len(reports)-failed}/{len(reports)} passed; report: {args.output}')
    for name, report in reports.items():
        if report['status'] != 'pass':
            print(f'{name}: {json.dumps(report, allow_nan=False)}')
    return int(failed != 0)


if __name__ == '__main__':
    sys.exit(main())
