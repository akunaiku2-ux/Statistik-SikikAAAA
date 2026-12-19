#!/usr/bin/env python3
"""Exercise exploratory boundary behavior through the real engine job API."""
import argparse
import json
import math
import subprocess
import sys
import tempfile
from pathlib import Path

REQUEST = {
    'contract': '1.0', 'method_id': 'general.descriptives.explore',
    'dataset_id': 'fixture', 'profile': 'neutral',
    'roles': {'variables': ['z']}, 'options': {}, 'seed': 10,
}
CASES = {
    'one-observation': {
        'data': [5.0],
        'expected': {
            'n': 1, 'missing': 0, 'mean': 5.0,
            'sample_std_dev': None, 'standard_error_mean': None,
            'skewness': None, 'kurtosis': None,
            'skewness_standard_error': None, 'kurtosis_standard_error': None,
            'mean_ci95_low': None, 'mean_ci95_high': None,
        },
    },
    'constant': {
        'data': [3.0, 3.0, 3.0, 3.0],
        'expected': {
            'n': 4, 'missing': 0, 'mean': 3.0, 'sample_std_dev': 0.0,
            'standard_error_mean': 0.0, 'min': 3.0, 'q1': 3.0,
            'median': 3.0, 'q3': 3.0, 'max': 3.0, 'iqr': 0.0,
            'skewness': None, 'kurtosis': None,
            'skewness_standard_error': 1.01418510567422,
            'kurtosis_standard_error': 2.6186146828319083,
            'mean_ci95_low': 3.0, 'mean_ci95_high': 3.0,
        },
    },
    'all-missing': {'data': [None, None], 'error': 'E_NOT_ENOUGH_OBS'},
    'small-sample': {
        'data': [1.0, 2.0, 4.0],
        'expected': {'n': 3, 'missing': 0, 'mean': 7.0 / 3.0,
                     'kurtosis': None, 'kurtosis_standard_error': None},
        'require_skewness_and_ci': True,
    },
    'zero-bins': {
        'data': [1.0, 2.0, 3.0, 4.0], 'options': {'histogram_bins': 0},
        'error': 'E_INVALID_REQUEST',
    },
    'too-many-bins': {
        'data': [1.0, 2.0, 3.0, 4.0], 'options': {'histogram_bins': 65},
        'error': 'E_INVALID_REQUEST',
    },
}


def finite(value):
    if isinstance(value, bool) or not isinstance(value, (int, float)):
        return False
    try:
        return math.isfinite(value)
    except OverflowError:
        return False


def catalog_allows_skip(path):
    catalog = json.loads(path.read_text(), parse_constant=lambda value: (_ for _ in ()).throw(ValueError(f'invalid JSON: {value}')))
    if not isinstance(catalog, dict) or not isinstance(catalog.get('methods'), list):
        raise ValueError('invalid engine catalog')
    matches = [method for method in catalog['methods']
               if isinstance(method, dict) and method.get('id') == 'general.descriptives.explore']
    if len(matches) != 1 or matches[0].get('status') not in ('planned', 'implemented'):
        raise ValueError('explore must occur exactly once with a valid catalog status')
    return matches[0]['status'] == 'planned'


def validate(case, poll):
    errors = []
    try:
        if not isinstance(poll, dict):
            return ['job response must be an object']
        if 'panicked at' in json.dumps(poll, allow_nan=False).casefold():
            return ['panic text leaked in response']
        if 'error' in case:
            if poll.get('state') != 'failed':
                return ['expected a failed job']
            if not isinstance(poll.get('error'), dict) or poll['error'].get('code') != case['error']:
                return ['wrong error code']
            if 'result' in poll:
                return ['failed job leaked a result']
            return []
        if poll.get('state') != 'succeeded' or 'error' in poll:
            return ['job did not succeed without an error']
        result = poll['result']
        if result.get('method_id') != REQUEST['method_id']:
            return ['wrong method id']
        expected_bins = case.get('options', {}).get('histogram_bins', 8)
        if result.get('options_effective', {}).get('histogram_bins') != expected_bins:
            errors.append('wrong effective histogram bin count')
        tables = [b for b in result['blocks'] if b.get('type') == 'table' and b.get('id') == 'descriptives.explore']
        charts = [b for b in result['blocks'] if b.get('type') == 'chart' and b.get('id') == 'descriptives.explore.histogram.0']
        if len(tables) != 1 or len(charts) != 1:
            return errors + ['expected one table and one histogram']
        columns = [c['key'] for c in tables[0]['columns']]
        if len(tables[0]['rows']) != 1 or len(columns) != len(set(columns)):
            return errors + ['invalid table shape']
        row = tables[0]['rows'][0]
        if len(row) != len(columns):
            return errors + ['invalid table row width']
        values = dict(zip(columns, row))
        if values.get('variable') != 'z':
            errors.append('wrong variable')
        missing = [key for key in case['expected'] if key not in values]
        if missing:
            errors.append(f'missing expected columns: {missing}')
        for key, expected in case['expected'].items():
            actual = values.get(key)
            if expected is None:
                if actual is not None:
                    errors.append(f'{key}: expected null')
            elif not finite(actual) or not math.isclose(actual, expected, rel_tol=0, abs_tol=1e-9):
                errors.append(f'{key}: expected {expected}, got {actual}')
        if case.get('require_skewness_and_ci'):
            if not finite(values.get('skewness')):
                errors.append('skewness should be defined for n=3 with nonzero variance')
            if not finite(values.get('mean_ci95_low')) or not finite(values.get('mean_ci95_high')):
                errors.append('mean CI should be defined for n=3')
            elif not values['mean_ci95_low'] < values['mean_ci95_high']:
                errors.append('mean CI must have positive width')
        series = charts[0].get('series', [])
        if len(series) != 1 or not isinstance(series[0].get('y'), list):
            errors.append('invalid histogram series')
        elif not math.isclose(sum(series[0]['y']), values.get('n', -1), rel_tol=0, abs_tol=1e-9):
            errors.append('histogram counts do not sum to N')
        if 'panicked at' in json.dumps(poll, allow_nan=False).casefold():
            errors.append('panic text leaked')
    except (AttributeError, KeyError, TypeError, ValueError, IndexError, OverflowError) as exc:
        errors.append(f'invalid response: {exc}')
    return errors


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('probe', type=Path)
    parser.add_argument('--output', type=Path, required=True)
    parser.add_argument('--catalog', type=Path,
                        help='Skip only when the real catalog marks explore planned; invalid catalogs fail')
    args = parser.parse_args()
    if args.catalog is not None:
        try:
            if catalog_allows_skip(args.catalog):
                print('Explore is planned in the real catalog; boundary checks NOT RUN.')
                return 0
        except (OSError, ValueError) as exc:
            print(f'Explore catalog check failed: {exc}', file=sys.stderr)
            return 1
    reports = {}
    with tempfile.TemporaryDirectory(prefix='statforge-explore-edges-') as temp:
        fixture = Path(temp) / 'fixture.json'
        for name, case in CASES.items():
            fixture.write_text(json.dumps({'dataset': {'columns': {'z': case['data']}}}, allow_nan=False))
            request = dict(REQUEST)
            request['options'] = case.get('options', {})
            try:
                run = subprocess.run([str(args.probe.resolve()), 'run-fixture', str(fixture)],
                                     input=json.dumps(request), capture_output=True, text=True,
                                     timeout=20, check=False)
                if run.returncode:
                    errors = [f'probe failed: {run.stderr[-1500:]}']
                else:
                    poll = json.loads(run.stdout, parse_constant=lambda value: (_ for _ in ()).throw(ValueError(f'non-JSON: {value}')))
                    errors = validate(case, poll)
            except (OSError, ValueError, subprocess.TimeoutExpired) as exc:
                errors = [str(exc)]
            reports[name] = {'status': 'fail' if errors else 'pass', 'errors': errors}
    args.output.write_text(json.dumps(reports, indent=2, allow_nan=False) + '\n')
    failures = {name: result for name, result in reports.items() if result['status'] != 'pass'}
    print(f'Explore boundary behavior: {len(reports)-len(failures)}/{len(reports)} passed.')
    for name, result in failures.items():
        print(f'{name}: {json.dumps(result)}')
    return int(bool(failures))


if __name__ == '__main__':
    sys.exit(main())
