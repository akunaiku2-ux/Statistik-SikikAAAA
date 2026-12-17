#!/usr/bin/env python3
"""Emit bounded GitHub Actions error annotations for a failed check."""
import re
import sys
from pathlib import Path


def escape(text):
    return text.replace('%', '%25').replace('\r', '%0D').replace('\n', '%0A')


def main():
    label = sys.argv[2] if len(sys.argv) > 2 else 'rustfmt'
    lines = Path(sys.argv[1]).read_text(encoding='utf-8', errors='replace').splitlines()
    selected = lines if len(lines) <= 30 else lines[:15] + lines[-15:]
    for line in selected:
        clean = re.sub(r'\x1b\[[0-9;]*[A-Za-z]', '', line)
        print('::error::' + escape(label) + ': ' + escape(clean[:1000]))
    if len(lines) > 30:
        print(f'::error::{escape(label)}: {len(lines)-30} middle output lines omitted; see job log')
    if not lines:
        print(f'::error::{escape(label)} failed without output; see job log')


if __name__ == '__main__':
    main()
