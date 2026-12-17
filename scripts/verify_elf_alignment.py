#!/usr/bin/env python3
"""Check ELF LOAD segment alignment in a shared object or every .so in an APK."""
import re
import subprocess
import sys
import tempfile
import zipfile
from pathlib import Path


def check(path, label):
    output = subprocess.run(['readelf', '-lW', str(path)], check=True, text=True, capture_output=True).stdout
    loads = [line.split() for line in output.splitlines() if re.match(r'^\s*LOAD\s', line)]
    if not loads:
        raise ValueError(f'{label}: tidak ada segmen LOAD')
    for fields in loads:
        alignment = int(fields[-1], 0)
        if alignment < 0x4000 or alignment & (alignment - 1):
            raise ValueError(f'{label}: alignment LOAD {alignment:#x} kurang dari 0x4000 atau bukan pangkat dua')
        offset, address = int(fields[1], 0), int(fields[2], 0)
        if offset % 0x4000 != address % 0x4000:
            raise ValueError(f'{label}: offset {offset:#x} dan virtual address {address:#x} tidak kongruen modulo 0x4000')
    print(f'{label}: {len(loads)} segmen LOAD memenuhi alignment 16 KB')


def main():
    target = Path(sys.argv[1])
    if zipfile.is_zipfile(target):
        with zipfile.ZipFile(target) as archive, tempfile.TemporaryDirectory() as directory:
            libs = [i for i in archive.infolist() if i.filename.startswith('lib/') and i.filename.endswith('.so') and not i.is_dir()]
            if not libs:
                raise ValueError('APK tidak mengandung library .so')
            for info in libs:
                path = Path(directory) / 'library.so'
                path.write_bytes(archive.read(info))
                check(path, info.filename)
    else:
        check(target, str(target))


if __name__ == '__main__':
    try:
        main()
    except (ValueError, OSError, zipfile.BadZipFile, subprocess.CalledProcessError) as exc:
        print(f'GAGAL: {exc}', file=sys.stderr)
        sys.exit(1)
