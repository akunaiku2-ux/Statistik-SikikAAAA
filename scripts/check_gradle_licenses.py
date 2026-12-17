#!/usr/bin/env python3
"""Fail-closed preliminary audit of resolved Gradle runtime Maven POM licenses.

POM declarations are not proof of packaged contents or a complete license-text audit.
"""
import argparse
import json
import re
import sys
import xml.etree.ElementTree as ET
from pathlib import Path

# Exact, curated license names, not substring matches. Multiple declarations are
# all required to be allowed because Maven does not encode AND/OR unambiguously,
# except for the separately verified exact JNA dual-license choice below.
NAMES = {
    'apache license, version 2.0': 'Apache-2.0',
    'the apache license, version 2.0': 'Apache-2.0',
    'the apache software license, version 2.0': 'Apache-2.0',
    'apache license 2.0': 'Apache-2.0',
    'apache-2.0': 'Apache-2.0',
    'mit license': 'MIT', 'the mit license': 'MIT', 'mit': 'MIT',
    'bsd 2-clause license': 'BSD-2-Clause', 'bsd 3-clause license': 'BSD-3-Clause',
    'bsd-2-clause': 'BSD-2-Clause', 'bsd-3-clause': 'BSD-3-Clause',
    'mozilla public license 2.0': 'MPL-2.0', 'mpl-2.0': 'MPL-2.0',
    'boost software license, version 1.0': 'BSL-1.0', 'bsl-1.0': 'BSL-1.0',
    'zlib': 'Zlib', 'zlib license': 'Zlib', 'isc': 'ISC', 'isc license': 'ISC',
    'unicode-3.0': 'Unicode-3.0',
}
COORD = re.compile(r'^[A-Za-z0-9_.+\-]+$')
MAX_POM = 2_000_000


# POM itself does not encode OR. The project's immutable 5.18.1 source license
# explicitly offers Apache-2.0 OR LGPL-2.1-or-later, at the recipient's option.
# See docs/licenses/README.md. No other coordinate/version gets this exception.
JNA_COORD = 'net.java.dev.jna:jna:5.18.1'
JNA_LGPL = 'lgpl-2.1-or-later'


def selected_license(coordinate, licenses, depth):
    if coordinate != JNA_COORD or depth != 0 or len(licenses) != 2:
        return None
    apache = [item for item in licenses if isinstance(item, dict) and item.get('spdx') == 'Apache-2.0'
              and NAMES.get(' '.join(str(item.get('name', '')).lower().split())) == 'Apache-2.0']
    lgpl = [item for item in licenses if isinstance(item, dict) and isinstance(item.get('name'), str)
            and item['name'].casefold().strip() == JNA_LGPL and item.get('spdx') is None]
    return 'Apache-2.0' if len(apache) == 1 and len(lgpl) == 1 else None


class MissingDirectLicenses(ValueError):
    pass


def parse_pom(pom):
    if not isinstance(pom, str) or not pom or len(pom.encode('utf-8')) > MAX_POM:
        raise ValueError('missing or oversized Maven POM')
    if re.search(r'<!\s*(DOCTYPE|ENTITY)', pom, flags=re.I):
        raise ValueError('DTD/entity declaration forbidden')
    try:
        root = ET.fromstring(pom)
    except ET.ParseError as exc:
        raise ValueError(f'invalid Maven POM: {exc}') from exc
    def local(tag):
        return tag.rsplit('}', 1)[-1]
    if local(root.tag) != 'project':
        raise ValueError('POM root is not project')
    return root


def local(tag):
    return tag.rsplit('}', 1)[-1]


def pom_licenses(pom):
    root = parse_pom(pom)
    containers = [node for node in root if local(node.tag) == 'licenses']
    if not containers:
        raise MissingDirectLicenses('POM has no direct licenses declaration')
    if len(containers) != 1:
        raise ValueError('POM has ambiguous direct licenses declarations')
    result = []
    for license_node in containers[0]:
        if local(license_node.tag) != 'license':
            continue
        names = [(node.text or '').strip() for node in license_node if local(node.tag) == 'name']
        urls = [(node.text or '').strip() for node in license_node if local(node.tag) == 'url']
        if len(names) != 1 or not names[0]:
            raise ValueError('license declaration requires exactly one name')
        normalized = ' '.join(names[0].lower().split())
        result.append({'name': names[0], 'url': urls[0] if len(urls) == 1 else '',
                       'spdx': NAMES.get(normalized)})
    if not result:
        raise ValueError('POM has no direct license entries')
    return result


def declared_parent(pom):
    root = parse_pom(pom)
    parents = [node for node in root if local(node.tag) == 'parent']
    if len(parents) != 1:
        raise ValueError('missing or ambiguous parent POM')
    values = []
    for tag in ('groupId', 'artifactId', 'version'):
        nodes = [node for node in parents[0] if local(node.tag) == tag]
        value = (nodes[0].text or '').strip() if len(nodes) == 1 else ''
        if not COORD.fullmatch(value):
            raise ValueError('parent coordinates missing, invalid or require interpolation')
        values.append(value)
    return tuple(values)


def effective_licenses(item):
    source = item.get('pom')
    parents = item.get('parents', [])
    if not isinstance(parents, list) or len(parents) > 8:
        raise ValueError('invalid parent metadata chain')
    visited = set()
    for depth in range(9):
        try:
            return pom_licenses(source), depth
        except MissingDirectLicenses:
            expected = declared_parent(source)
            if expected in visited:
                raise ValueError('parent POM cycle')
            visited.add(expected)
            if depth >= len(parents):
                raise ValueError('parent POM license metadata unavailable')
            parent = parents[depth]
            if not isinstance(parent, dict) or tuple(parent.get(k) for k in ('group', 'name', 'version')) != expected:
                raise ValueError('parent metadata does not match declared coordinates')
            source = parent.get('pom')
    raise ValueError('parent POM chain exceeds limit')


def audit(data):
    if not isinstance(data, dict) or data.get('configuration') != 'releaseRuntimeClasspath':
        raise ValueError('expected releaseRuntimeClasspath metadata')
    components = data.get('components')
    if not isinstance(components, list) or not components:
        raise ValueError('empty or missing runtime component list')
    findings, report, seen = [], [], set()
    for item in components:
        if not isinstance(item, dict) or not all(isinstance(item.get(k), str) and COORD.fullmatch(item[k]) for k in ('group', 'name', 'version')):
            raise ValueError('invalid component coordinates')
        coordinate = ':'.join(item[k] for k in ('group', 'name', 'version'))
        if coordinate in seen:
            raise ValueError(f'duplicate coordinate: {coordinate}')
        seen.add(coordinate)
        try:
            licenses, depth = effective_licenses(item)
            selected = selected_license(coordinate, licenses, depth)
            unknown = [entry['name'] for entry in licenses if entry['spdx'] is None]
            if unknown and selected is None:
                findings.append({'component': coordinate, 'reason': 'unapproved or unknown license declaration', 'licenses': unknown})
        except ValueError as exc:
            licenses, depth, selected = [], None, None
            findings.append({'component': coordinate, 'reason': str(exc)})
        item_report = {'component': coordinate, 'licenses': licenses, 'parent_depth': depth}
        if selected is not None:
            item_report['selected_license'] = selected
        report.append(item_report)
    return report, findings


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('metadata', type=Path)
    parser.add_argument('--report', type=Path, required=True)
    args = parser.parse_args()
    try:
        metadata = json.loads(args.metadata.read_text(encoding='utf-8'))
        report, findings = audit(metadata)
        result = {'scope': 'Resolved Gradle releaseRuntimeClasspath; POM declarations only',
                  'complete_distribution_audit': False, 'components': report, 'findings': findings}
        args.report.write_text(json.dumps(result, indent=2, ensure_ascii=False) + '\n', encoding='utf-8')
        if findings:
            for issue in findings[:20]:
                # Do not allow untrusted POM names to inject Actions commands.
                message = f"{issue['component']}: {issue['reason']} {issue.get('licenses', '')}"
                message = message[:1000].replace('%', '%25').replace('\r', '%0D').replace('\n', '%0A')
                print(f"::error::{message}")
            if len(findings) > 20:
                print(f'::error::{len(findings) - 20} additional findings; see report')
            return 1
        print(f'POM declarations passed for {len(report)} components; this is not a complete distribution audit.')
        return 0
    except (OSError, ValueError, TypeError) as exc:
        print(f'License audit error: {exc}', file=sys.stderr)
        return 1


if __name__ == '__main__':
    sys.exit(main())
