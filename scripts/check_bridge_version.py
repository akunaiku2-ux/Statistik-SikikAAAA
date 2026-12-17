#!/usr/bin/env python3
"""Fail closed unless the generator pin matches the CORE lock resolution."""
import sys
import tomllib
from pathlib import Path


def verify(lock, generator):
    packages = tomllib.loads(Path(lock).read_text(encoding='utf-8')).get('package', [])
    versions = {p['version'] for p in packages if p.get('name') == 'uniffi'}
    dependencies = tomllib.loads(Path(generator).read_text(encoding='utf-8'))['dependencies']
    pin = dependencies['uniffi']['version']
    if not pin.startswith('=') or versions != {pin[1:]}:
        raise ValueError(f'UniFFI mismatch: lockfile={sorted(versions)}, generator={pin}')
    return pin[1:]


if __name__ == '__main__':
    try:
        print('UniFFI lockfile and generator:', verify(*sys.argv[1:]))
    except (OSError, ValueError, KeyError, TypeError) as error:
        print(f'Bridge version check failed: {error}', file=sys.stderr)
        sys.exit(1)
