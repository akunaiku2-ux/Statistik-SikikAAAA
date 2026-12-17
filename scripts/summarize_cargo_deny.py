#!/usr/bin/env python3
"""Expose cargo-deny's actual license/advisory errors in bounded CI annotations."""
import re
import sys
from pathlib import Path


def extract(text):
    lines = text.splitlines()
    # cargo-deny's human diagnostics start with error[...] or error:.
    indices = [i for i, line in enumerate(lines) if re.search(r'\berror(?:\[[^\]]+\])?:', line, re.I)]
    if not indices:
        return ' '.join(line.strip() for line in lines[-12:] if line.strip()) or 'cargo-deny failed without output.'
    sections = []
    for index in indices[:4]:
        # Bound each section; include nearby crate and SPDX hints without flooding CI.
        sections.append(' '.join(line.strip() for line in lines[index:index + 12] if line.strip()))
    return ' | '.join(sections)


def annotations(text):
    text = re.sub(r'\x1b\[[0-9;]*[A-Za-z]', '', extract(text))
    for start in range(0, min(len(text), 7200), 900):
        chunk = text[start:start + 900].replace('%', '%25').replace('\r', '%0D').replace('\n', '%0A')
        print(f'::error::cargo-deny: {chunk}')


if __name__ == '__main__':
    annotations(Path(sys.argv[1]).read_text(encoding='utf-8', errors='replace'))
