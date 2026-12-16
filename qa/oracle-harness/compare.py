#!/usr/bin/env python3
"""Compare extracted engine values to R fixtures, without inventing a bridge.

Input: fixture root and one JSON document mapping relative fixture paths to
{"status":"implemented", "values":{...}} or {"status":"planned"}. Missing
responses are reported as not_run, not as success or not_implemented.
"""
import argparse
import json
import math
from pathlib import Path


def finite_number(value):
    if isinstance(value, bool) or not isinstance(value, (int, float)):
        return False
    try:
        return math.isfinite(value)
    except OverflowError:
        return False


def compare(fixture, response):
    if not isinstance(fixture, dict) or not isinstance(fixture.get('expected'), dict) or not fixture['expected']:
        raise ValueError('fixture expected must be a non-empty object')
    for key, value in fixture['expected'].items():
        if not finite_number(value):
            raise ValueError(f'invalid fixture expected value: {key}')
    tolerance = fixture.get('tolerance')
    if not isinstance(tolerance, dict):
        raise ValueError('fixture tolerance must be an object')
    for name in ('abs', 'rel'):
        value = tolerance.get(name)
        if not finite_number(value) or value < 0:
            raise ValueError(f'invalid fixture tolerance: {name}')
    for key, expected in fixture['expected'].items():
        if not finite_number(tolerance['abs'] + tolerance['rel'] * abs(expected)):
            raise ValueError(f'non-finite comparison bound: {key}')
    if response is None:
        return {'status': 'not_run', 'differences': []}
    if not isinstance(response, dict):
        return {'status': 'fail', 'differences': [{'error': 'response must be an object'}]}
    if response.get('status') == 'planned':
        return {'status': 'not_implemented', 'differences': []}
    if response.get('status') != 'implemented' or not isinstance(response.get('values'), dict):
        return {'status': 'fail', 'differences': [{'error': 'invalid status or values'}]}
    values = response['values']
    differences = []
    for key, expected in fixture['expected'].items():
        actual = values.get(key)
        if not finite_number(actual):
            differences.append({'key': key, 'expected': expected, 'actual': None, 'error': 'missing or non-finite number'})
            continue
        delta = abs(actual - expected)
        bound = tolerance['abs'] + tolerance['rel'] * abs(expected)
        if not finite_number(delta):
            differences.append({'key': key, 'expected': expected, 'actual': actual, 'error': 'difference overflow'})
            continue
        if not finite_number(bound):
            raise ValueError(f'non-finite comparison bound: {key}')
        if delta > bound:
            differences.append({'key': key, 'expected': expected, 'actual': actual, 'difference': delta, 'tolerance': bound})
    return {'status': 'fail' if differences else 'pass', 'differences': differences}


def report(root, responses):
    cases = []
    for path in sorted(root.glob('*/*.json')):
        fixture = json.loads(path.read_text())
        relative = path.relative_to(root).as_posix()
        cases.append({'fixture': relative, 'method_id': fixture['method_id'], **compare(fixture, responses.get(relative))})
    if not cases:
        raise ValueError('No fixtures found')
    unknown = set(responses) - {case['fixture'] for case in cases}
    if unknown:
        raise ValueError(f'Responses reference unknown fixtures: {sorted(unknown)}')
    statuses = ('pass', 'fail', 'not_implemented', 'not_run')
    counts = {status: sum(c['status'] == status for c in cases) for status in statuses}
    methods = {}
    for method in sorted({c['method_id'] for c in cases}):
        selected = [c for c in cases if c['method_id'] == method]
        method_counts = {status: sum(c['status'] == status for c in selected) for status in statuses}
        if method_counts['fail'] or (method_counts['pass'] and method_counts['not_implemented']):
            overall = 'fail'
        elif method_counts['not_run']:
            overall = 'not_run'
        elif method_counts['pass']:
            overall = 'pass'
        else:
            overall = 'not_implemented'
        methods[method] = {'status': overall, 'counts': method_counts}
    return {'cases': cases, 'counts': counts, 'methods': methods}


def markdown(result):
    lines = ['# Oracle comparison', '',
             'Extracted input values are not proof of a real engine run.', '',
             '| Method | Status | Pass | Fail | Not implemented | Not run |',
             '|---|---|---:|---:|---:|---:|']
    for method, entry in result['methods'].items():
        counts = entry['counts']
        safe_method = method.replace('|', '\\|').replace('\n', ' ')
        lines.append(f"| {safe_method} | {entry['status']} | {counts['pass']} | {counts['fail']} | {counts['not_implemented']} | {counts['not_run']} |")
    return '\n'.join(lines) + '\n'


def main():
    parser = argparse.ArgumentParser()
    parser.add_argument('fixture_root', type=Path)
    parser.add_argument('responses', type=Path)
    parser.add_argument('--output', type=Path, required=True)
    parser.add_argument('--markdown', type=Path)
    args = parser.parse_args()
    responses = json.loads(args.responses.read_text())
    if not isinstance(responses, dict):
        parser.error('responses must be a JSON object')
    result = report(args.fixture_root, responses)
    args.output.write_text(json.dumps(result, indent=2, allow_nan=False) + '\n')
    if args.markdown:
        args.markdown.write_text(markdown(result), encoding='utf-8')
    print(json.dumps(result['counts']))
    # An incomplete run must never be confused with a fully passing run.
    return 1 if any(entry['status'] in ('fail', 'not_run') for entry in result['methods'].values()) else 0


if __name__ == '__main__':
    raise SystemExit(main())
