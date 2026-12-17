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
            # Prefer any failure/error over skipped when a malformed producer
            # supplies more than one result element. Unknown explicit states
            # are errors, not evidence of successful execution.
            outcomes = [child for child in case if child.tag in {'failure', 'error', 'skipped'}]
            failure = next((child for child in outcomes if child.tag in {'failure', 'error'}), None)
            skipped = next((child for child in outcomes if child.tag == 'skipped'), None)
            status = case.get('status', '').strip().lower()
            result = case.get('result', '').strip().lower()
            skipped_states = {'notrun', 'not_run', 'skipped', 'disabled', 'suppressed'}
            failed_states = {'failed', 'failure', 'error'}
            valid_status = {'', 'run', 'passed', 'success', 'completed'} | skipped_states | failed_states
            valid_result = {'', 'run', 'passed', 'success', 'completed'} | skipped_states | failed_states
            message = ''
            if failure is not None:
                state = failure.tag
                message = failure.get('message') or failure.text or ''
            elif status in failed_states or result in failed_states:
                state, message = 'failure', 'test attributes report failure'
            elif skipped is not None or status in skipped_states or result in skipped_states:
                state = 'skipped'
                if skipped is not None:
                    message = skipped.get('message') or skipped.text or ''
            elif status not in valid_status or result not in valid_result:
                state, message = 'error', f'unrecognized status/result: {status!r}/{result!r}'
            else:
                state = 'passed'
            cases.append({'class': case.get('classname', ''), 'name': case.get('name', ''),
                          'state': state, 'message': message[:600]})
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
        return int(args.started)
    counts = {state: sum(case['state'] == state for case in cases)
              for state in ('passed', 'failure', 'error', 'skipped')}
    print('::notice::Instrumentation XML case records: ' + ', '.join(
        f'{state}={count}' for state, count in counts.items()) +
        '; these are XML records, not deduplicated test identities.')
    for case in cases:
        message = json.dumps(case, ensure_ascii=True).replace('%', '%25').replace('\r', '%0D').replace('\n', '%0A')
        print(f"::{'error' if case['state'] in {'failure', 'error'} else 'notice'}::{message}")
    return int(any(case['state'] in {'failure', 'error'} for case in cases) or not counts['passed'])


if __name__ == '__main__':
    sys.exit(main())
