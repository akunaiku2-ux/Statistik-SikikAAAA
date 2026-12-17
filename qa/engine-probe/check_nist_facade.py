#!/usr/bin/env python3
"""Compare selected NIST certified OLS coefficients and SE through the host facade.

This checks two one-predictor datasets, not JNI, the full NIST suite, or R.
"""
import argparse
import json
import math
import subprocess
import sys
import tempfile
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parents[2] / 'tools/oracle_r/nist'))
from compare_simple import parse

ABS_TOLERANCE = 1e-10


def compare(name, coefficients, poll):
    errors, values = [], {}
    try:
        if not isinstance(poll, dict) or poll.get('state') != 'succeeded' or 'error' in poll:
            raise ValueError('job did not succeed cleanly')
        result = poll['result']
        if result['method_id'] != 'general.reg.ols':
            raise ValueError('wrong method id')
        tables = [b for b in result['blocks'] if b.get('type') == 'table' and b.get('id') == 'ols.coefficients']
        if len(tables) != 1:
            raise ValueError('expected exactly one coefficient table')
        table = tables[0]
        keys = [col['key'] for col in table['columns']]
        if len(keys) != len(set(keys)) or not {'term', 'estimate', 'standard_error'} <= set(keys):
            raise ValueError('coefficient columns missing or duplicated')
        rows = {}
        for row in table['rows']:
            if len(row) != len(keys):
                raise ValueError('coefficient row has wrong width')
            data = dict(zip(keys, row))
            term = data['term']
            if not isinstance(term, str) or term in rows:
                raise ValueError('invalid or duplicate coefficient term')
            rows[term] = data
        expected_terms = {'x'} | ({'(Intercept)'} if name == 'Norris' else set())
        if set(rows) != expected_terms:
            raise ValueError('coefficient terms differ from requested design')
        for label, term in [('B0', '(Intercept)'), ('B1', 'x')]:
            if label not in coefficients:
                continue
            values[label] = {}
            for key, target in zip(('estimate', 'standard_error'), coefficients[label]):
                actual, expected = rows[term][key], float(target)
                if isinstance(actual, bool) or not isinstance(actual, (int, float)) or not math.isfinite(actual):
                    errors.append(f'{label}.{key}: not a finite number')
                    continue
                delta = abs(actual - expected)
                values[label][key] = {'actual': actual, 'certified': expected, 'absolute_difference': delta}
                if not math.isfinite(delta) or delta > ABS_TOLERANCE:
                    errors.append(f'{label}.{key}: absolute difference {delta} exceeds {ABS_TOLERANCE}')
    except (KeyError, TypeError, ValueError, AttributeError, OverflowError) as exc:
        errors.append(f'invalid response: {exc}')
    return {'status': 'fail' if errors else 'pass', 'errors': errors, 'values': values}


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('probe', type=Path)
    parser.add_argument('--output', type=Path, required=True)
    args = parser.parse_args()
    root = Path(__file__).resolve().parents[2] / 'tools/oracle_r/nist'
    reports = {}
    with tempfile.TemporaryDirectory(prefix='statforge-nist-facade-') as tmp:
        for name in ('Norris', 'NoInt1'):
            try:
                coefficients, observations = parse(root / f'{name}.dat', name)
                fixture = Path(tmp) / f'{name}.json'
                fixture.write_text(json.dumps({'dataset': {'columns': {'y': [float(y) for y, _ in observations],
                                                                       'x': [float(x) for _, x in observations]}}}))
                request = {'contract': '1.0', 'method_id': 'general.reg.ols', 'dataset_id': 'fixture',
                           'profile': 'neutral', 'roles': {'dependent': ['y'], 'predictors': ['x']},
                           'options': {'include_intercept': name == 'Norris'}, 'seed': 1729}
                process = subprocess.run([str(args.probe.resolve()), 'run-fixture', str(fixture)],
                                         input=json.dumps(request), text=True, capture_output=True, timeout=20, check=False)
                if process.returncode:
                    raise ValueError(f'probe failed: {process.stderr[-1500:]}')
                poll = json.loads(process.stdout, parse_constant=lambda x: (_ for _ in ()).throw(ValueError(f'invalid number: {x}')))
                reports[name] = compare(name, coefficients, poll)
            except (OSError, ValueError, subprocess.TimeoutExpired) as exc:
                reports[name] = {'status': 'fail', 'errors': [str(exc)], 'values': {}}
    args.output.write_text(json.dumps(reports, indent=2, allow_nan=False) + '\n', encoding='utf-8')
    for name, report in reports.items():
        print(f"NIST {name} host facade: {report['status']} " + '; '.join(report['errors']))
    return int(any(report['status'] != 'pass' for report in reports.values()))


if __name__ == '__main__':
    sys.exit(main())
