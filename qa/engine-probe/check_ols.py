#!/usr/bin/env python3
"""Compare real CORE job output to independent R OLS fixtures, never invent SE."""
import argparse
import json
import math
import subprocess
import sys
from pathlib import Path

KEYS = ('intercept', 'slope', 'residual_df', 'r_squared', 'intercept_se', 'slope_se')


def extract(result):
    blocks = {b['id']: b for b in result['blocks'] if b.get('type') == 'table'}
    coefficients = {row[0]: row[1] for row in blocks['ols.coefficients']['rows']}
    fit = {row[0]: row[1] for row in blocks['ols.fit']['rows']}
    # Only map values explicitly supplied by the engine, not derived from the oracle.
    return {'intercept': coefficients['(Intercept)'], 'slope': coefficients['x'],
            'residual_df': fit['Residual degrees of freedom'], 'r_squared': fit['R squared']}


def compare(fixture, poll):
    if poll.get('state') != 'succeeded':
        return {'status': 'fail', 'reason': 'job did not succeed', 'poll': poll}
    try:
        values = extract(poll['result'])
        differences = {}
        missing = []
        for key in KEYS:
            if key not in values:
                missing.append(key)
                continue
            actual, expected = values[key], fixture['expected'][key]
            if isinstance(actual, bool) or not isinstance(actual, (float, int)) or not math.isfinite(actual):
                differences[key] = {'actual': actual, 'expected': expected, 'reason': 'invalid numeric output'}
                continue
            delta = abs(actual - expected)
            tolerance = fixture['tolerance']['abs'] + fixture['tolerance']['rel'] * abs(expected)
            if delta > tolerance:
                differences[key] = {'actual': actual, 'expected': expected, 'delta': delta, 'tolerance': tolerance}
        return {'status': 'fail' if differences else 'partial' if missing else 'pass',
                'differences': differences, 'not_checked': missing, 'values': values}
    except (KeyError, TypeError, ValueError, IndexError) as exc:
        return {'status': 'fail', 'reason': f'invalid result structure: {exc}'}


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('probe', type=Path)
    parser.add_argument('fixtures', type=Path)
    parser.add_argument('--output', type=Path, required=True)
    args = parser.parse_args()
    cases = sorted(args.fixtures.glob('ols_*.json'))
    if not cases:
        print('No OLS fixtures found', file=sys.stderr)
        return 1
    reports = {}
    for case in cases:
        fixture = json.loads(case.read_text())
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
                reports[case.name] = compare(fixture, json.loads(process.stdout))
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
