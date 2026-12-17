#!/usr/bin/env python3
"""Compare certified parameters and observations, ignoring formatting only."""
import re
import sys
from decimal import Decimal
from pathlib import Path


def parse(path):
    lines = path.read_text(encoding='utf-8').splitlines()
    if not any('NIST/ITL StRD' in line for line in lines):
        raise ValueError('missing NIST StRD marker')
    coefficients = {}
    observations = []
    in_data = False
    for line in lines:
        parts = line.split()
        if len(parts) >= 2 and parts[0] == 'Data:' and parts[1] == 'y':
            in_data = True
            continue
        if in_data and parts:
            if len(parts) != 7:
                raise ValueError('Longley observation must have seven values')
            observations.append(tuple(Decimal(value) for value in parts))
        elif not in_data and len(parts) >= 3 and re.fullmatch(r'B[0-6]', parts[0]):
            if parts[0] in coefficients:
                raise ValueError('duplicate certified coefficient')
            coefficients[parts[0]] = (Decimal(parts[1]), Decimal(parts[2]))
    if len(coefficients) != 7 or len(observations) != 16:
        raise ValueError('Longley must have seven certified coefficients and 16 observations')
    return coefficients, observations


def main():
    a, b = Path(sys.argv[1]), Path(sys.argv[2])
    if parse(a) != parse(b):
        raise ValueError('official and committed Longley numeric values differ')
    print('Longley observations, coefficients and standard deviations match in the two input files.')


if __name__ == '__main__':
    main()
