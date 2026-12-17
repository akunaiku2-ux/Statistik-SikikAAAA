#!/usr/bin/env python3
"""Compare NIST Longley certified coefficients and SE through the host facade.

Uses conditioning-aware 1e-10 relative tolerance with an absolute 1e-10
floor, matching the existing NIST coefficient check. This is not the Charter
strict absolute Rust-vs-R gate, Android JNI, or the full NIST certification.
"""
import argparse
import json
import math
import subprocess
import sys
import tempfile
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parents[2] / 'tools/oracle_r/nist'))
from compare_longley import parse

TOLERANCE = 1e-10


def finite(value):
    return isinstance(value, (int, float)) and not isinstance(value, bool) and math.isfinite(value)


def compare(certified, poll, terms=None):
    errors, values = [], {}
    try:
        if terms is None:
            terms = ['(Intercept)'] + [f'x{i}' for i in range(1, 7)]
        if set(certified) != {f'B{i}' for i in range(len(terms))}:
            raise ValueError('certified coefficient set mismatch')
        if not isinstance(poll, dict) or poll.get('state') != 'succeeded' or 'error' in poll:
            raise ValueError('job did not succeed cleanly')
        result = poll['result']
        if result['method_id'] != 'general.reg.ols':
            raise ValueError('wrong method')
        blocks = [b for b in result['blocks'] if b.get('type') == 'table' and b.get('id') == 'ols.coefficients']
        if len(blocks) != 1:
            raise ValueError('expected one coefficient table')
        table = blocks[0]
        keys = [col['key'] for col in table['columns']]
        if len(keys) != len(set(keys)) or not {'term', 'estimate', 'standard_error'} <= set(keys):
            raise ValueError('missing or duplicate coefficient columns')
        rows = {}
        for row in table['rows']:
            if not isinstance(row, list) or len(row) != len(keys):
                raise ValueError('invalid coefficient row')
            item = dict(zip(keys, row))
            if not isinstance(item['term'], str) or item['term'] in rows:
                raise ValueError('invalid or duplicate term')
            rows[item['term']] = item
        if set(rows) != set(terms):
            raise ValueError('coefficient terms differ from requested design')
        for i, term in enumerate(terms):
            values[f'B{i}'] = {}
            for key, target in zip(('estimate', 'standard_error'), certified[f'B{i}']):
                actual, expected = rows[term][key], float(target)
                if not finite(actual) or not finite(expected):
                    raise ValueError(f'non-finite B{i}.{key}')
                delta = abs(actual - expected)
                bound = TOLERANCE * max(1.0, abs(expected))
                if not math.isfinite(delta):
                    raise ValueError('non-finite difference')
                values[f'B{i}'][key] = {'actual': actual, 'certified': expected, 'absolute_difference': delta, 'bound': bound}
                if delta > bound:
                    errors.append(f'B{i}.{key}: difference {delta:.17g} exceeds {bound:.17g}')
    except (KeyError, TypeError, ValueError, AttributeError, OverflowError) as exc:
        errors.append(f'invalid response: {exc}')
    return {'status': 'fail' if errors else 'pass', 'errors': errors, 'values': values}


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('probe', type=Path)
    parser.add_argument('--output', type=Path, required=True)
    args = parser.parse_args()
    try:
        root = Path(__file__).resolve().parents[2]
        coefficients, observations = parse(root / 'tools/oracle_r/nist/Longley.dat')
        columns = {'y': [float(row[0]) for row in observations]}
        columns.update({f'x{i}': [float(row[i]) for row in observations] for i in range(1, 7)})
        request = {'contract': '1.0', 'method_id': 'general.reg.ols', 'dataset_id': 'fixture',
                   'profile': 'neutral', 'roles': {'dependent': ['y'], 'predictors': [f'x{i}' for i in range(1, 7)]},
                   'options': {'include_intercept': True}, 'seed': 1729}
        with tempfile.TemporaryDirectory(prefix='statforge-nist-longley-') as tmp:
            fixture = Path(tmp) / 'longley.json'
            fixture.write_text(json.dumps({'dataset': {'columns': columns}}, allow_nan=False), encoding='utf-8')
            process = subprocess.run([str(args.probe.resolve()), 'run-fixture', str(fixture)], input=json.dumps(request),
                                     text=True, capture_output=True, timeout=20, check=False)
            if process.returncode:
                raise ValueError(f'probe failed: {process.stderr[-1500:]}')
            poll = json.loads(process.stdout, parse_constant=lambda x: (_ for _ in ()).throw(ValueError(f'invalid number: {x}')))
            report = compare(coefficients, poll)
    except (OSError, ValueError, subprocess.TimeoutExpired) as exc:
        report = {'status': 'fail', 'errors': [str(exc)], 'values': {}}
    args.output.write_text(json.dumps(report, indent=2, allow_nan=False) + '\n', encoding='utf-8')
    print('NIST Longley multivariable host facade: ' + report['status'] + ' ' + '; '.join(report['errors']))
    return int(report['status'] != 'pass')


if __name__ == '__main__':
    sys.exit(main())
