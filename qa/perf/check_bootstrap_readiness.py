#!/usr/bin/env python3
"""Prevent a planned bootstrap benchmark from being reported as executed."""
import json
import sys
from pathlib import Path

METHOD = 'sem.pls.bootstrap'


def check(catalog):
    if not isinstance(catalog, dict) or not isinstance(catalog.get('methods'), list):
        raise ValueError('catalog methods missing')
    matches = [item for item in catalog['methods'] if isinstance(item, dict) and item.get('id') == METHOD]
    if len(matches) != 1:
        raise ValueError('bootstrap method absent or duplicated in catalog')
    status = matches[0].get('status')
    if status == 'planned':
        return 'planned'
    if status == 'implemented':
        return 'implemented'
    raise ValueError('unknown bootstrap method status')


def main():
    try:
        status = check(json.loads(Path(sys.argv[1]).read_text()))
    except (IndexError, OSError, ValueError, TypeError) as exc:
        print(f'::error::Bootstrap readiness check failed: {exc}', file=sys.stderr)
        return 1
    if status == 'implemented':
        print('::error::Bootstrap is implemented but no 5000-replicate benchmark exists; add and validate the real workload.', file=sys.stderr)
        return 1
    print('Bootstrap 5000× benchmark NOT RUN: sem.pls.bootstrap remains planned; this is not a performance pass.')
    return 0


if __name__ == '__main__':
    sys.exit(main())
