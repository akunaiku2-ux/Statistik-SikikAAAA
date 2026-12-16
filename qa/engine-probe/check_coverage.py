#!/usr/bin/env python3
"""Fail if an implemented catalog method lacks real passing oracle coverage."""
import argparse
import json
import sys
from pathlib import Path

# Explicit mappings identify actual direct-engine comparators, not synthetic fixtures.
ADAPTERS = {
    'general.reg.ols': ('ols_*.json', 'ols-report.json'),
    'general.descriptives.summary': ('summary_*.json', 'summary-report.json'),
}


def validate(catalog, fixtures, reports):
    if not isinstance(catalog, dict) or not isinstance(catalog.get('methods'), list):
        return ['invalid engine catalog']
    errors, seen, implemented = [], set(), set()
    for method in catalog['methods']:
        if not isinstance(method, dict) or not isinstance(method.get('id'), str):
            errors.append('invalid method entry')
            continue
        identity, status = method['id'], method.get('status')
        if identity in seen:
            errors.append(f'{identity}: duplicate ID')
        seen.add(identity)
        if status not in ('implemented', 'planned'):
            errors.append(f'{identity}: invalid status')
        if status == 'implemented':
            implemented.add(identity)
    if not implemented:
        errors.append('no implemented methods found; oracle coverage was not verified')
    for method in sorted(implemented):
        if method not in ADAPTERS:
            errors.append(f'{method}: no real-engine oracle adapter')
            continue
        pattern, report_name = ADAPTERS[method]
        fixture_dir = fixtures / method
        cases = {p.name for p in fixture_dir.glob(pattern) if p.is_file()}
        if not cases:
            errors.append(f'{method}: no matching fixtures')
            continue
        try:
            report = json.loads((reports / report_name).read_text(), parse_constant=lambda v: (_ for _ in ()).throw(ValueError(f'invalid JSON: {v}')))
        except (OSError, ValueError) as exc:
            errors.append(f'{method}: report unavailable or invalid: {exc}')
            continue
        if not isinstance(report, dict) or set(report) != cases:
            errors.append(f'{method}: report does not cover exact fixture set')
            continue
        failed = [name for name, result in report.items() if not isinstance(result, dict) or result.get('status') != 'pass']
        if failed:
            errors.append(f'{method}: non-passing cases: {sorted(failed)}')
    return errors


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('catalog', type=Path)
    parser.add_argument('fixtures', type=Path)
    parser.add_argument('reports', type=Path)
    args = parser.parse_args()
    try:
        catalog = json.loads(args.catalog.read_text(), parse_constant=lambda v: (_ for _ in ()).throw(ValueError(f'invalid JSON: {v}')))
        errors = validate(catalog, args.fixtures, args.reports)
    except (OSError, ValueError, TypeError) as exc:
        print(f'Oracle coverage error: {exc}', file=sys.stderr)
        return 1
    if errors:
        print('\n'.join(errors), file=sys.stderr)
        return 1
    count = sum(m.get('status') == 'implemented' for m in catalog['methods'])
    print(f'{count} implemented catalog methods have real passing fixture reports; planned methods are not numerical passes.')
    return 0


if __name__ == '__main__':
    sys.exit(main())
