#!/usr/bin/env python3
"""Fail closed on incomplete, inconsistent, or fabricated status claims in harness reports.

This validates report structure against the actual catalog and fixture names;
it cannot independently prove that the engine ran (CI runs the binary directly).
"""
import json
import sys
from pathlib import Path


def validate(fixtures, catalog, report):
    if not isinstance(catalog, dict) or not isinstance(catalog.get('methods'), list):
        raise ValueError('invalid catalog')
    statuses = {}
    for item in catalog['methods']:
        if not isinstance(item, dict) or not isinstance(item.get('id'), str) or item['id'] in statuses or item.get('status') not in ('planned', 'implemented'):
            raise ValueError('invalid or duplicate catalog method')
        statuses[item['id']] = item['status']
    if not statuses or not isinstance(report, dict) or report.get('schema') != 'statforge.rust-oracle-report.v1' or report.get('errors') != []:
        raise ValueError('invalid or failing Rust oracle report')
    cases = report.get('cases')
    methods = report.get('methods')
    if not isinstance(cases, list) or not isinstance(methods, dict):
        raise ValueError('missing cases or method summary')
    paths = sorted(Path(fixtures).glob('*/*.json'))
    if not paths:
        raise ValueError('no fixtures')
    expected = {p.relative_to(fixtures).as_posix(): p for p in paths}
    if len(expected) != len(paths):
        raise ValueError('duplicate fixture path')
    seen, counted = set(), {}
    for case in cases:
        if not isinstance(case, dict):
            raise ValueError('invalid case')
        path, method = case.get('fixture'), case.get('method_id')
        if not isinstance(path, str) or path not in expected or path in seen or not isinstance(method, str):
            raise ValueError('unknown or duplicate case')
        seen.add(path)
        fixture = json.loads(expected[path].read_text(encoding='utf-8'))
        if fixture.get('method_id') != method or expected[path].parent.name != method or method not in statuses:
            raise ValueError('fixture identity mismatch')
        state = 'pass' if statuses[method] == 'implemented' else 'not_implemented'
        if case.get('status') != state or case.get('differences') != [] or 'error' in case:
            raise ValueError(f'{path}: failed, incomplete or inconsistent result')
        counted.setdefault(method, {'pass': 0, 'fail': 0, 'not_implemented': 0})[state] += 1
    for method, counts in counted.items():
        counts['status'] = 'pass' if statuses[method] == 'implemented' else 'not_implemented'
    if (seen != set(expected) or methods != counted or
            any(type(row.get(key)) is not int for row in methods.values() if isinstance(row, dict)
                for key in ('pass', 'fail', 'not_implemented'))):
        raise ValueError('missing fixture cases or inconsistent summary counts')
    if any(status == 'implemented' and method not in counted for method, status in statuses.items()):
        raise ValueError('implemented method without fixtures')
    return {'pass': sum(row['pass'] for row in counted.values()),
            'not_implemented': sum(row['not_implemented'] for row in counted.values()),
            'methods': len(counted)}


def main():
    try:
        fixtures = Path(sys.argv[1])
        catalog = json.loads(Path(sys.argv[2]).read_text(encoding='utf-8'))
        report = json.loads(Path(sys.argv[3]).read_text(encoding='utf-8'))
        counts = validate(fixtures, catalog, report)
    except (IndexError, OSError, ValueError, TypeError, KeyError) as exc:
        print(f'Rust oracle report verification failed: {exc}', file=sys.stderr)
        return 1
    print('::notice::Rust fixture harness counts: ' + json.dumps(counts, sort_keys=True) + '; planned cases are not numerical passes.')
    return 0


if __name__ == '__main__':
    sys.exit(main())
