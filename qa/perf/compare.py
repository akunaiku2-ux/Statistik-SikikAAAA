#!/usr/bin/env python3
"""Validate performance measurement and optionally compare a same-runner baseline."""
import argparse
import json
import math
import sys
from pathlib import Path


def valid(data):
    if not isinstance(data, dict) or data.get('rows') != 100_000 or data.get('columns') != 30:
        raise ValueError('expected 100000 rows and 30 columns')
    for key in ('duration_ms', 'cancel_ms', 'peak_rss_kib'):
        value = data.get(key)
        if isinstance(value, bool) or not isinstance(value, (int, float)) or not math.isfinite(value) or value <= 0:
            raise ValueError(f'{key} must be finite and positive')
    if data['cancel_ms'] > 1000:
        raise ValueError('cancellation exceeds one second')
    return data


def compare(current, baseline, limit=0.25):
    current, baseline = valid(current), valid(baseline)
    return {key: current[key] / baseline[key] - 1 for key in ('duration_ms', 'peak_rss_kib')
            if current[key] / baseline[key] - 1 > limit}


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('current', type=Path)
    parser.add_argument('--baseline', type=Path, help='trusted baseline from comparable runner; optional')
    args = parser.parse_args()
    try:
        current = valid(json.loads(args.current.read_text()))
        print(json.dumps(current, sort_keys=True))
        if args.baseline:
            regressions = compare(current, json.loads(args.baseline.read_text()))
            if regressions:
                print('Regression >25%: ' + json.dumps(regressions), file=sys.stderr)
                return 1
            print('Baseline comparison passed (25% threshold).')
        else:
            print('No trusted baseline supplied: regression comparison NOT RUN.')
    except (ValueError, TypeError, OSError, ZeroDivisionError) as exc:
        print(f'Performance check failed: {exc}', file=sys.stderr)
        return 1
    return 0


if __name__ == '__main__':
    sys.exit(main())
