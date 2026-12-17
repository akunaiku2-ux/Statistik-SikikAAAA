#!/usr/bin/env python3
"""Require harness registry dependencies to match the checked-in CORE workspace lock."""
import re
import sys
import tomllib
from pathlib import Path

SHA = re.compile(r'^[0-9a-f]{64}$')


def registry(lock):
    packages = lock.get('package')
    if not isinstance(packages, list) or not packages:
        raise ValueError('lockfile has no packages')
    result = {}
    for item in packages:
        if not isinstance(item, dict):
            raise ValueError('invalid lock entry')
        source = item.get('source')
        if source is None:
            continue
        if not isinstance(source, str) or not source.startswith('registry+'):
            raise ValueError('non-registry external dependency needs explicit review')
        name, version, checksum = item.get('name'), item.get('version'), item.get('checksum')
        if not isinstance(name, str) or not name or not isinstance(version, str) or not version or not isinstance(checksum, str) or not SHA.fullmatch(checksum):
            raise ValueError('invalid external package identity or checksum')
        key = (name, version, source)
        if key in result:
            raise ValueError('duplicate registry package')
        result[key] = checksum
    if not result:
        raise ValueError('no registry dependencies')
    return result


def validate(core, harness):
    baseline, tested = registry(core), registry(harness)
    missing = sorted(key for key in tested if key not in baseline)
    changed = sorted(key for key in tested if key in baseline and tested[key] != baseline[key])
    if missing or changed:
        raise ValueError(f'harness does not match CORE lock; missing={missing}, checksum_changed={changed}')
    return len(tested)


def main():
    try:
        core = tomllib.loads(Path(sys.argv[1]).read_text(encoding='utf-8'))
        harness = tomllib.loads(Path(sys.argv[2]).read_text(encoding='utf-8'))
        count = validate(core, harness)
    except (IndexError, OSError, ValueError, TypeError) as exc:
        print(f'Oracle lock consistency failed: {exc}', file=sys.stderr)
        return 1
    print(f'{count} harness registry packages match CORE lock; does not lock toolchains or prove distribution provenance.')
    return 0


if __name__ == '__main__':
    sys.exit(main())
