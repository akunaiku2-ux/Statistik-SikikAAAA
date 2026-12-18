#!/usr/bin/env python3
"""Compare real CORE job output to independent R OLS fixtures, never invent SE."""
import argparse
import json
import math
import re
import subprocess
import sys
from pathlib import Path

KEYS = ('intercept', 'slope', 'residual_df', 'r_squared', 'intercept_se', 'slope_se')


def select_cases(fixtures, requested):
    """Select all fixtures, or only explicitly named OLS fixture files."""
    if requested is None:
        return sorted(fixtures.glob('ols_*.json'))
    if not requested or len(requested) != len(set(requested)):
        raise ValueError('explicit OLS cases must be nonempty and unique')
    cases = []
    for name in requested:
        if Path(name).name != name or not re.fullmatch(r'ols_[0-9]+\.json', name):
            raise ValueError(f'invalid explicit OLS fixture name: {name}')
        case = fixtures / name
        if not case.is_file():
            raise ValueError(f'explicit OLS fixture is missing: {name}')
        cases.append(case)
    return cases


def extract(result):
    if not isinstance(result, dict):
        raise ValueError('result must be an object')
    if result.get('method_id') != 'general.reg.ols':
        raise ValueError('result method_id does not match OLS request')
    tables = [b for b in result['blocks'] if b.get('type') == 'table']
    blocks = {b['id']: b for b in tables}
    if len(blocks) != len(tables):
        raise ValueError('duplicate table IDs')

    def rows_by_name(table, name_key):
        keys = [column['key'] for column in table['columns']]
        if len(keys) != len(set(keys)):
            raise ValueError('duplicate column keys')
        index = keys.index(name_key)
        rows = {}
        for row in table['rows']:
            if len(row) != len(keys) or row[index] in rows:
                raise ValueError('invalid or duplicate table row')
            rows[row[index]] = dict(zip(keys, row))
        return rows

    coefficients = rows_by_name(blocks['ols.coefficients'], 'term')
    fit = rows_by_name(blocks['ols.fit'], 'statistic')
    result_values = {'intercept': coefficients['(Intercept)']['estimate'],
                     'slope': coefficients['x']['estimate'],
                     'residual_df': fit['Residual degrees of freedom']['value'],
                     'r_squared': fit['R squared']['value']}
    # Only accept a named column supplied by the engine, not derived from R.
    for name, key in [('intercept_se', '(Intercept)'), ('slope_se', 'x')]:
        if 'standard_error' in coefficients[key]:
            result_values[name] = coefficients[key]['standard_error']
    return result_values


def finite_number(value):
    if isinstance(value, bool) or not isinstance(value, (int, float)):
        return False
    try:
        return math.isfinite(value)
    except OverflowError:
        return False


def compare(fixture, poll):
    if not isinstance(poll, dict):
        return {'status': 'fail', 'reason': 'job poll must be an object'}
    if poll.get('state') != 'succeeded':
        state = poll.get('state')
        return {'status': 'fail', 'reason': 'job did not succeed', 'state': state if isinstance(state, str) else None}
    try:
        values = extract(poll['result'])
        tolerance = fixture['tolerance']
        for key in ('abs', 'rel'):
            value = tolerance[key]
            if not finite_number(value) or value < 0:
                raise ValueError(f'invalid fixture tolerance: {key}')
        for key in KEYS:
            value = fixture['expected'][key]
            if not finite_number(value):
                raise ValueError(f'invalid expected value: {key}')
            if not finite_number(tolerance['abs'] + tolerance['rel'] * abs(value)):
                raise ValueError(f'non-finite comparison bound: {key}')
        differences = {}
        missing = []
        for key in KEYS:
            if key not in values:
                missing.append(key)
                continue
            actual, expected = values[key], fixture['expected'][key]
            if not finite_number(actual):
                differences[key] = {'actual': None, 'expected': expected, 'reason': 'invalid numeric output'}
                values[key] = None
                continue
            delta = abs(actual - expected)
            tolerance = fixture['tolerance']['abs'] + fixture['tolerance']['rel'] * abs(expected)
            if not finite_number(delta):
                differences[key] = {'actual': actual, 'expected': expected, 'reason': 'difference overflow'}
                continue
            if delta > tolerance:
                differences[key] = {'actual': actual, 'expected': expected, 'delta': delta, 'tolerance': tolerance}
        return {'status': 'fail' if differences else 'partial' if missing else 'pass',
                'differences': differences, 'not_checked': missing, 'values': values}
    except (AttributeError, KeyError, TypeError, ValueError, IndexError) as exc:
        return {'status': 'fail', 'reason': f'invalid result structure: {exc}'}


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('probe', type=Path)
    parser.add_argument('fixtures', type=Path)
    parser.add_argument('--output', type=Path, required=True)
    parser.add_argument('--cases', nargs='+', metavar='FIXTURE_NAME',
                        help='Run only these explicitly named OLS fixtures; default is the complete set')
    args = parser.parse_args()
    try:
        cases = select_cases(args.fixtures, args.cases)
    except ValueError as exc:
        print(f'OLS fixture selection failed: {exc}', file=sys.stderr)
        return 1
    if not cases:
        print('No OLS fixtures found', file=sys.stderr)
        return 1
    reports = {}
    for case in cases:
        fixture = json.loads(case.read_text(), parse_constant=lambda value: (_ for _ in ()).throw(ValueError(f'invalid JSON number: {value}')))
        request = dict(fixture['request'])
        # Equivalent role/option names required by current CORE catalog, recorded explicitly.
        request['roles'] = {'dependent': request['roles']['y'], 'predictors': request['roles']['x']}
        request['options'] = {'include_intercept': request['options']['intercept']}
        try:
            process = subprocess.run([str(args.probe.resolve()), 'run-fixture', str(case.resolve())],
                                     input=json.dumps(request), text=True, capture_output=True, timeout=20, check=False)
            if process.returncode:
                reports[case.name] = {'status': 'fail', 'reason': process.stderr[-2000:]}
            else:
                reports[case.name] = compare(fixture, json.loads(process.stdout, parse_constant=lambda value: (_ for _ in ()).throw(ValueError(f'invalid JSON number: {value}'))))
        except (subprocess.TimeoutExpired, ValueError, OSError) as exc:
            reports[case.name] = {'status': 'fail', 'reason': str(exc)}
    args.output.write_text(json.dumps(reports, indent=2, allow_nan=False) + '\n')
    counts = {status: sum(item['status'] == status for item in reports.values()) for status in ('pass', 'partial', 'fail')}
    print(f"OLS/R: {counts}; full details: {args.output}")
    for name, report in reports.items():
        if report['status'] != 'pass':
            print(f"{name}: {report['status']} " + json.dumps({k: v for k, v in report.items() if k not in ('status', 'values')}))
    return int(counts['partial'] > 0 or counts['fail'] > 0)


if __name__ == '__main__':
    sys.exit(main())
