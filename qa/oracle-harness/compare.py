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


def compare(fixture, response):
    if response is None:
        return {'status': 'not_run', 'differences': []}
    if not isinstance(response, dict):
        return {'status': 'fail', 'differences': [{'error': 'response must be an object'}]}
    if response.get('status') == 'planned':
        return {'status': 'not_implemented', 'differences': []}
    if response.get('status') != 'implemented' or not isinstance(response.get('values'), dict):
        return {'status': 'fail', 'differences': [{'error': 'invalid status or values'}]}
    if not isinstance(fixture.get('expected'), dict) or not fixture['expected']:
        raise ValueError('fixture expected must be a non-empty object')
    for key, value in fixture['expected'].items():
        if isinstance(value, bool) or not isinstance(value, (int, float)) or not math.isfinite(value):
            raise ValueError(f'invalid fixture expected value: {key}')
    values = response['values']
    differences = []
    for key, expected in fixture['expected'].items():
        actual = values.get(key)
        if isinstance(actual, bool) or not isinstance(actual, (int, float)) or not math.isfinite(actual):
            differences.append({'key': key, 'expected': expected, 'actual': None, 'error': 'missing or non-finite number'})
            continue
        delta = abs(actual - expected)
        bound = fixture['tolerance']['abs'] + fixture['tolerance']['rel'] * abs(expected)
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
    return {'cases': cases, 'counts': {status: sum(c['status'] == status for c in cases)
            for status in ('pass', 'fail', 'not_implemented', 'not_run')}}


def main():
    parser = argparse.ArgumentParser()
    parser.add_argument('fixture_root', type=Path)
    parser.add_argument('responses', type=Path)
    parser.add_argument('--output', type=Path, required=True)
    args = parser.parse_args()
    responses = json.loads(args.responses.read_text())
    if not isinstance(responses, dict):
        parser.error('responses must be a JSON object')
    result = report(args.fixture_root, responses)
    args.output.write_text(json.dumps(result, indent=2, allow_nan=False) + '\n')
    print(json.dumps(result['counts']))
    # An incomplete run must never be confused with a fully passing run.
    return 1 if any(result['counts'][s] for s in ('fail', 'not_run')) else 0


if __name__ == '__main__':
    raise SystemExit(main())
