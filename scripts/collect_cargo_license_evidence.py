#!/usr/bin/env python3
"""Collect bounded Cargo source license-file evidence; never approves distribution."""
import argparse
import hashlib
import json
import os
import re
import sys
from pathlib import Path

from check_cargo_licenses import audit, owned_package

MAX_FILE = 2_000_000
MAX_TOTAL = 32_000_000
MAX_CANDIDATES = 100
NAME = re.compile(r'^(?:licen[cs]e|copying|notice|authors)(?:$|[._-])', re.IGNORECASE)


def inside(path, root):
    return path == root or root in path.parents


def collect(metadata, output, cargo_home):
    if audit(metadata):
        raise ValueError('Cargo license policy has findings; refusing evidence collection')
    workspace = Path(metadata['workspace_root']).resolve()
    cargo_home = Path(cargo_home).resolve()
    members = set(metadata['workspace_members'])
    components = []
    blobs = {}
    for package in metadata['packages']:
        if owned_package(package, workspace, members):
            continue
        identity = package['id']
        if not isinstance(identity, str) or not identity:
            raise ValueError('missing Cargo package id')
        root = Path(package['manifest_path']).resolve().parent
        entry = {'id': identity, 'name': package['name'], 'version': package['version'],
                 'declared_license': package.get('license'), 'files': [], 'warnings': []}
        # Cargo metadata can be supplied by a checked-out project; never read
        # arbitrary filesystem paths outside the workspace or Cargo cache.
        if not any(inside(root, allowed) for allowed in (workspace, cargo_home)):
            entry['warnings'].append('package root outside approved workspace/Cargo home')
            components.append(entry)
            continue
        candidates = []
        if root.is_dir():
            candidates.extend(path for path in root.iterdir() if NAME.match(path.name))
        declared = package.get('license_file')
        if declared:
            if not isinstance(declared, str):
                raise ValueError('invalid Cargo license_file')
            candidates.append(root / declared)
        if len(candidates) > MAX_CANDIDATES:
            raise ValueError(f'too many license candidates for {identity}')
        seen = set()
        for path in sorted(candidates, key=lambda p: str(p)):
            resolved = path.resolve()
            if not inside(resolved, root):
                entry['warnings'].append('license candidate escapes package root')
                continue
            if resolved in seen or not resolved.is_file():
                continue
            seen.add(resolved)
            if resolved.stat().st_size > MAX_FILE:
                entry['warnings'].append('license candidate exceeds size limit')
                continue
            data = resolved.read_bytes()
            if not data or len(data) > MAX_FILE:
                entry['warnings'].append('empty or oversized license candidate')
                continue
            digest = hashlib.sha256(data).hexdigest()
            blobs[digest] = data
            if sum(len(blob) for blob in blobs.values()) > MAX_TOTAL:
                raise ValueError('license evidence exceeds total size limit')
            original_name = path.name.casefold()
            kind = 'notice' if original_name.startswith('notice') else ('authors' if original_name.startswith('authors') else 'license-candidate')
            entry['files'].append({'source_path': resolved.relative_to(root).as_posix(), 'kind': kind,
                                   'sha256': digest, 'size': len(data), 'evidence_file': f'files/{digest}.txt'})
        if not any(item['kind'] == 'license-candidate' for item in entry['files']):
            entry['warnings'].append('no license-like file collected; notice/authors alone require review')
        components.append(entry)
    if not components:
        raise ValueError('no external Cargo packages in metadata')
    components.sort(key=lambda item: (item['name'], item['version'], item['id']))
    report = {'schema': 'statforge.cargo-license-source-evidence.v1',
              'scope': 'Cargo metadata source files, including host/dev dependencies; not a packaged-dependency or legal audit',
              'complete_distribution_audit': False,
              'components_with_no_files': sum(not item['files'] for item in components),
              'components_with_warnings': sum(bool(item['warnings']) for item in components),
              'components': components}
    output = Path(output)
    output.mkdir(parents=True, exist_ok=False)
    (output / 'files').mkdir()
    for digest, data in sorted(blobs.items()):
        (output / 'files' / f'{digest}.txt').write_bytes(data)
    (output / 'CARGO_LICENSE_SOURCE_EVIDENCE.json').write_text(json.dumps(report, indent=2, ensure_ascii=True) + '\n', encoding='utf-8')
    return report


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('metadata', type=Path)
    parser.add_argument('output', type=Path, help='new directory, must not already exist')
    parser.add_argument('--cargo-home', type=Path, default=Path(os.environ.get('CARGO_HOME', str(Path.home() / '.cargo'))))
    args = parser.parse_args()
    try:
        report = collect(json.loads(args.metadata.read_text(encoding='utf-8')), args.output, args.cargo_home)
    except (OSError, ValueError, KeyError, TypeError) as exc:
        print(f'Cargo license evidence failed: {exc}', file=sys.stderr)
        return 1
    print(f"::notice::Collected source evidence for {len(report['components'])} Cargo components; "
          f"{report['components_with_no_files']} have no collected files and "
          f"{report['components_with_warnings']} have warnings. NOT a distribution audit.")
    for item in [component for component in report['components'] if component['warnings']][:30]:
        detail = json.dumps({'name': item['name'], 'version': item['version'], 'warnings': item['warnings']}, ensure_ascii=True)
        detail = detail.replace('%', '%25').replace('\r', '%0D').replace('\n', '%0A')
        print('::notice title=Unresolved Cargo license source::' + detail)
    return 0


if __name__ == '__main__':
    sys.exit(main())
