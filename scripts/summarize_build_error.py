#!/usr/bin/env python3
"""Surface a bounded useful Gradle failure excerpt as Actions annotations."""
import re
import sys
from pathlib import Path


def extract(text):
    lines = text.splitlines()
    # AAR check contains actionable numbered dependency/version details after this line.
    aar = next((i for i, line in enumerate(lines) if re.search(r'\d+ issues? (?:were|was) found when checking AAR metadata', line, re.I)), None)
    if aar is not None:
        section = []
        for line in lines[aar:aar + 100]:
            if section and (line.startswith('* Try:') or line.startswith('* Exception is:') or line.startswith('Caused by:')):
                break
            if line.strip():
                section.append(line.strip())
        return ' '.join(section)
    start = next((i for i, line in enumerate(lines) if line.startswith('* What went wrong:')), None)
    if start is not None:
        section = []
        for line in lines[start + 1:start + 30]:
            if line.startswith('* Try:') or line.startswith('* Exception is:'):
                break
            if line.strip():
                section.append(line.strip())
        if section:
            return ' '.join(section)
    return ' '.join(line.strip() for line in lines[-8:] if line.strip()) or 'Build failed without log output.'


def annotations(text):
    text = re.sub(r'\x1b\[[0-9;]*[A-Za-z]', '', extract(text))
    # One Actions step is limited to 10 annotations, including the exit-status annotation.
    for start in range(0, min(len(text), 7200), 900):
        chunk = text[start:start + 900].replace('%', '%25').replace('\r', '%0D').replace('\n', '%0A')
        print(f'::error::APP: {chunk}')


if __name__ == '__main__':
    annotations(Path(sys.argv[1]).read_text(encoding='utf-8', errors='replace'))
