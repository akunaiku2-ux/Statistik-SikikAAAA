#!/usr/bin/env python3
"""Compare collected Cargo source evidence with lockfile-checksummed registry archives.

Missing archives remain unverified, not a pass or a distribution approval. The
lockfile checksum gives consistency with that lockfile, not authenticated origin.
"""
import argparse
import hashlib
import json
import os
import re
import sys
import tarfile
import tomllib
from pathlib import Path

from check_cargo_licenses import owned_package

SOURCE = 'registry+https://github.com/rust-lang/crates.io-index'
NAME = re.compile(r'^[A-Za-z0-9_-]+$')
VERSION = re.compile(r'^[A-Za-z0-9.+_-]+$')
SHA = re.compile(r'^[0-9a-f]{64}$')
MAX_ARCHIVE = 64_000_000
MAX_FILE = 2_000_000
MAX_MEMBERS = 100_000


def digest(data):
    return hashlib.sha256(data).hexdigest()


def reconcile(metadata, lock, evidence, cargo_home):
    if evidence.get('schema') != 'statforge.cargo-license-source-evidence.v1' or evidence.get('complete_distribution_audit') is not False:
        raise ValueError('invalid source evidence report')
    packages = metadata['packages']
    components = evidence['components']
    if not isinstance(packages, list) or not isinstance(components, list) or not components:
        raise ValueError('missing packages or components')
    by_id = {}
    for package in packages:
        if package['id'] in by_id:
            raise ValueError('duplicate metadata package id')
        by_id[package['id']] = package
    locked = {}
    for package in lock['package']:
        if package.get('source') == SOURCE:
            key = (package['name'], package['version'])
            if key in locked or not SHA.fullmatch(package.get('checksum', '')):
                raise ValueError('duplicate lock entry or invalid checksum')
            locked[key] = package['checksum']
    cache = (Path(cargo_home) / 'registry' / 'cache').resolve()
    rows, seen = [], set()
    for component in components:
        identity = component['id']
        if identity in seen or identity not in by_id:
            raise ValueError('duplicate or unknown evidence component')
        seen.add(identity)
        package = by_id[identity]
        name, version = package['name'], package['version']
        if (component['name'], component['version']) != (name, version) or component.get('declared_license') != package.get('license'):
            raise ValueError('evidence and metadata package differ')
        if not NAME.fullmatch(name) or not VERSION.fullmatch(version):
            raise ValueError('invalid package name/version')
        row = {'id': identity, 'name': name, 'version': version, 'status': 'unverified', 'files': []}
        rows.append(row)
        if package.get('source') != SOURCE:
            row['reason'] = 'not a crates.io registry package'
            continue
        checksum = locked.get((name, version))
        if not checksum:
            raise ValueError(f'{name} {version}: missing lockfile checksum')
        row['lock_checksum'] = checksum
        matches = []
        if cache.is_dir():
            for path in sorted(cache.glob(f'*/{name}-{version}.crate')):
                resolved = path.resolve()
                if cache not in resolved.parents or not resolved.is_file():
                    raise ValueError('archive path escapes cache or is not a file')
                if resolved.stat().st_size > MAX_ARCHIVE:
                    raise ValueError('archive exceeds size limit')
                data = resolved.read_bytes()
                if len(data) > MAX_ARCHIVE or digest(data) != checksum:
                    raise ValueError(f'{name} {version}: cached archive differs from lockfile')
                matches.append(resolved)
        if not matches:
            row['reason'] = 'archive absent from Cargo cache'
            continue
        wanted = {'Cargo.toml': None}
        for entry in component['files']:
            path, sha, size = entry['source_path'], entry['sha256'], entry['size']
            parts = path.split('/') if isinstance(path, str) else []
            if not parts or any(p in ('', '.', '..') for p in parts) or '\\' in path or not SHA.fullmatch(sha) or type(size) is not int or not 0 < size <= MAX_FILE or path in wanted:
                raise ValueError(f'{name} {version}: invalid evidence path/hash/size')
            wanted[path] = (sha, size)
        prefix = f'{name}-{version}/'
        found = {}
        with tarfile.open(matches[0], 'r:gz') as archive:
            for count, member in enumerate(archive, 1):
                if count > MAX_MEMBERS:
                    raise ValueError('archive member count exceeds limit')
                if not member.name.startswith(prefix):
                    continue
                relative = member.name[len(prefix):]
                if relative not in wanted:
                    continue
                if relative in found or not member.isfile() or member.size < 0 or member.size > MAX_FILE:
                    raise ValueError(f'{name} {version}: duplicate, unsafe or oversized requested archive entry')
                stream = archive.extractfile(member)
                if stream is None:
                    raise ValueError('cannot read archive entry')
                data = stream.read(MAX_FILE + 1)
                if len(data) != member.size:
                    raise ValueError('archive entry size mismatch')
                found[relative] = data
        if set(found) != set(wanted):
            raise ValueError(f'{name} {version}: collected source missing from verified archive')
        manifest = tomllib.loads(found['Cargo.toml'].decode('utf-8'))
        actual = manifest['package']
        if (actual['name'], actual['version'], actual.get('license')) != (name, version, package.get('license')):
            raise ValueError(f'{name} {version}: archive manifest differs from metadata')
        for path, expected in wanted.items():
            if expected is None:
                continue
            data = found[path]
            if (digest(data), len(data)) != expected:
                raise ValueError(f'{name} {version}: collected source differs from verified archive')
            row['files'].append({'source_path': path, 'sha256': expected[0], 'size': expected[1]})
        row['status'] = 'archive-matched'
        row['manifest_sha256'] = digest(found['Cargo.toml'])
    workspace = Path(metadata['workspace_root']).resolve()
    members = set(metadata['workspace_members'])
    expected = {p['id'] for p in packages if not owned_package(p, workspace, members)}
    if seen != expected:
        raise ValueError('source evidence does not cover all external metadata packages')
    rows.sort(key=lambda item: (item['name'], item['version'], item['id']))
    return {'schema': 'statforge.cargo-archive-evidence.v1',
            'scope': 'Cargo metadata manifests and collected source bytes compared with cached archives and Cargo.lock; not origin authentication, APK attribution, license sufficiency or distribution approval',
            'complete_distribution_audit': False, 'components': rows,
            'archive_matched': sum(r['status'] == 'archive-matched' for r in rows),
            'unverified': sum(r['status'] == 'unverified' for r in rows)}


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('--metadata', type=Path, required=True)
    parser.add_argument('--lock', type=Path, required=True)
    parser.add_argument('--evidence', type=Path, required=True)
    parser.add_argument('--output', type=Path, required=True)
    parser.add_argument('--cargo-home', type=Path, default=Path(os.environ.get('CARGO_HOME', str(Path.home() / '.cargo'))))
    args = parser.parse_args()
    try:
        # Never leave a previous report looking like the result of a failed run.
        if args.output.is_symlink() or args.output.resolve() in {path.resolve() for path in (args.metadata, args.lock, args.evidence)}:
            raise ValueError('output must not be a symlink or input file')
        args.output.unlink(missing_ok=True)
        metadata_bytes, lock_bytes, evidence_bytes = (path.read_bytes() for path in (args.metadata, args.lock, args.evidence))
        if any(len(data) > 64_000_000 for data in (metadata_bytes, lock_bytes, evidence_bytes)):
            raise ValueError('input exceeds size limit')
        result = reconcile(json.loads(metadata_bytes), tomllib.loads(lock_bytes.decode('utf-8')),
                           json.loads(evidence_bytes), args.cargo_home)
        result['inputs_sha256'] = {'metadata': digest(metadata_bytes), 'lock': digest(lock_bytes), 'source_evidence': digest(evidence_bytes)}
        args.output.parent.mkdir(parents=True, exist_ok=True)
        args.output.write_text(json.dumps(result, indent=2, ensure_ascii=True) + '\n', encoding='utf-8')
    except (OSError, ValueError, KeyError, TypeError, UnicodeError, tarfile.TarError) as exc:
        print(f'Cargo archive reconciliation failed: {exc}', file=sys.stderr)
        return 1
    print(f"::notice::Cargo archive evidence: {result['archive_matched']} matched, {result['unverified']} unverified; not a distribution audit.")
    return 0


if __name__ == '__main__':
    sys.exit(main())
