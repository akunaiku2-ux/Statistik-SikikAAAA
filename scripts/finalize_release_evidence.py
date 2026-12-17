#!/usr/bin/env python3
"""Bind candidate evidence files to the APK inventory with checksums, not legal approval."""
import argparse
import hashlib
import json
import os
import re
import sys
from pathlib import Path

MAX_APK = 1_000_000_000
MAX_METADATA = 64_000_000


def sha256(path, maximum):
    if path.is_symlink() or not path.is_file() or not 0 < path.stat().st_size <= maximum:
        raise ValueError(f'missing, unsafe or oversized evidence file: {path.name}')
    h = hashlib.sha256()
    size = 0
    with path.open('rb') as stream:
        while block := stream.read(1024 * 1024):
            size += len(block)
            if size > maximum:
                raise ValueError(f'evidence exceeds size limit: {path.name}')
            h.update(block)
    return h.hexdigest()


def finalize(directory, require_draft=False, require_native_evidence=False, require_cargo_archive=False):
    root = Path(directory)
    if root.is_symlink() or not root.is_dir():
        raise ValueError('candidate directory missing or unsafe')
    apks = sorted(root.glob('*.apk'))
    if len(apks) != 1:
        raise ValueError('expected exactly one candidate APK')
    apk = apks[0]
    if apk.name not in {'statforge-arm64-debug-signed.apk', 'statforge-arm64-release-signed.apk'}:
        raise ValueError('unexpected candidate APK name')
    inventory = root / 'APK_CONTENT_INVENTORY.json'
    notes = root / 'RELEASE_NOTES.md'
    hashes = {apk.name: sha256(apk, MAX_APK), inventory.name: sha256(inventory, MAX_METADATA),
              notes.name: sha256(notes, MAX_METADATA)}
    data = json.loads(inventory.read_text(encoding='utf-8'))
    if not isinstance(data, dict) or data.get('schema') != 'statforge.apk-inventory.v1' or data.get('apk_sha256') != hashes[apk.name]:
        raise ValueError('APK inventory does not match candidate APK')
    draft = root / 'THIRD_PARTY_LICENSES.DRAFT.md'
    if draft.exists() or draft.is_symlink():
        hashes[draft.name] = sha256(draft, MAX_METADATA)
        if 'NOT APPROVED FOR DISTRIBUTION' not in draft.read_text(encoding='utf-8'):
            raise ValueError('license draft lacks incomplete-distribution warning')
    elif require_draft:
        raise ValueError('required incomplete license review draft missing')
    native = root / 'APK_NATIVE_EVIDENCE.json'
    if native.exists() or native.is_symlink():
        hashes[native.name] = sha256(native, MAX_METADATA)
        native_data = json.loads(native.read_text(encoding='utf-8'))
        if (not isinstance(native_data, dict) or
                native_data.get('schema') != 'statforge.apk-native-evidence.v1' or
                native_data.get('complete_distribution_audit') is not False or
                native_data.get('apk_sha256') != hashes[apk.name]):
            raise ValueError('native evidence does not match candidate APK or has invalid scope')
    elif require_native_evidence:
        raise ValueError('required native byte evidence missing')
    cargo = root / 'CARGO_ARCHIVE_EVIDENCE.json'
    if cargo.exists() or cargo.is_symlink():
        hashes[cargo.name] = sha256(cargo, MAX_METADATA)
        report = json.loads(cargo.read_text(encoding='utf-8'))
        inputs = report.get('inputs_sha256') if isinstance(report, dict) else None
        if (not isinstance(report, dict) or report.get('schema') != 'statforge.cargo-archive-evidence.v1'
                or report.get('complete_distribution_audit') is not False or not isinstance(inputs, dict)
                or any(not isinstance(inputs.get(key), str) or not re.fullmatch(r'[0-9a-f]{64}', inputs[key])
                       for key in ('lock', 'metadata', 'source_evidence'))):
            raise ValueError('invalid Cargo archive report scope or input hashes')
    elif require_cargo_archive:
        raise ValueError('required Cargo archive evidence missing')
    output = root / 'SHA256SUMS'
    if output.is_symlink():
        raise ValueError('checksum path must not be a symlink')
    temporary = root / 'SHA256SUMS.tmp'
    if temporary.exists() or temporary.is_symlink():
        raise ValueError('temporary checksum path already exists')
    try:
        with temporary.open('x', encoding='utf-8', newline='\n') as stream:
            for name, digest in sorted(hashes.items()):
                stream.write(f'{digest}  {name}\n')
        os.replace(temporary, output)
    finally:
        temporary.unlink(missing_ok=True)
    return hashes


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('directory', type=Path)
    parser.add_argument('--require-draft', action='store_true')
    parser.add_argument('--require-native-evidence', action='store_true')
    parser.add_argument('--require-cargo-archive', action='store_true')
    args = parser.parse_args()
    try:
        result = finalize(args.directory, args.require_draft, args.require_native_evidence, args.require_cargo_archive)
    except (OSError, ValueError, TypeError) as exc:
        print(f'Candidate evidence finalization failed: {exc}', file=sys.stderr)
        return 1
    print(f'Checksummed {len(result)} candidate files and matched inventory to APK; not distribution approval.')
    return 0


if __name__ == '__main__':
    sys.exit(main())
