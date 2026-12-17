#!/usr/bin/env python3
"""Compare host OLS three-predictor jobs to independent base-R references."""
import argparse
import json
import math
import subprocess
from pathlib import Path

from check_ols import finite_number

TERMS = ('(Intercept)', 'x1', 'x2', 'x3')
EXPECTED = ('intercept', 'x1', 'x2', 'x3', 'intercept_se', 'x1_se', 'x2_se', 'x3_se', 'residual_df', 'r_squared')


def validate_fixture(f):
    if f['method_id'] != 'general.reg.ols' or f['profile'] != 'neutral':
        raise ValueError('unexpected method/profile')
    req = f['request']
    if (req['method_id'] != f['method_id'] or req['profile'] != f['profile'] or req['contract'] != '1.0'
            or req['dataset_id'] != 'fixture' or req['seed'] != f['seed']
            or req['roles'] != {'dependent': ['y'], 'predictors': ['x1', 'x2', 'x3']}
            or req['options'] != {'include_intercept': True}):
        raise ValueError('invalid request')
    if f['tolerance'] != {'abs': 1e-10, 'rel': 0} or not f['r_session_info']:
        raise ValueError('missing R session or incorrect tolerance')
    if f['dataset']['format'] != 'inline_columns':
        raise ValueError('unexpected dataset format')
    columns = f['dataset']['columns']
    if set(columns) != {'x1', 'x2', 'x3', 'y'} or any(not isinstance(v, list) or len(v) != 20 for v in columns.values()):
        raise ValueError('invalid columns')
    if any(v is not None and not finite_number(v) for col in columns.values() for v in col):
        raise ValueError('invalid dataset value')
    expected = f['expected']
    if set(expected) != set(EXPECTED) or any(not finite_number(v) for v in expected.values()):
        raise ValueError('invalid expected values')
    complete = sum(all(columns[k][i] is not None for k in columns) for i in range(20))
    if expected['residual_df'] != complete - 4 or not 0 <= expected['r_squared'] <= 1:
        raise ValueError('invalid residual df or R squared')
    return complete


def compare(fixture, poll):
    errors, differences = [], {}
    try:
        complete = validate_fixture(fixture)
        if not isinstance(poll, dict) or poll.get('state') != 'succeeded' or 'error' in poll:
            raise ValueError('job did not succeed cleanly')
        result = poll['result']
        if result['method_id'] != 'general.reg.ols' or result['profile'] != 'neutral':
            raise ValueError('wrong result method/profile')
        tables = [b for b in result['blocks'] if b.get('type') == 'table']
        if len({t['id'] for t in tables}) != len(tables):
            raise ValueError('duplicate table ID')
        tables = {t['id']: t for t in tables}
        def rows(table, name):
            keys = [c['key'] for c in table['columns']]
            if len(set(keys)) != len(keys) or name not in keys:
                raise ValueError('invalid table columns')
            data = {}
            for row in table['rows']:
                if not isinstance(row, list) or len(row) != len(keys):
                    raise ValueError('invalid row')
                item = dict(zip(keys, row))
                label = item[name]
                if not isinstance(label, str) or label in data:
                    raise ValueError('invalid or duplicate row name')
                data[label] = item
            return data
        coefficients = rows(tables['ols.coefficients'], 'term')
        if set(coefficients) != set(TERMS):
            raise ValueError('wrong coefficient terms')
        fit = rows(tables['ols.fit'], 'statistic')
        actual = {}
        for term, key in zip(TERMS, ('intercept', 'x1', 'x2', 'x3')):
            actual[key] = coefficients[term]['estimate']
            actual[key + '_se'] = coefficients[term]['standard_error']
        actual['residual_df'] = fit['Residual degrees of freedom']['value']
        actual['r_squared'] = fit['R squared']['value']
        if complete < 20 and not any(w.get('code') == 'W_LISTWISE_DELETION' for w in result['warnings']):
            errors.append('missing listwise deletion warning')
        for key in EXPECTED:
            a, e = actual[key], fixture['expected'][key]
            if not finite_number(a):
                errors.append(f'{key}: invalid numeric result')
            else:
                delta = abs(a-e)
                if not math.isfinite(delta) or delta > 1e-10:
                    differences[key] = {'actual': a, 'expected': e, 'absolute_difference': delta, 'tolerance': 1e-10}
    except (KeyError, ValueError, TypeError, IndexError, AttributeError, OverflowError) as exc:
        errors.append(f'invalid fixture or response: {exc}')
    return {'status': 'fail' if errors or differences else 'pass', 'errors': errors, 'differences': differences}


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('probe', type=Path)
    parser.add_argument('fixtures', type=Path)
    parser.add_argument('--output', type=Path, required=True)
    args = parser.parse_args()
    cases = sorted(args.fixtures.glob('multi_*.json'))
    reports = {}
    if len(cases) != 12:
        reports['_fixture_set'] = {'status': 'fail', 'errors': ['expected exactly 12 fixtures'], 'differences': {}}
    for path in cases:
        try:
            f = json.loads(path.read_text(encoding='utf-8'), parse_constant=lambda x: (_ for _ in ()).throw(ValueError(x)))
            validate_fixture(f)
            process = subprocess.run([str(args.probe.resolve()), 'run-fixture', str(path.resolve())],
                                     input=json.dumps(f['request']), text=True, capture_output=True, timeout=20, check=False)
            if process.returncode:
                raise ValueError(f'probe failed: {process.stderr[-1500:]}')
            poll = json.loads(process.stdout, parse_constant=lambda x: (_ for _ in ()).throw(ValueError(x)))
            reports[path.name] = compare(f, poll)
        except (ValueError, OSError, KeyError, TypeError, subprocess.TimeoutExpired) as exc:
            reports[path.name] = {'status': 'fail', 'errors': [str(exc)], 'differences': {}}
    args.output.write_text(json.dumps(reports, indent=2, allow_nan=False) + '\n', encoding='utf-8')
    failed = {k: v for k, v in reports.items() if v['status'] != 'pass'}
    print(f'Multivariable OLS/R: {len(cases) - len(failed)}/{len(cases)} passed (host facade).')
    for name, result in failed.items():
        print(name + ': ' + json.dumps(result, allow_nan=False))
    return int(bool(failed))


if __name__ == '__main__':
    raise SystemExit(main())
