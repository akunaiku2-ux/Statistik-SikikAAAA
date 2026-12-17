#!/usr/bin/env python3
"""Conservative Cargo metadata SPDX check. Not a license-text audit."""
import argparse
import json
import sys
from pathlib import Path

from license_expression import AND, OR, ExpressionError, LicenseSymbol, get_spdx_licensing

ALLOWED = {'MIT', 'Apache-2.0', 'BSD-2-Clause', 'BSD-3-Clause', 'MPL-2.0',
           'BSL-1.0', 'Zlib', 'ISC', 'Unicode-3.0'}
OWN_NAMES = {'stat-linalg', 'stat-data', 'stat-engine', 'stat-lang', 'stat-ffi'}
LICENSING = get_spdx_licensing()


def allowed_expression(expression):
    if not isinstance(expression, str) or not expression.strip():
        return False
    # Cargo historically allowed slash-separated license names. Accept this
    # legacy form only when every complete component is itself allowlisted;
    # do not parse mixed expressions or infer permission from one side.
    if '/' in expression:
        components = [part.strip() for part in expression.split('/')]
        return len(components) >= 2 and all(part in ALLOWED for part in components)
    try:
        parsed = LICENSING.parse(expression, validate=True, strict=True)
    except ExpressionError:
        return False

    def allowed(node):
        if isinstance(node, LicenseSymbol):
            return node.key in ALLOWED
        if isinstance(node, AND):
            return all(allowed(child) for child in node.args)
        if isinstance(node, OR):
            return any(allowed(child) for child in node.args)
        # Exceptions, unknown operators, and non-SPDX license refs are denied.
        return False
    return allowed(parsed)


def owned_package(package, workspace, members):
    name = package['name']
    expected_manifest = (workspace / name / 'Cargo.toml').resolve()
    manifest = Path(package['manifest_path']).resolve()
    return package['id'] in members and name in OWN_NAMES and manifest == expected_manifest


def audit(metadata):
    workspace = Path(metadata['workspace_root']).resolve()
    members = set(metadata['workspace_members'])
    packages = metadata['packages']
    if not members or not packages or not members.issubset({p['id'] for p in packages}):
        raise ValueError('Cargo metadata has no complete workspace')
    findings = []
    for package in packages:
        if owned_package(package, workspace, members):
            continue
        if not allowed_expression(package.get('license')):
            findings.append({'name': package['name'], 'version': package['version'], 'id': package['id'],
                             'license': package.get('license'), 'reason': 'missing, invalid or not on permissive allowlist'})
    return findings


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('metadata', type=Path, help='output of cargo metadata --format-version=1')
    args = parser.parse_args()
    try:
        metadata = json.loads(args.metadata.read_text(encoding='utf-8'))
        findings = audit(metadata)
    except (OSError, ValueError, TypeError, KeyError) as exc:
        print(f'License audit error: {exc}', file=sys.stderr)
        return 1
    if findings:
        print(json.dumps(findings, indent=2, ensure_ascii=False), file=sys.stderr)
        return 1
    print(f'Cargo metadata license check passed: {len(metadata["packages"])} packages examined; project crate exceptions are path-scoped.')
    return 0


if __name__ == '__main__':
    sys.exit(main())
