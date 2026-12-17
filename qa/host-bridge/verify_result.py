#!/usr/bin/env python3
"""Fail closed unless the exact real host native bridge test ran once and passed."""
import sys
import xml.etree.ElementTree as ET
from pathlib import Path


def verify(directory):
    cases = []
    for path in Path(directory).glob('TEST-*.xml'):
        root = ET.parse(path).getroot()
        for case in root.iter('testcase'):
            if (case.get('classname'), case.get('name')) == ('id.statforge.hostbridge.HostBridgeTest', 'realHostGatewayRunsSummaryAndForwardsNativeErrors'):
                cases.append(case)
    if len(cases) != 1 or any(cases[0].find(tag) is not None for tag in ('failure', 'error', 'skipped')):
        raise ValueError('expected exactly one passing real host native bridge test')
    return 1


def main():
    try:
        print(f'{verify(sys.argv[1])} real host JNA/UniFFI bridge test passed; not Android or device JNI.')
    except (IndexError, OSError, ValueError, ET.ParseError) as exc:
        print(f'Host bridge evidence failed: {exc}', file=sys.stderr)
        return 1
    return 0


if __name__ == '__main__':
    sys.exit(main())
