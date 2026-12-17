#!/usr/bin/env python3
"""Render a clearly incomplete runtime POM license inventory, not license texts."""
import argparse
import json
import sys
from pathlib import Path

from check_gradle_licenses import COORD, NAMES, selected_license


def render(report):
    if not isinstance(report, dict) or report.get('scope') != 'Resolved Gradle releaseRuntimeClasspath; POM declarations only':
        raise ValueError('unexpected audit scope')
    if report.get('complete_distribution_audit') is not False or report.get('findings') != []:
        raise ValueError('audit incomplete, malformed or has findings')
    components = report.get('components')
    if not isinstance(components, list) or not components:
        raise ValueError('no components in audit')
    rows, seen = [], set()
    for entry in components:
        if not isinstance(entry, dict):
            raise ValueError('invalid component')
        coordinate = entry.get('component')
        if not isinstance(coordinate, str) or len(coordinate.split(':')) != 3 or not all(COORD.fullmatch(part) for part in coordinate.split(':')) or coordinate in seen:
            raise ValueError('invalid or duplicate coordinates')
        seen.add(coordinate)
        depth, licenses = entry.get('parent_depth'), entry.get('licenses')
        if type(depth) is not int or not 0 <= depth <= 8 or not isinstance(licenses, list) or not licenses:
            raise ValueError('invalid component license source')
        identifiers = []
        for license in licenses:
            if not isinstance(license, dict):
                raise ValueError('invalid license')
            identifiers.append(license.get('spdx'))
        selected = entry.get('selected_license')
        if selected is not None:
            if selected_license(coordinate, licenses, depth) != selected:
                raise ValueError('invalid license selection')
            description = 'Apache-2.0 selected (upstream offers Apache-2.0 OR LGPL-2.1-or-later)'
        else:
            if any(identifier not in NAMES.values() for identifier in identifiers):
                raise ValueError('missing or unapproved license')
            description = ', '.join(sorted(set(identifiers)))
        rows.append((coordinate, description, depth))
    lines = ['# Gradle runtime license inventory (preliminary)', '',
             '**Not a complete distribution audit or license-text bundle.**', '',
             'Source: resolved releaseRuntimeClasspath Maven POM declarations, including explicit parent inheritance.',
             'This list does not establish actual APK contents, native dependencies, license texts, notices, or GPL obligations.',
             'Do not treat this inventory as approval for distribution.', '',
             '| Component | Declared license identifiers | Parent POM levels |',
             '|---|---|---:|']
    for coordinate, identifiers, depth in sorted(rows):
        lines.append(f'| `{coordinate}` | {identifiers} | {depth} |')
    return '\n'.join(lines) + '\n'


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('report', type=Path)
    parser.add_argument('output', type=Path)
    args = parser.parse_args()
    try:
        report = json.loads(args.report.read_text(encoding='utf-8'))
        result = render(report)
        args.output.write_text(result, encoding='utf-8')
    except (OSError, ValueError, TypeError) as exc:
        print(f'Inventory error: {exc}', file=sys.stderr)
        return 1
    print(f'Preliminary POM inventory written to {args.output}; not license texts or distribution approval.')
    return 0


if __name__ == '__main__':
    sys.exit(main())
