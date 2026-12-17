#!/usr/bin/env python3
"""Run NIST polynomial fits through the Rust facade (not JNI).

For comparison to rounded NIST estimates use the same 1e-10 relative bound
with 1e-10 absolute floor as Longley; this is not the absolute R-vs-Rust gate.
"""
import argparse
import json
import subprocess
import sys
import tempfile
from pathlib import Path

from check_longley_facade import compare

ROOT = Path(__file__).resolve().parents[2]
sys.path.insert(0, str(ROOT / 'tools/oracle_r/nist'))
from compare_simple import parse


def fixture_and_request(name):
    coefficients, observations = parse(ROOT / 'tools/oracle_r/nist' / f'{name}.dat', name)
    degree = {'Filip': 10, 'Wampler1': 5}[name]
    x = [float(row[1]) for row in observations]
    columns = {'y': [float(row[0]) for row in observations]}
    columns.update({f'x{i}': [value ** i for value in x] for i in range(1, degree + 1)})
    request = {'contract': '1.0', 'method_id': 'general.reg.ols', 'dataset_id': 'fixture',
               'profile': 'neutral', 'roles': {'dependent': ['y'], 'predictors': [f'x{i}' for i in range(1, degree + 1)]},
               'options': {'include_intercept': True}, 'seed': 1729}
    return coefficients, {'dataset': {'columns': columns}}, request


def run(probe, name):
    try:
        certified, fixture, request = fixture_and_request(name)
        with tempfile.TemporaryDirectory(prefix='nist-polynomial-') as tmp:
            path = Path(tmp) / 'fixture.json'
            path.write_text(json.dumps(fixture, allow_nan=False), encoding='utf-8')
            proc = subprocess.run([str(probe.resolve()), 'run-fixture', str(path)], input=json.dumps(request),
                                  text=True, capture_output=True, timeout=30, check=False)
            if proc.returncode:
                raise ValueError(f'probe failed: {proc.stderr[-1500:]}')
            poll = json.loads(proc.stdout, parse_constant=lambda x: (_ for _ in ()).throw(ValueError(f'invalid number: {x}')))
            return compare(certified, poll, ['(Intercept)'] + request['roles']['predictors'])
    except (OSError, ValueError, KeyError, subprocess.TimeoutExpired) as exc:
        return {'status': 'fail', 'errors': [str(exc)], 'values': {}}


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('probe', type=Path)
    parser.add_argument('--output', type=Path, required=True)
    args = parser.parse_args()
    reports = {name: run(args.probe, name) for name in ('Wampler1', 'Filip')}
    args.output.write_text(json.dumps(reports, indent=2, allow_nan=False) + '\n', encoding='utf-8')
    for name, report in reports.items():
        print(f"NIST {name}: {report['status']}")
        failures = [(label, field, details) for label, values in report['values'].items()
                    for field, details in values.items() if details['absolute_difference'] > details['bound']]
        # GitHub Actions limits each step to ten error annotations. Preserve a
        # representative signed estimate and standard error for both datasets.
        for label, field, details in failures[:3]:
            print(f"{name} {label}.{field}: actual={details['actual']:.17g}, "
                  f"NIST={details['certified']:.17g}, "
                  f"absolute_difference={details['absolute_difference']:.17g}, "
                  f"bound={details['bound']:.17g}")
        if report['status'] == 'fail' and not failures:
            print(f"{name}: " + '; '.join(report['errors'])[:800])
    return int(any(report['status'] != 'pass' for report in reports.values()))


if __name__ == '__main__':
    sys.exit(main())
