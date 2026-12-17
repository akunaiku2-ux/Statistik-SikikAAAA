#!/usr/bin/env python3
"""Require evidence that both adapter unit tests actually ran and passed."""
import sys
import xml.etree.ElementTree as ET
from pathlib import Path

REQUIRED = {'unsignedConversionsAreChecked', 'nativeErrorPayloadIsForwardedWithoutModification'}


def verify(directory):
    cases = {}
    for path in Path(directory).glob('TEST-*.xml'):
        root = ET.parse(path).getroot()
        for case in root.iter('testcase'):
            if case.get('classname') == 'id.statforge.bridge.NumbersTest':
                name = case.get('name')
                if name in cases:
                    raise ValueError(f'duplicate test result: {name}')
                cases[name] = not any(case.find(tag) is not None for tag in ('failure', 'error', 'skipped'))
    if any(not cases.get(name, False) for name in REQUIRED):
        raise ValueError(f'missing, failed or skipped required bridge tests: {cases}')
    return len(REQUIRED)


if __name__ == '__main__':
    try:
        print(f'{verify(sys.argv[1])} required bridge unit tests passed')
    except (OSError, ValueError, IndexError, ET.ParseError) as exc:
        print(f'Bridge test evidence failed: {exc}', file=sys.stderr)
        sys.exit(1)
