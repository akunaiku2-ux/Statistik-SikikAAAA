#!/usr/bin/env python3
"""Small guardrail, not a substitute for dedicated secret scanning."""
import argparse
import os
import re
import subprocess
import sys
from pathlib import Path

# Construct recognizers so this scanner does not flag its own source.
PATTERNS = {
    'private key': re.compile(rb'-----BEGIN (?:RSA |EC |OPENSSH )?PRIVATE ' + rb'KEY-----'),
    'GitHub token': re.compile(rb'\b(?:gh[pousr]_' + rb'[A-Za-z0-9]{36,255}|github_pat_' + rb'[A-Za-z0-9_]{50,255})\b'),
    'AWS access key': re.compile(rb'\b(?:AKIA|ASIA)' + rb'[A-Z0-9]{16}\b'),
}


def inspect(path, data, max_bytes):
    issues = []
    if len(data) > max_bytes:
        issues.append(f'{path}: {len(data)} bytes exceeds {max_bytes}')
    for name, pattern in PATTERNS.items():
        if pattern.search(data):
            issues.append(f'{path}: possible {name} (value redacted)')
    return issues


def main():
    parser = argparse.ArgumentParser()
    parser.add_argument('--max-bytes', type=int, default=1024 * 1024)
    args = parser.parse_args()
    root = Path(subprocess.check_output(['git', 'rev-parse', '--show-toplevel'], text=True).strip())
    files = subprocess.check_output(['git', 'ls-files', '-z'], cwd=root).split(b'\0')
    issues = []
    scanned = 0
    for raw in filter(None, files):
        name = os.fsdecode(raw)
        path = root / name
        if path.is_symlink():
            # Read the link itself, never follow it outside the checkout.
            data = os.fsencode(os.readlink(path))
        elif path.is_file():
            data = path.read_bytes()
        else:
            issues.append(f'{name}: tracked path missing or not a regular file')
            continue
        issues.extend(inspect(name, data, args.max_bytes))
        scanned += 1
    if issues:
        print('\n'.join(issues), file=sys.stderr)
        return 1
    print(f'Repository check OK: {scanned} tracked files (limit {args.max_bytes} bytes/file).')
    return 0


if __name__ == '__main__':
    sys.exit(main())
