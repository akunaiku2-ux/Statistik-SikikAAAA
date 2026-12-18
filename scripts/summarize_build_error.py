#!/usr/bin/env python3
"""Surface a bounded useful Gradle failure excerpt as Actions annotations."""
import re
import sys
from pathlib import Path


def extract(text):
    lines = re.sub(r"\x1b\[[0-9;]*[A-Za-z]", "", text).splitlines()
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
    # Gradle test output names failed tests before the generic failure summary.
    # Keep only the test identity, not arbitrary test output or stack traces.
    failed_tests = [line.strip() for line in lines
                    if re.match(r"^\s*[^\s].*\s>\s.+\sFAILED\s*$", line)
                    and len(line.strip()) <= 500]
    if failed_tests:
        return 'Failing Gradle tests: ' + '; '.join(failed_tests[:20])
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


def annotations(text, label="APP"):
    text = re.sub(r'\x1b\[[0-9;]*[A-Za-z]', '', extract(text))
    label = re.sub(r'[^A-Za-z0-9_-]', '_', label)[:40] or 'BUILD'
    # One Actions step is limited to 10 annotations, including the exit-status annotation.
    for start in range(0, min(len(text), 7200), 900):
        chunk = text[start:start + 900].replace('%', '%25').replace('\r', '%0D').replace('\n', '%0A')
        print(f'::error::{label}: {chunk}')


if __name__ == '__main__':
    annotations(Path(sys.argv[1]).read_text(encoding='utf-8', errors='replace'), sys.argv[2] if len(sys.argv) > 2 else 'APP')
