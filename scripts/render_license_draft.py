#!/usr/bin/env python3
"""Build an explicitly incomplete third-party source-evidence draft, not a legal audit."""
import argparse
import hashlib
import json
import re
import sys
from pathlib import Path

from render_gradle_inventory import render as render_gradle

MAX_FILE = 2_000_000
MAX_TOTAL = 32_000_000
HEX = re.compile(r'^[0-9a-f]{64}$')


def display(value):
    return json.dumps(value, ensure_ascii=True)


def fence(text):
    longest = max((len(match.group()) for match in re.finditer(r'`+', text)), default=0)
    if longest > 1000:
        raise ValueError('license source contains excessive backtick sequence')
    marker = '`' * max(3, longest + 1)
    return marker + '\n' + text + ('' if text.endswith('\n') else '\n') + marker


def build(gradle, cargo, evidence_dir, supplements):
    gradle_section = render_gradle(gradle)
    if not isinstance(cargo, dict) or cargo.get('schema') != 'statforge.cargo-license-source-evidence.v1' or cargo.get('complete_distribution_audit') is not False:
        raise ValueError('invalid Cargo evidence report')
    components = cargo.get('components')
    if not isinstance(components, list) or not components:
        raise ValueError('no Cargo evidence components')
    root = Path(evidence_dir).resolve()
    blobs, rows, seen = {}, [], set()
    for item in components:
        if not isinstance(item, dict) or not all(isinstance(item.get(key), str) and item[key] for key in ('id', 'name', 'version')):
            raise ValueError('invalid Cargo evidence component')
        if item['id'] in seen:
            raise ValueError('duplicate Cargo package id')
        seen.add(item['id'])
        files, warnings = item.get('files'), item.get('warnings')
        if not isinstance(files, list) or not isinstance(warnings, list) or not all(isinstance(w, str) for w in warnings):
            raise ValueError('invalid Cargo evidence files or warnings')
        file_hashes = []
        for entry in files:
            if not isinstance(entry, dict):
                raise ValueError('invalid evidence file')
            sha, size = entry.get('sha256'), entry.get('size')
            if not isinstance(sha, str) or not HEX.fullmatch(sha) or type(size) is not int or not 0 < size <= MAX_FILE:
                raise ValueError('invalid evidence hash or size')
            if entry.get('evidence_file') != f'files/{sha}.txt':
                raise ValueError('unexpected evidence path')
            path = (root / 'files' / f'{sha}.txt').resolve()
            if root not in path.parents:
                raise ValueError('evidence path escapes root')
            if path.stat().st_size != size:
                raise ValueError('evidence file size differs from report')
            data = path.read_bytes()
            if len(data) != size or hashlib.sha256(data).hexdigest() != sha:
                raise ValueError('evidence file bytes differ from reported hash or size')
            blobs[sha] = data
            file_hashes.append(sha)
        rows.append({'name': item['name'], 'version': item['version'], 'id': item['id'],
                     'declared_license': item.get('declared_license'), 'source_sha256': sorted(set(file_hashes)),
                     'warnings': warnings})
    supplemental_rows = []
    for path in supplements:
        if not 0 < Path(path).stat().st_size <= MAX_FILE:
            raise ValueError('invalid supplemental source size')
        data = Path(path).read_bytes()
        if not data or len(data) > MAX_FILE:
            raise ValueError('invalid supplemental source size')
        sha = hashlib.sha256(data).hexdigest()
        blobs[sha] = data
        supplemental_rows.append({'file': Path(path).name, 'sha256': sha,
                                  'scope': 'manual upstream evidence; not verified identical to resolved artifact'})
    if sum(len(value) for value in blobs.values()) > MAX_TOTAL:
        raise ValueError('draft source bundle exceeds size limit')
    rows.sort(key=lambda entry: (entry['name'], entry['version'], entry['id']))
    lines = ['# THIRD PARTY LICENSES — DRAFT / INCOMPLETE', '',
             '**NOT APPROVED FOR DISTRIBUTION.** This is a review aid, not a complete notice bundle or legal audit.',
             'Cargo metadata includes host/dev dependencies; Gradle POM declarations are not a list of APK contents.',
             'License choices, dependency-to-APK attribution, missing notices, project obligations, and artifact integrity require review.', '',
             '## Cargo source evidence (metadata and warnings)', '', fence(json.dumps(rows, indent=2, ensure_ascii=True)), '',
             '## Gradle runtime POM declarations', '', gradle_section, '',
             '## Manually sourced supplemental evidence', '', fence(json.dumps(supplemental_rows, indent=2, ensure_ascii=True)), '',
             '## Collected source bytes', '',
             'Each block is a candidate source file identified by SHA-256; inclusion does not establish applicable terms.', '']
    for sha, data in sorted(blobs.items()):
        try:
            text = data.decode('utf-8')
            if any(ord(char) < 32 and char not in '\n\r\t' for char in text):
                raise UnicodeError('non-text control character')
        except UnicodeError:
            lines.extend([f'### SHA-256 `{sha}`', '', 'Non-text source omitted from this draft; see source evidence artifact.', ''])
            continue
        lines.extend([f'### SHA-256 `{sha}`', '', fence(text), ''])
    return '\n'.join(lines) + '\n'


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('--gradle-report', type=Path, required=True)
    parser.add_argument('--cargo-evidence', type=Path, required=True)
    parser.add_argument('--supplement', type=Path, action='append', default=[])
    parser.add_argument('--output', type=Path, required=True)
    args = parser.parse_args()
    try:
        gradle = json.loads(args.gradle_report.read_text(encoding='utf-8'))
        cargo = json.loads((args.cargo_evidence / 'CARGO_LICENSE_SOURCE_EVIDENCE.json').read_text(encoding='utf-8'))
        result = build(gradle, cargo, args.cargo_evidence, args.supplement)
        args.output.parent.mkdir(parents=True, exist_ok=True)
        args.output.write_text(result, encoding='utf-8')
    except (OSError, ValueError, KeyError, TypeError) as exc:
        print(f'License draft failed: {exc}', file=sys.stderr)
        return 1
    print(f'Draft source evidence written to {args.output}; NOT a complete distribution audit.')
    return 0


if __name__ == '__main__':
    sys.exit(main())
