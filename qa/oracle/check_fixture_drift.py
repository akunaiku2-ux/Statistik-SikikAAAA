#!/usr/bin/env python3
"""Compare stored R fixtures to another generation, not to a Rust engine."""
import json
import math
import sys
from pathlib import Path


def verify(baseline, generated):
    old = {p.relative_to(baseline).as_posix(): p for p in baseline.glob('*/*.json')}
    new = {p.relative_to(generated).as_posix(): p for p in generated.glob('*/*.json')}
    if not old or old.keys() != new.keys():
        raise ValueError(f'fixture set differs: missing={sorted(old.keys()-new.keys())}, extra={sorted(new.keys()-old.keys())}')
    for name in sorted(old):
        a = json.loads(old[name].read_text())
        b = json.loads(new[name].read_text())
        for field in ('method_id', 'profile', 'request', 'dataset', 'tolerance', 'seed'):
            if a[field] != b[field]:
                raise ValueError(f'{name}: {field} differs')
        if a['expected'].keys() != b['expected'].keys():
            raise ValueError(f'{name}: expected fields differ')
        for key, expected in a['expected'].items():
            actual = b['expected'][key]
            if not math.isfinite(actual) or not math.isclose(actual, expected, rel_tol=0, abs_tol=a['tolerance']['abs']):
                raise ValueError(f'{name}: {key} differs: stored={expected}, generated={actual}')
    print(f'{len(old)} stored fixture values match the regenerated R references within absolute tolerance.')


if __name__ == '__main__':
    verify(Path(sys.argv[1]), Path(sys.argv[2]))
