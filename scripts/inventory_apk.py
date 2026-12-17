#!/usr/bin/env python3
"""Inventory the exact bytes packaged in an APK; this is not a license audit."""
import argparse
import hashlib
import json
import sys
import zipfile
from pathlib import Path


def digest(stream):
    value = hashlib.sha256()
    while block := stream.read(1024 * 1024):
        value.update(block)
    return value.hexdigest()


def inventory(path):
    path = Path(path)
    with path.open('rb') as source:
        apk_hash = digest(source)
    entries = []
    with zipfile.ZipFile(path) as archive:
        seen = set()
        for info in archive.infolist():
            name = info.filename
            components = name.split('/')
            if not name or name.startswith('/') or '\\' in name or any(p in ('.', '..') for p in components):
                raise ValueError(f'unsafe APK entry path: {name!r}')
            if name in seen:
                raise ValueError(f'duplicate APK entry: {name!r}')
            seen.add(name)
            if info.is_dir():
                continue
            with archive.open(info) as source:
                content_hash = digest(source)
            entries.append({'path': name, 'size': info.file_size, 'sha256': content_hash,
                            'kind': 'native-library' if name.startswith('lib/') and name.endswith('.so') else 'other'})
    if not entries:
        raise ValueError('APK contains no file entries')
    return {'schema': 'statforge.apk-inventory.v1', 'apk_sha256': apk_hash,
            'scope': 'APK entries only; not dependency attribution, license texts, or distribution approval',
            'entries': sorted(entries, key=lambda entry: entry['path'])}


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('apk', type=Path)
    parser.add_argument('output', type=Path)
    args = parser.parse_args()
    try:
        report = inventory(args.apk)
        args.output.write_text(json.dumps(report, indent=2, ensure_ascii=True) + '\n', encoding='utf-8')
        print(f"Inventoried {len(report['entries'])} APK files; SHA-256 {report['apk_sha256']}. Not a license audit.")
        return 0
    except (OSError, ValueError, zipfile.BadZipFile, RuntimeError) as exc:
        print(f'APK inventory failed: {exc}', file=sys.stderr)
        return 1


if __name__ == '__main__':
    sys.exit(main())
