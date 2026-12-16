#!/usr/bin/env python3
"""Emit bounded GitHub Actions error annotations for a failed check."""
import sys
from pathlib import Path


def escape(text):
    return text.replace('%', '%25').replace('\r', '%0D').replace('\n', '%0A')


def main():
    label = sys.argv[2] if len(sys.argv) > 2 else 'rustfmt'
    lines = Path(sys.argv[1]).read_text(encoding='utf-8', errors='replace').splitlines()
    for line in lines[:30]:
        print('::error::' + escape(label) + ': ' + escape(line[:1000]))
    if len(lines) > 30:
        print(f'::error::{escape(label)}: {len(lines)-30} additional output lines omitted; see job log')
    if not lines:
        print(f'::error::{escape(label)} failed without output; see job log')


if __name__ == '__main__':
    main()
