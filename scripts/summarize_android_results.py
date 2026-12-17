#!/usr/bin/env python3
"""Summarize Android instrumentation XMLs without claiming execution when absent."""
import argparse
import json
import sys
import xml.etree.ElementTree as ET
from pathlib import Path


def summarize(directory):
    cases = []
    for path in sorted(Path(directory).rglob('*.xml')):
        try:
            root = ET.parse(path).getroot()
        except (ET.ParseError, OSError) as exc:
            raise ValueError(f'unreadable result {path}: {exc}') from exc
        for case in root.iter('testcase'):
            failure = next((child for child in case if child.tag in {'failure', 'error', 'skipped'}), None)
            # Some JUnit producers record a test as not run in attributes
            # rather than a <skipped> element. Never turn that into a pass.
            status = case.get('status', '').strip().lower()
            result = case.get('result', '').strip().lower()
            not_run = status in {'notrun', 'not_run', 'skipped', 'disabled'} or result in {'skipped', 'suppressed', 'notrun'}
            state = failure.tag if failure is not None else ('skipped' if not_run else 'passed')
            cases.append({'class': case.get('classname', ''), 'name': case.get('name', ''),
                          'state': state,
                          'message': ((failure.get('message') or failure.text or '')[:600] if failure is not None else '')})
    return cases


def main():
    parser = argparse.ArgumentParser()
    parser.add_argument('directory')
    parser.add_argument('--started', action='store_true')
    args = parser.parse_args()
    try:
        cases = summarize(args.directory)
    except ValueError as exc:
        print(f'::warning::Instrumentation result could not be parsed: {exc}')
        return 1
    if not cases:
        print('::warning::No instrumentation test cases found; device execution is not proven' +
              (' (test script started).' if args.started else ' (test script did not start).'))
        return 0
    for case in cases:
        message = json.dumps(case, ensure_ascii=True).replace('%', '%25').replace('\r', '%0D').replace('\n', '%0A')
        print(f"::{'error' if case['state'] in {'failure', 'error'} else 'notice'}::{message}")
    return int(any(case['state'] in {'failure', 'error'} for case in cases))


if __name__ == '__main__':
    sys.exit(main())
