#!/usr/bin/env python3
"""Check selected boundary behavior via real summary jobs; not an R oracle."""
import argparse
import json
import math
import subprocess
import sys
import tempfile
from pathlib import Path

REQUEST = {'contract': '1.0', 'method_id': 'general.descriptives.summary', 'dataset_id': 'fixture',
           'profile': 'neutral', 'roles': {'variables': ['z']}, 'options': {}, 'seed': 1729}
CASES = {
    'one-observation': {'data': [None, 5, None], 'expected': {
        'n': 1, 'missing': 2, 'mean': 5, 'sample_std_dev': None, 'standard_error_mean': None,
        'min': 5, 'q1': 5, 'median': 5, 'q3': 5, 'max': 5, 'iqr': 0}},
    'constant': {'data': [3, 3, 3, 3], 'expected': {
        'n': 4, 'missing': 0, 'mean': 3, 'sample_std_dev': 0, 'standard_error_mean': 0,
        'min': 3, 'q1': 3, 'median': 3, 'q3': 3, 'max': 3, 'iqr': 0}},
    'all-missing': {'data': [None, None, None], 'error': 'E_NOT_ENOUGH_OBS'},
    'overflow': {'data': [1e308, -1e308], 'error': 'E_INVALID_REQUEST'},
}


def validate(case, poll):
    if not isinstance(poll, dict):
        return ['poll must be an object']
    try:
        if 'panicked at' in json.dumps(poll, ensure_ascii=False, allow_nan=False).casefold():
            return ['panic text leaked in response']
        if 'error' in case:
            if poll.get('state') != 'failed' or not isinstance(poll.get('error'), dict) or poll['error'].get('code') != case['error'] or 'result' in poll:
                return [f"expected failed {case['error']} without result"]
            return []
        if poll.get('state') != 'succeeded' or 'error' in poll:
            return ['expected success without error']
        result = poll['result']
        if result['method_id'] != REQUEST['method_id']:
            return ['wrong result method']
        tables = [v for v in result['blocks'] if v.get('type') == 'table' and v.get('id') == 'descriptives.summary']
        if len(tables) != 1:
            return ['expected one summary table']
        keys = [column['key'] for column in tables[0]['columns']]
        rows = tables[0]['rows']
        if len(keys) != len(set(keys)) or len(rows) != 1 or not isinstance(rows[0], list) or len(rows[0]) != len(keys):
            return ['invalid summary table structure']
        values = dict(zip(keys, rows[0]))
        if values.get('variable') != 'z':
            return ['wrong variable']
        errors = []
        for key, expected in case['expected'].items():
            if key not in values:
                errors.append(f'{key}: missing')
                continue
            actual = values[key]
            if expected is None:
                if actual is not None:
                    errors.append(f'{key}: expected null')
            elif isinstance(actual, bool) or not isinstance(actual, (float, int)) or not math.isfinite(actual) or actual != expected:
                errors.append(f'{key}: incorrect')
        return errors
    except (KeyError, TypeError, ValueError, OverflowError, AttributeError) as exc:
        return [f'invalid response: {exc}']


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('probe', type=Path)
    parser.add_argument('--output', type=Path, required=True)
    args = parser.parse_args()
    reports = {}
    with tempfile.TemporaryDirectory(prefix='statforge-edges-') as temp:
        fixture = Path(temp) / 'fixture.json'
        for name, case in CASES.items():
            fixture.write_text(json.dumps({'dataset': {'columns': {'z': case['data']}}}, allow_nan=False))
            try:
                run = subprocess.run([str(args.probe.resolve()), 'run-fixture', str(fixture)],
                                     input=json.dumps(REQUEST), capture_output=True, text=True, timeout=20, check=False)
                if run.returncode:
                    errors = [f'probe failed: {run.stderr[-1500:]}']
                else:
                    poll = json.loads(run.stdout, parse_constant=lambda x: (_ for _ in ()).throw(ValueError(f'non-JSON: {x}')))
                    errors = validate(case, poll)
            except (OSError, ValueError, subprocess.TimeoutExpired) as exc:
                errors = [str(exc)]
            reports[name] = {'status': 'fail' if errors else 'pass', 'errors': errors}
    args.output.write_text(json.dumps(reports, indent=2, allow_nan=False) + '\n', encoding='utf-8')
    failures = {name: result for name, result in reports.items() if result['status'] != 'pass'}
    print(f'Summary boundary behavior: {len(reports)-len(failures)}/{len(reports)} passed.')
    for name, result in failures.items():
        print(f'{name}: {json.dumps(result)}')
    return int(bool(failures))


if __name__ == '__main__':
    sys.exit(main())
