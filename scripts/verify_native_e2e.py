#!/usr/bin/env python3
"""Require an actual successful native bridge instrumentation test result."""
import argparse
import sys
from pathlib import Path

from summarize_android_results import summarize

CLASS = 'id.statforge.platforme2e.NativeEngineSmokeTest'
METHOD = 'realBridgeLoadsSampleAndRunsSummary'


def verify(directory):
    cases = summarize(directory)
    matches = [case for case in cases if case['class'] == CLASS and case['name'] == METHOD]
    if len(matches) != 1 or matches[0]['state'] != 'passed':
        raise ValueError(f'expected exactly one passed {CLASS}.{METHOD}; found {matches!r}')
    if any(case['state'] != 'passed' for case in cases):
        raise ValueError('instrumentation results contain a failed, errored, or skipped test')
    return matches[0]


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('directory', type=Path)
    args = parser.parse_args()
    try:
        verify(args.directory)
    except ValueError as exc:
        print(f'::error::Native E2E result verification failed: {exc}', file=sys.stderr)
        return 1
    print(f'Confirmed successful instrumentation result: {CLASS}.{METHOD}')
    return 0


if __name__ == '__main__':
    sys.exit(main())
