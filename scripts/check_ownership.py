#!/usr/bin/env python3
"""Check both sides of PR renames against the frozen ownership map."""
import argparse
import fnmatch
import json
import subprocess
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent


def allowed(path, patterns):
    positive = any(fnmatch.fnmatchcase(path, p) for p in patterns if not p.startswith('!'))
    excluded = any(fnmatch.fnmatchcase(path, p[1:]) for p in patterns if p.startswith('!'))
    return positive and not excluded


def main():
    parser = argparse.ArgumentParser()
    parser.add_argument('--branch', required=True)
    parser.add_argument('--base', required=True)
    parser.add_argument('--head', default='HEAD')
    args = parser.parse_args()
    mapping = json.loads((ROOT / '.github/ownership.yml').read_text())
    patterns = next((v for k, v in mapping.items() if args.branch.startswith(k)), None)
    if patterns is None:
        print('Branch tanpa prefix agen: pemeriksaan kepemilikan dilewati.')
        return 0
    result = subprocess.run(['git', 'diff', '--name-only', '-z', '--no-renames', args.base + '...' + args.head, '--'], cwd=ROOT, check=True, stdout=subprocess.PIPE)
    paths = [p.decode('utf-8', 'surrogateescape') for p in result.stdout.split(b'\0') if p]
    violations = [p for p in paths if not allowed(p, patterns)]
    if violations:
        for p in violations:
            print(f'Pelanggaran kepemilikan: {p!r}; buka issue for:core, for:app, atau for:platform sesuai pemilik jalur.', file=sys.stderr)
        return 1
    print(f'Kepemilikan OK: {len(paths)} jalur diperiksa untuk {args.branch}.')
    return 0


if __name__ == '__main__':
    sys.exit(main())
