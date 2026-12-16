#!/usr/bin/env python3
"""Compact rustfmt's diffs so the Actions annotation limit shows more locations."""
import re
import sys
from pathlib import Path


def extract(text):
    lines = text.splitlines()
    selected = []
    for line in lines:
        if line.startswith('Diff in ') or line.startswith('+') or line.startswith('-'):
            selected.append(line.strip())
    return ' | '.join(selected) or ' '.join(line.strip() for line in lines[-10:] if line.strip()) or 'rustfmt failed without output'


def annotations(text, label):
    text = re.sub(r'\x1b\[[0-9;]*[A-Za-z]', '', extract(text))
    for start in range(0, min(len(text), 7200), 900):
        chunk = text[start:start + 900].replace('%', '%25').replace('\r', '%0D').replace('\n', '%0A')
        print(f'::error::{label}: {chunk}')


if __name__ == '__main__':
    annotations(Path(sys.argv[1]).read_text(encoding='utf-8', errors='replace'), sys.argv[2] if len(sys.argv) > 2 else 'rustfmt')
