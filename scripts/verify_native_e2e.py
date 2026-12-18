#!/usr/bin/env python3
"""Require an actual successful native bridge instrumentation test result."""
import argparse
import sys
import xml.etree.ElementTree as ET
from pathlib import Path

from summarize_android_results import summarize

CLASS = 'id.statforge.platforme2e.NativeEngineSmokeTest'
METHOD = 'realBridgeLoadsSampleAndRunsSummary'
FILTER_METHOD = 'realBridgeFiltersMissingCasesAndRestoresHistory'
WEIGHT_METHOD = 'realBridgeRunsGroupedFrequencySummary'
COMPUTE_METHOD = 'realBridgeComputesRawColumnsWithFilterAndHistory'
RECODE_METHOD = 'realBridgeRecodesTypedMissingValuesAndHistory'
DUMMY_METHOD = 'realBridgeCreatesIndicatorsFromRawCasesAndMissing'
SORT_METHOD = 'realBridgeSortsMultipleKeysWithFilterWeightAndHistory'
PROFILE_METHOD = 'realBridgeProfilesAndExportsGoldenV1Shapes'
REQUIRED_METHODS = (METHOD, FILTER_METHOD, WEIGHT_METHOD, COMPUTE_METHOD, RECODE_METHOD, DUMMY_METHOD, SORT_METHOD, PROFILE_METHOD)


def verify(directory):
    # JUnit can record an infrastructure error at suite level without a
    # matching failed testcase. Do not accept such a report as proof.
    for path in sorted(Path(directory).rglob('*.xml')):
        try:
            root = ET.parse(path).getroot()
        except (ET.ParseError, OSError) as exc:
            raise ValueError(f'unreadable result {path}: {exc}') from exc
        if root.tag not in {'testsuite', 'testsuites'}:
            raise ValueError(f'unexpected JUnit result root: {root.tag!r}')
        for suite in root.iter():
            if suite.tag not in {'testsuite', 'testsuites'}:
                continue
            # Some JUnit producers report an initialization failure directly
            # under the suite, without counters or a testcase.
            if any(child.tag in {'failure', 'error', 'skipped'} for child in suite):
                raise ValueError('suite contains a non-passing outcome')
            for key in ('failures', 'errors', 'skipped', 'disabled'):
                count = suite.get(key)
                if count is not None:
                    if not count.isascii() or not count.isdigit() or len(count) > 9:
                        raise ValueError(f'invalid suite {key} count')
                    if int(count) != 0:
                        raise ValueError(f'suite reports {key}={count}')
            tests = suite.get('tests')
            if tests is not None:
                if not tests.isascii() or not tests.isdigit() or len(tests) > 9:
                    raise ValueError('invalid suite tests count')
                actual = sum(1 for _ in suite.iter('testcase'))
                if int(tests) != actual:
                    raise ValueError(f'suite reports tests={tests} but contains {actual} testcase records')
    cases = summarize(directory)
    matches = []
    for method in REQUIRED_METHODS:
        found = [case for case in cases if case['class'] == CLASS and case['name'] == method]
        if len(found) != 1 or found[0]['state'] != 'passed':
            raise ValueError(f'expected exactly one passed {CLASS}.{method}; found {found!r}')
        matches.append(found[0])
    if any(case['state'] != 'passed' for case in cases):
        raise ValueError('instrumentation results contain a failed, errored, or skipped test')
    return matches



def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('directory', type=Path)
    args = parser.parse_args()
    try:
        verify(args.directory)
    except ValueError as exc:
        print(f'::error::Native E2E result verification failed: {exc}', file=sys.stderr)
        return 1
    print(f'Confirmed successful instrumentation results: {CLASS}.' + ', '.join(REQUIRED_METHODS))
    return 0


if __name__ == '__main__':
    sys.exit(main())
