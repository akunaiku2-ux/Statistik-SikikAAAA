#!/usr/bin/env python3
"""Require arm64-only native libraries and optionally the StatForge engine."""
import argparse
import sys
import zipfile
from pathlib import PurePosixPath


def check(path, require_engine=False):
    with zipfile.ZipFile(path) as apk:
        abis = set()
        names = []
        for item in apk.infolist():
            parts = PurePosixPath(item.filename).parts
            if len(parts) >= 3 and parts[0] == 'lib' and item.filename.endswith('.so') and not item.is_dir():
                abis.add(parts[1])
                names.append(item.filename)
    if abis != {'arm64-v8a'}:
        raise ValueError(f'expected only arm64-v8a native libraries, found {sorted(abis)}')
    if require_engine and names.count('lib/arm64-v8a/libstatforge.so') != 1:
        raise ValueError('expected exactly one arm64 libstatforge.so in native-enabled APK')
    return abis


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('apk')
    parser.add_argument('--require-engine', action='store_true')
    args = parser.parse_args()
    try:
        check(args.apk, args.require_engine)
        print('APK ABI: arm64-v8a only' + ('; StatForge engine present' if args.require_engine else ''))
    except (OSError, ValueError, zipfile.BadZipFile) as exc:
        print(f'APK ABI check failed: {exc}', file=sys.stderr)
        return 1
    return 0


if __name__ == '__main__':
    sys.exit(main())
