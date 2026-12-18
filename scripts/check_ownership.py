#!/usr/bin/env python3
"""Check both sides of PR renames against the frozen ownership map."""
import argparse
import fnmatch
import json
import os
import subprocess
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent


def allowed(path, patterns):
    positive = any(fnmatch.fnmatchcase(path, p) for p in patterns if not p.startswith('!'))
    excluded = any(fnmatch.fnmatchcase(path, p[1:]) for p in patterns if p.startswith('!'))
    return positive and not excluded


ROLE_LABELS = {
    'for:core': 'agent-core/',
    'for:app': 'agent-app/',
    'for:platform': 'agent-platform/',
}


def parse_labels(raw):
    """Read label names from the pull-request event payload without trusting them as identity."""
    try:
        value = json.loads(raw)
    except (TypeError, json.JSONDecodeError) as exc:
        raise ValueError('Label PR harus berupa JSON array yang valid') from exc
    if not isinstance(value, list):
        raise ValueError('Label PR harus berupa JSON array')
    names = []
    for item in value:
        if isinstance(item, str):
            name = item
        elif isinstance(item, dict) and isinstance(item.get('name'), str):
            name = item['name']
        else:
            raise ValueError('Setiap label PR harus berupa nama string atau objek dengan name string')
        names.append(name)
    return names


def owner_for(branch, labels, mapping):
    """Return (prefix, patterns, label) and fail closed for unlabelled Arena sessions."""
    prefix = next((key for key in mapping if branch.startswith(key)), None)
    if prefix is not None:
        return prefix, mapping[prefix], None
    if branch.startswith('arena/'):
        roles = [label for label in labels if label in ROLE_LABELS]
        if len(roles) != 1:
            raise ValueError(
                f'Branch Arena {branch!r} memerlukan tepat satu label '
                f'for:core/for:app/for:platform; ditemukan {roles or labels}'
            )
        label = roles[0]
        prefix = ROLE_LABELS[label]
        return prefix, mapping[prefix], label
    return None, None, None


def main():
    parser = argparse.ArgumentParser()
    parser.add_argument('--branch', required=True)
    parser.add_argument('--base', required=True)
    parser.add_argument('--head', default='HEAD')
    parser.add_argument('--labels', default=None, help='JSON array label; default dari environment PR_LABELS')
    args = parser.parse_args()
    mapping = json.loads((ROOT / '.github/ownership.yml').read_text())
    prefix = next((key for key in mapping if args.branch.startswith(key)), None)
    if prefix is None and not args.branch.startswith('arena/'):
        # The Charter exempts non-Agent, unprefixed human branches. Do not let
        # an irrelevant, malformed label payload turn that exemption into a failure.
        print('Branch tanpa prefix agen: pemeriksaan kepemilikan dilewati; payload label tidak dievaluasi.')
        return 0
    try:
        raw_labels = args.labels if args.labels is not None else os.environ.get('PR_LABELS', '[]')
        # Agent-prefixed branches retain their prefix-based behavior. Only Arena
        # branches need the event label payload to choose an attribution role.
        labels = parse_labels(raw_labels) if prefix is None else []
        prefix, patterns, label = owner_for(args.branch, labels, mapping)
    except (KeyError, ValueError) as exc:
        print(f'Pemeriksaan kepemilikan gagal: {exc}', file=sys.stderr)
        return 1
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
    attribution = f' melalui label {label}' if label else ''
    print(f'Kepemilikan OK: {len(paths)} jalur diperiksa untuk {args.branch}{attribution}.')
    return 0


if __name__ == '__main__':
    sys.exit(main())
