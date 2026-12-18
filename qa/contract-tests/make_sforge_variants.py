#!/usr/bin/env python3
"""Generate narrow ZIP32 test variants from a real engine's project manifest.

These files are test inputs, not a general-purpose archive converter. Never
extract archive members. The caller supplies a private temporary directory.
"""
import sys
import zipfile
from pathlib import Path


def create_variants(directory):
    root = Path(directory)
    with zipfile.ZipFile(root / 'original.sforge') as source:
        if source.namelist() != ['project.json']:
            raise ValueError('engine archive is not the expected one-entry profile')
        payload = source.read('project.json')
    for filename, member, mode in (
        ('regular.sforge', 'project.json', 0o100644),
        ('symlink.sforge', 'project.json', 0o120777),
        ('traversal.sforge', '../project.json', 0o100644),
    ):
        info = zipfile.ZipInfo(member, (2024, 1, 2, 3, 4, 6))
        info.create_system = 3  # Unix: upper external-attribute bits are file mode.
        info.external_attr = mode << 16
        info.compress_type = zipfile.ZIP_STORED
        with zipfile.ZipFile(root / filename, 'x') as archive:
            archive.writestr(info, payload)


if __name__ == '__main__':
    if len(sys.argv) != 2:
        raise SystemExit('usage: make_sforge_variants.py PRIVATE_DIRECTORY')
    create_variants(sys.argv[1])
