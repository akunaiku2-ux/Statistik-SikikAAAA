#!/usr/bin/env python3
"""Fail closed unless the exact real host native bridge test ran once and passed."""
import sys
import xml.etree.ElementTree as ET
from pathlib import Path


def verify(directory):
    cases = {}
    required = {'realHostGatewayRunsSummaryAndForwardsNativeErrors', 'realHostGatewayRunsSummaryOracleFixtures',
                'realHostGatewayRunsOlsOracleFixtures', 'realHostGatewayRunsMultivariateOlsFixtures'}
    for path in Path(directory).glob('TEST-*.xml'):
        root = ET.parse(path).getroot()
        if root.tag not in {'testsuite', 'testsuites'}:
            raise ValueError('invalid JUnit root')
        for suite in root.iter():
            if suite.tag not in {'testsuite', 'testsuites'}:
                continue
            for key in ('failures', 'errors', 'skipped', 'disabled'):
                count = suite.get(key)
                if count is not None and (not count.isascii() or not count.isdigit() or len(count) > 9 or int(count) != 0):
                    raise ValueError(f'suite reports invalid or nonzero {key}')
            tests = suite.get('tests')
            if tests is not None and (not tests.isascii() or not tests.isdigit() or len(tests) > 9
                                      or (int(tests) == 0 and next(suite.iter('testcase'), None) is not None)):
                raise ValueError('invalid suite test count')
        for case in root.iter('testcase'):
            if case.get('classname') == 'id.statforge.hostbridge.HostBridgeTest' and case.get('name') in required:
                name = case.get('name')
                if name in cases:
                    raise ValueError('duplicate required host bridge testcase')
                status = case.get('status', '').strip().lower()
                result = case.get('result', '').strip().lower()
                valid = {'', 'run', 'passed', 'success', 'completed'}
                if status not in valid or result not in valid or any(case.find(tag) is not None for tag in ('failure', 'error', 'skipped')):
                    raise ValueError('required host bridge test did not pass')
                cases[name] = case
    if set(cases) != required:
        raise ValueError('expected all passing real host native bridge tests')
    return len(required)


def main():
    try:
        print(f'{verify(sys.argv[1])} real host JNA/UniFFI bridge test passed; not Android or device JNI.')
    except (IndexError, OSError, ValueError, ET.ParseError) as exc:
        print(f'Host bridge evidence failed: {exc}', file=sys.stderr)
        return 1
    return 0


if __name__ == '__main__':
    sys.exit(main())
