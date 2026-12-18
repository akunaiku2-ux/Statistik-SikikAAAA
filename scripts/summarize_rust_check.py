#!/usr/bin/env python3
"""Show actionable Rust check errors within a shared Actions annotation budget."""
import re
import sys
from pathlib import Path


def extract(text):
    # Strip terminal escapes before matching, not only while printing.
    lines = re.sub(r'\x1b\[[0-9;]*[A-Za-z]', '', text).splitlines()
    # Match compiler diagnostic positions, never occurrences of `error:` in
    # source snippets such as `fn foo(error: &E)`. Cargo's short format
    # prefixes diagnostics with file:line:column, while long format starts
    # directly with error or a panic line.
    diagnostic = re.compile(
        r'^\s*(?:error(?:\[[^\]]+\])?:|thread .* panicked at|'
        r'.+?:[0-9]+:[0-9]+:\s*error(?:\[[^\]]+\])?:)', re.I)
    indices = [i for i, line in enumerate(lines) if diagnostic.search(line)]
    if indices:
        sections = []
        for index in indices[:12]:
            sections.append(lines[index].strip())
            # Include a following location when cargo uses the long diagnostic format.
            if index + 1 < len(lines) and lines[index + 1].lstrip().startswith('-->'):
                sections.append(lines[index + 1].strip())
            # Rust test failures often put the actionable assertion and its
            # observed/expected values immediately after the panic location.
            # Capture only these labelled lines, never arbitrary surrounding
            # output or a following test's panic, and bound each value.
            if re.match(r'^\s*thread .* panicked at', lines[index], re.I):
                for detail in lines[index + 1:index + 7]:
                    stripped = detail.strip()
                    if re.match(r'^(?:thread .* panicked at|note:|stack backtrace:)', stripped, re.I):
                        break
                    if re.match(r'^(?:assertion .+failed|left:|right:)', stripped, re.I):
                        sections.append(stripped[:400])
        return ' | '.join(sections)
    return ' '.join(line.strip() for line in lines[-12:] if line.strip()) or 'check failed without output'


def annotations(text, label):
    text = re.sub(r'\x1b\[[0-9;]*[A-Za-z]', '', extract(text))
    for start in range(0, min(len(text), 2700), 900):
        chunk = text[start:start + 900].replace('%', '%25').replace('\r', '%0D').replace('\n', '%0A')
        print(f'::error::{label}: {chunk}')


if __name__ == '__main__':
    annotations(Path(sys.argv[1]).read_text(encoding='utf-8', errors='replace'), sys.argv[2])
