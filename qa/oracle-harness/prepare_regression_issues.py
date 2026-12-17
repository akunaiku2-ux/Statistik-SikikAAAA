#!/usr/bin/env python3
"""Prepare bounded, evidence-based issue bodies for numerical oracle failures.

Input is untrusted report data. Only checked fixture paths and finite numeric
comparisons are used; no commands from the report are executed.
"""
import json
import math
import re
import sys
from pathlib import Path

METHOD = re.compile(r'^[a-z][a-z0-9_]*(?:\.[a-z][a-z0-9_]*){2,7}$')
FIXTURE = re.compile(r'^[a-z][a-z0-9_]*(?:\.[a-z][a-z0-9_]*){2,7}/[A-Za-z0-9_-]+\.json$')
KEY = re.compile(r'^[a-z][a-z0-9_]{0,79}$')
MAX_REPORT = 10_000_000


def finite(value):
    return not isinstance(value, bool) and isinstance(value, (int, float)) and math.isfinite(value)


def prepare(report, fixture_root, sha, run_url):
    if not re.fullmatch(r'[0-9a-f]{40}', sha):
        raise ValueError('invalid commit hash')
    if not re.fullmatch(r'https://github\.com/[A-Za-z0-9_.-]+/[A-Za-z0-9_.-]+/actions/runs/[0-9]+', run_url):
        raise ValueError('invalid run URL')
    if not isinstance(report, dict) or report.get('schema') != 'statforge.rust-oracle-report.v1' or not isinstance(report.get('cases'), list):
        raise ValueError('invalid report')
    if len(report['cases']) > 10_000:
        raise ValueError('too many cases')
    root = Path(fixture_root).resolve()
    failures = {}
    for case in report['cases']:
        if not isinstance(case, dict) or case.get('status') != 'fail':
            continue
        differences = case.get('differences')
        if not isinstance(differences, list) or not differences:
            continue  # Structural/engine errors are not claimed as numeric regressions.
        method, rel = case.get('method_id'), case.get('fixture')
        if not isinstance(method, str) or not METHOD.fullmatch(method) or not isinstance(rel, str) or not FIXTURE.fullmatch(rel) or rel.split('/')[0] != method:
            raise ValueError('unsafe method or fixture path')
        path = (root / rel).resolve()
        if root not in path.parents or not path.is_file() or path.stat().st_size > 1_000_000:
            raise ValueError('invalid fixture file')
        fixture = json.loads(path.read_text(encoding='utf-8'))
        if fixture.get('method_id') != method or fixture.get('request', {}).get('method_id') != method:
            raise ValueError('fixture method mismatch')
        expected = fixture.get('expected')
        tolerance = fixture.get('tolerance')
        if not isinstance(expected, dict) or not isinstance(tolerance, dict) or not all(finite(tolerance.get(k)) and tolerance[k] >= 0 for k in ('abs', 'rel')):
            raise ValueError('invalid fixture expected/tolerance')
        clean = []
        for difference in differences:
            if not isinstance(difference, dict) or not isinstance(difference.get('key'), str) or not KEY.fullmatch(difference['key']):
                raise ValueError('invalid difference key')
            key = difference['key']
            if key not in expected or not all(finite(difference.get(k)) for k in ('actual', 'expected', 'difference', 'tolerance')) or not finite(expected[key]):
                raise ValueError('non-finite or missing difference')
            actual, target = difference['actual'], expected[key]
            delta, bound = abs(actual - target), tolerance['abs'] + tolerance['rel'] * abs(target)
            if not all(map(math.isfinite, (delta, bound))) or target != difference['expected'] or delta <= bound:
                raise ValueError('difference is not supported by fixture')
            if not math.isclose(delta, difference['difference'], rel_tol=1e-12, abs_tol=0) or not math.isclose(bound, difference['tolerance'], rel_tol=1e-12, abs_tol=0):
                raise ValueError('difference or tolerance inconsistent')
            clean.append({'key': key, 'R': target, 'Rust': actual, 'absolute_difference': delta, 'allowed': bound})
        if len(clean) > 100:
            raise ValueError('too many differences')
        example = {'fixture': rel, 'request': fixture['request'], 'dataset': fixture['dataset'], 'differences': clean}
        encoded = json.dumps(example, ensure_ascii=True, indent=2, allow_nan=False)
        if len(encoded) > 20_000 or '```' in encoded:
            raise ValueError('unsafe or oversized fixture example')
        failures.setdefault(method, []).append((encoded, fixture['request'].get('roles', {})))
    issues = {}
    for method, examples in sorted(failures.items()):
        body = (f'Independent R-vs-Rust numerical discrepancy on commit `{sha}`.\n\n'
                f'Action run: {run_url}\n\n'
                'Minimal fixture request, input data and measured differences (one example):\n\n'
                f'```json\n{examples[0][0]}\n```\n\n'
                + ('The harness maps fixture roles y/x to dependent/predictors and intercept to include_intercept.\n\n' if method == 'general.reg.ols' and set(examples[0][1]) == {'y', 'x'} else '')
                + f'Total failing fixture cases for this method: {len(examples)}. '
                'Potential causes include numeric implementation or profile/option conventions; '
                'the cause is not established. Planned methods are not numerical passes. '
                'See run artifacts for all cases. This is host Rust evidence, not Android JNI.\n')
        issues[method] = body
    return issues


def main():
    try:
        report_path, fixture_root, output = map(Path, sys.argv[1:4])
        sha, url = sys.argv[4:6]
        if report_path.stat().st_size > MAX_REPORT:
            raise ValueError('oversized report')
        report = json.loads(report_path.read_text(encoding='utf-8'), parse_constant=lambda x: (_ for _ in ()).throw(ValueError(x)))
        issues = prepare(report, fixture_root, sha, url)
        if output.exists() or output.is_symlink():
            raise ValueError('issue output directory must not already exist')
        output.mkdir(parents=True)
        for method, body in issues.items():
            (output / f'{method}.md').write_text(body, encoding='utf-8')
    except (IndexError, OSError, ValueError, TypeError, KeyError, OverflowError) as exc:
        print(f'Oracle issue preparation failed: {exc}', file=sys.stderr)
        return 1
    print(f'Prepared {len(issues)} numeric regression issue(s); infrastructure errors were not classified as numeric failures.')
    return 0


if __name__ == '__main__':
    sys.exit(main())
