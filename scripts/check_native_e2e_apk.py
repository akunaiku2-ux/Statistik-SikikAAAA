#!/usr/bin/env python3
"""Check that an emulator-target APK contains one x86_64 native engine."""
import argparse
import sys
import zipfile
from pathlib import Path

ENGINE = 'lib/x86_64/libstatforge.so'


def check(path):
    with zipfile.ZipFile(path) as archive:
        entries = [info for info in archive.infolist() if info.filename == ENGINE and not info.is_dir()]
        if len(entries) != 1 or entries[0].file_size == 0:
            raise ValueError(f'expected exactly one nonempty {ENGINE}')


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('apk', type=Path)
    args = parser.parse_args()
    try:
        check(args.apk)
    except (OSError, ValueError, zipfile.BadZipFile) as exc:
        print(f'::error::Native E2E APK check failed: {exc}', file=sys.stderr)
        return 1
    print(f'Found nonempty {ENGINE}; presence alone does not prove JNI or execution.')
    return 0


if __name__ == '__main__':
    sys.exit(main())
