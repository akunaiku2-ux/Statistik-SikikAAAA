#!/usr/bin/env python3
"""Fail closed unless the exact real host native bridge test ran once and passed."""
import sys
import xml.etree.ElementTree as ET
from pathlib import Path


def verify(directory):
    cases = {}
    required = {'realHostGatewayRunsSummaryAndForwardsNativeErrors', 'realHostGatewayRunsSummaryOracleFixtures', 'realHostGatewayRunsOlsOracleFixtures', 'realHostGatewayRunsMultivariateOlsFixtures'}
    for path in Path(directory).glob('TEST-*.xml'):
        root = ET.parse(path).getroot()
        for case in root.iter('testcase'):
            if case.get('classname') == 'id.statforge.hostbridge.HostBridgeTest' and case.get('name') in required:
                name = case.get('name')
                if name in cases:
                    raise ValueError('duplicate required host bridge testcase')
                cases[name] = case
    if set(cases) != required or any(case.find(tag) is not None for case in cases.values() for tag in ('failure', 'error', 'skipped')):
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
