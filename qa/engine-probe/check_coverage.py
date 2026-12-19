#!/usr/bin/env python3
"""Fail if an implemented catalog method lacks real passing oracle coverage."""
import argparse
import html
import json
import sys
from pathlib import Path

# Explicit mappings identify actual direct-engine comparators, not synthetic fixtures.
ADAPTERS = {
    'general.reg.ols': ('ols_*.json', 'ols-report.json'),
    'general.descriptives.summary': ('summary_*.json', 'summary-report.json'),
    'general.descriptives.explore': ('explore_*.json', 'explore-report.json'),
    'general.descriptives.frequencies': ('frequency_*.json', 'frequency-report.json'),
    'general.crosstabs.association': ('association_*.json', 'association-report.json'),
}

# The quick PR workflow deliberately executes exactly one fixture per adapter.
# Full coverage remains the default; this map is used only with --pr-subset.
PR_SUBSET_CASES = {
    'general.reg.ols': frozenset({'ols_01.json'}),
    'general.descriptives.summary': frozenset({'summary_01.json'}),
    'general.descriptives.explore': frozenset({'explore_01.json'}),
    'general.descriptives.frequencies': frozenset({'frequency_01.json'}),
    'general.crosstabs.association': frozenset({'association_01.json'}),
}


def validate(catalog, fixtures, reports, subset=None):
    if not isinstance(catalog, dict) or not isinstance(catalog.get('methods'), list):
        return ['invalid engine catalog']
    if subset is not None:
        if not isinstance(subset, dict) or not subset:
            return ['invalid quick PR subset']
        if any(method not in ADAPTERS or not isinstance(cases, (set, frozenset)) or not cases
               for method, cases in subset.items()):
            return ['invalid quick PR subset adapter or empty case set']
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
        if subset is not None and method not in subset:
            errors.append(f'{method}: implemented method is outside the quick PR subset')
            continue
        if method not in ADAPTERS:
            errors.append(f'{method}: no real-engine oracle adapter')
            continue
        pattern, report_name = ADAPTERS[method]
        fixture_dir = fixtures / method
        cases = {p.name for p in fixture_dir.glob(pattern) if p.is_file()}
        expected = cases if subset is None else set(subset[method])
        if not expected.issubset(cases):
            errors.append(f'{method}: quick PR subset fixture is missing: {sorted(expected - cases)}')
            continue
        if not cases:
            errors.append(f'{method}: no matching fixtures')
            continue
        try:
            report = json.loads((reports / report_name).read_text(), parse_constant=lambda v: (_ for _ in ()).throw(ValueError(f'invalid JSON: {v}')))
        except (OSError, ValueError) as exc:
            errors.append(f'{method}: report unavailable or invalid: {exc}')
            continue
        if not isinstance(report, dict) or set(report) != expected:
            label = 'fixture' if subset is None else 'selected fixture'
            errors.append(f'{method}: report does not cover exact {label} set')
            continue
        failed = [name for name, result in report.items() if not isinstance(result, dict) or result.get('status') != 'pass']
        if failed:
            errors.append(f'{method}: non-passing cases: {sorted(failed)}')
    return errors


def summarize(catalog, errors, scope='Available real-engine oracle fixtures; planned status is from the catalog, not a numerical pass'):
    """Summarize actual adapter-report checks, not every potential numerical case."""
    methods = {}
    for item in catalog.get('methods', []):
        if not isinstance(item, dict) or not isinstance(item.get('id'), str):
            continue
        identity = item['id']
        status = item.get('status')
        method_errors = [error for error in errors if error.startswith(identity + ':')]
        if method_errors or status not in ('implemented', 'planned'):
            state = 'fail'
        elif status == 'planned':
            state = 'not_implemented'
        else:
            state = 'pass'
        methods[identity] = {'status': state, 'catalog_status': status, 'errors': method_errors}
    return {'scope': scope, 'overall': 'fail' if errors else 'pass', 'errors': errors, 'methods': methods}


def markdown(summary):
    lines = ['# Direct engine oracle coverage', '', summary['scope'] + '.', '',
             'A pass covers available fixtures only, not all profiles or edge cases.', '',
             '| Method | Catalog | Oracle coverage |', '|---|---|---|']
    for identity, item in sorted(summary['methods'].items()):
        safe_id = html.escape(identity).replace('|', r'\|').replace('\n', ' ').replace('\r', ' ')
        safe_status = html.escape(str(item['catalog_status'])).replace('|', r'\|').replace('\n', ' ').replace('\r', ' ')
        lines.append(f"| {safe_id} | {safe_status} | {item['status']} |")
    return '\n'.join(lines) + '\n'


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('catalog', type=Path)
    parser.add_argument('fixtures', type=Path)
    parser.add_argument('reports', type=Path)
    parser.add_argument('--output', type=Path)
    parser.add_argument('--markdown', type=Path)
    parser.add_argument('--pr-subset', action='store_true',
                        help='Require exactly the explicitly selected quick-PR fixtures; fail on other implemented methods')
    args = parser.parse_args()
    try:
        catalog = json.loads(args.catalog.read_text(), parse_constant=lambda v: (_ for _ in ()).throw(ValueError(f'invalid JSON: {v}')))
        subset = PR_SUBSET_CASES if args.pr_subset else None
        errors = validate(catalog, args.fixtures, args.reports, subset=subset)
        if isinstance(catalog, dict) and isinstance(catalog.get('methods'), list):
            scope = ('Quick PR subset only: ols_01.json, summary_01.json, explore_01.json, frequency_01.json, and association_01.json when implemented; full oracle, remaining fixtures, NIST, and edge cases NOT RUN'
                     if args.pr_subset else
                     'Available real-engine oracle fixtures; planned status is from the catalog, not a numerical pass')
            summary = summarize(catalog, errors, scope=scope)
            if args.output:
                args.output.write_text(json.dumps(summary, indent=2, allow_nan=False) + '\n', encoding='utf-8')
            if args.markdown:
                args.markdown.write_text(markdown(summary), encoding='utf-8')
    except (OSError, ValueError, TypeError) as exc:
        print(f'Oracle coverage error: {exc}', file=sys.stderr)
        return 1
    if errors:
        print('\n'.join(errors), file=sys.stderr)
        return 1
    count = sum(m.get('status') == 'implemented' for m in catalog['methods'])
    if args.pr_subset:
        print(f'Quick PR subset passed for {count} implemented catalog methods; full oracle and remaining fixtures are NOT RUN.')
    else:
        print(f'{count} implemented catalog methods have real passing fixture reports; planned methods are not numerical passes.')
    return 0


if __name__ == '__main__':
    sys.exit(main())
