#!/usr/bin/env python3
"""Compare certified estimates/standard deviations and observations of two StRD copies."""
import re
import sys
from decimal import Decimal, InvalidOperation
from pathlib import Path

SPECS = {'Norris': ({'B0', 'B1'}, 36), 'NoInt1': ({'B1'}, 11),
         'Filip': ({f'B{i}' for i in range(11)}, 82),
         'Wampler1': ({f'B{i}' for i in range(6)}, 21)}


def parse(path, name):
    if name not in SPECS:
        raise ValueError('unsupported dataset')
    lines = path.read_text(encoding='utf-8').splitlines()
    if not any('NIST/ITL StRD' in line for line in lines):
        raise ValueError('missing NIST StRD marker')
    if not any(re.fullmatch(rf'\s*Dataset Name:\s+{name}\s+\({name}\.dat\)\s*', line) for line in lines):
        raise ValueError('dataset identity mismatch')
    expected_coefficients, expected_rows = SPECS[name]
    coefficients, observations = {}, []
    in_data = False
    for line in lines:
        parts = line.split()
        if parts == ['Data:', 'y', 'x']:
            if in_data:
                raise ValueError('duplicate data header')
            in_data = True
            continue
        if in_data and parts:
            if len(parts) != 2:
                raise ValueError('observation must have two values')
            row = tuple(Decimal(value) for value in parts)
            if not all(value.is_finite() for value in row):
                raise ValueError('non-finite observation')
            observations.append(row)
        elif not in_data and parts and re.fullmatch(r'B\d+', parts[0]):
            if len(parts) != 3 or parts[0] in coefficients:
                raise ValueError('malformed or duplicate certified coefficient')
            pair = (Decimal(parts[1]), Decimal(parts[2]))
            if not all(value.is_finite() for value in pair):
                raise ValueError('non-finite certified coefficient')
            coefficients[parts[0]] = pair
    if set(coefficients) != expected_coefficients or len(observations) != expected_rows:
        raise ValueError('unexpected coefficient or observation count')
    return coefficients, observations


def main():
    try:
        if len(sys.argv) != 4:
            raise ValueError('usage: compare_simple.py Norris|NoInt1|Filip|Wampler1 COMMITTED OFFICIAL')
        name, committed, official = sys.argv[1:]
        if parse(Path(committed), name) != parse(Path(official), name):
            raise ValueError('official and committed numerical values differ')
    except (OSError, ValueError, InvalidOperation) as exc:
        print(f'NIST source check failed: {exc}', file=sys.stderr)
        return 1
    print(f'{name}: observations, certified estimates and standard deviations match numerically.')
    return 0


if __name__ == '__main__':
    sys.exit(main())
