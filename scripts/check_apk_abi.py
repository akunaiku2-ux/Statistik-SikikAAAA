#!/usr/bin/env python3
"""Require arm64 native libraries, optionally the engine, and reject canonical R runtime."""
import argparse
import sys
import zipfile


def check(path, require_engine=False):
    with zipfile.ZipFile(path) as apk:
        abis = set()
        names = []
        for item in apk.infolist():
            name = item.filename
            if not name.startswith('lib/') or not name.endswith('.so') or item.is_dir():
                continue
            parts = name.split('/')
            if len(parts) != 3 or any(part in ('', '.', '..') for part in parts) or '\\' in name:
                raise ValueError(f'malformed native library path: {name!r}')
            # A narrow known-runtime gate, not a proof that renamed or statically linked R is absent.
            if parts[2] == 'libR.so':
                raise ValueError(f'forbidden canonical R runtime in APK: {name!r}')
            if name in names:
                raise ValueError(f'duplicate native library: {name!r}')
            if item.file_size <= 0:
                raise ValueError(f'empty native library: {name!r}')
            abis.add(parts[1])
            names.append(name)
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
