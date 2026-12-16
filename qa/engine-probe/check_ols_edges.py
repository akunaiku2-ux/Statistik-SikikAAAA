#!/usr/bin/env python3
"""Check selected OLS job boundaries through the real Rust facade, not JNI."""
import argparse
import json
import math
import subprocess
import tempfile
from pathlib import Path

from check_ols import extract

REQUEST = {'contract': '1.0', 'method_id': 'general.reg.ols', 'dataset_id': 'fixture',
           'profile': 'neutral', 'roles': {'dependent': ['y'], 'predictors': ['x']},
           'options': {'include_intercept': True}, 'seed': 1729}
CASES = {
    'listwise-deletion': {'columns': {'x': [1, 2, None, 4, 5, 6], 'y': [3, 5, 7, None, 11, 13]},
                          'expected': {'intercept': 1, 'slope': 2, 'residual_df': 2, 'r_squared': 1},
                          'warning': 'W_LISTWISE_DELETION'},
    'singular': {'columns': {'x': [2, 2, 2, 2], 'y': [1, 2, 4, 8]}, 'error': 'E_SINGULAR_MATRIX'},
    'too-few': {'columns': {'x': [1, 2], 'y': [3, 5]}, 'error': 'E_NOT_ENOUGH_OBS'},
    'all-missing': {'columns': {'x': [None, None, None], 'y': [1, 2, 3]}, 'error': 'E_NOT_ENOUGH_OBS'},
}


def validate(case, poll):
    try:
        if not isinstance(poll, dict):
            return ['poll must be an object']
        if 'panicked at' in json.dumps(poll, ensure_ascii=False, allow_nan=False).casefold():
            return ['panic text leaked in response']
        if 'error' in case:
            if poll.get('state') != 'failed' or not isinstance(poll.get('error'), dict) or poll['error'].get('code') != case['error'] or 'result' in poll:
                return [f"expected failed {case['error']} without result"]
            return []
        if poll.get('state') != 'succeeded' or 'error' in poll:
            return ['expected success without error']
        result = poll['result']
        values = extract(result)
        errors = []
        for key, expected in case['expected'].items():
            actual = values.get(key)
            if isinstance(actual, bool) or not isinstance(actual, (int, float)) or not math.isfinite(actual) or abs(actual - expected) > 1e-10:
                errors.append(f'{key}: incorrect')
        warnings = result.get('warnings')
        if not isinstance(warnings, list) or not any(isinstance(w, dict) and w.get('code') == case['warning'] for w in warnings):
            errors.append('missing listwise deletion warning')
        return errors
    except (KeyError, TypeError, ValueError, OverflowError, AttributeError, IndexError) as exc:
        return [f'invalid response: {exc}']


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('probe', type=Path)
    parser.add_argument('--output', type=Path, required=True)
    args = parser.parse_args()
    reports = {}
    with tempfile.TemporaryDirectory(prefix='statforge-ols-edges-') as temp:
        fixture = Path(temp) / 'fixture.json'
        for name, case in CASES.items():
            fixture.write_text(json.dumps({'dataset': {'columns': case['columns']}}, allow_nan=False))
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
    failed = {name: entry for name, entry in reports.items() if entry['status'] != 'pass'}
    print(f'OLS boundary behavior: {len(reports)-len(failed)}/{len(reports)} passed.')
    for name, entry in failed.items():
        print(f'{name}: {json.dumps(entry)}')
    return int(bool(failed))


if __name__ == '__main__':
    raise SystemExit(main())
