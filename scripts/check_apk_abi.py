#!/usr/bin/env python3
"""Require at least one native library and exactly the arm64-v8a ABI."""
import sys
import zipfile
from pathlib import PurePosixPath


def check(path):
    with zipfile.ZipFile(path) as apk:
        abis = set()
        for item in apk.infolist():
            parts = PurePosixPath(item.filename).parts
            if len(parts) >= 3 and parts[0] == 'lib' and item.filename.endswith('.so') and not item.is_dir():
                abis.add(parts[1])
    if abis != {'arm64-v8a'}:
        raise ValueError(f'expected only arm64-v8a native libraries, found {sorted(abis)}')
    return abis


if __name__ == '__main__':
    try:
        check(sys.argv[1])
        print('APK ABI: arm64-v8a only')
    except (OSError, ValueError, zipfile.BadZipFile, IndexError) as exc:
        print(f'APK ABI check failed: {exc}', file=sys.stderr)
        sys.exit(1)
