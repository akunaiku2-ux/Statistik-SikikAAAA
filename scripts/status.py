#!/usr/bin/env python3
"""Build a status snapshot from repository progress and optional machine outputs."""
import argparse
import json
import re
import subprocess
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parents[1]


def summarize_progress(text):
    lines = [line.strip() for line in text.splitlines()
             if line.strip() and not line.strip().startswith(('#', '|'))]
    return lines[-4:]


def catalog_counts(catalog):
    if not isinstance(catalog, dict) or not isinstance(catalog.get('methods'), list) or not catalog['methods']:
        raise ValueError('invalid or empty catalog')
    methods = catalog['methods']
    if any(not isinstance(item, dict) or item.get('status') not in ('implemented', 'planned') for item in methods):
        raise ValueError('invalid catalog status')
    ids = [item.get('id') for item in methods]
    if any(not isinstance(identity, str) or not identity for identity in ids) or len(set(ids)) != len(ids):
        raise ValueError('missing or duplicate catalog ID')
    return sum(m['status'] == 'implemented' for m in methods), sum(m['status'] == 'planned' for m in methods), len(methods)


def oracle_summary(oracle):
    statuses = ('pass', 'fail', 'not_implemented', 'not_run')
    if not isinstance(oracle, dict):
        raise ValueError('oracle report must be an object')
    if 'overall' in oracle:
        methods = oracle['methods']
        if not isinstance(methods, dict) or not methods or oracle.get('overall') not in ('pass', 'fail'):
            raise ValueError('invalid per-method oracle report')
        values = []
        for method_id, entry in methods.items():
            if not isinstance(method_id, str) or not method_id or not isinstance(entry, dict) or entry.get('status') not in statuses:
                raise ValueError('invalid per-method oracle status')
            catalog_status = entry.get('catalog_status')
            if catalog_status not in ('implemented', 'planned'):
                raise ValueError('invalid oracle catalog status')
            if (entry['status'] == 'pass' and catalog_status != 'implemented') or (entry['status'] == 'not_implemented' and catalog_status != 'planned'):
                raise ValueError('oracle status contradicts catalog status')
            values.append(entry['status'])
        if oracle['overall'] == 'pass' and any(value in ('fail', 'not_run') for value in values):
            raise ValueError('oracle overall pass contradicts method status')
        counts = {state: values.count(state) for state in statuses}
        return 'metode', counts, oracle['overall']
    counts = oracle.get('counts')
    if not isinstance(counts, dict) or any(type(counts.get(state)) is not int or counts[state] < 0 for state in statuses):
        raise ValueError('invalid fixture oracle counts')
    return 'fixture', counts, None


def render(root, catalog=None, oracle=None, issues=None, source_sha=None):
    if source_sha is not None and (not isinstance(source_sha, str) or not re.fullmatch(r'[0-9a-f]{40}', source_sha)):
        raise ValueError('source SHA must be a full lowercase commit SHA')
    output = ['# Status StatForge', '', 'Status dibuat dari sumber lokal; "tidak tersedia" bukan berarti lulus.', '']
    if source_sha:
        output.extend([f'SHA sumber yang diberikan pemanggil: `{source_sha}`; verifikasi asal input dan konteks run CI.', ''])
    for agent in ('core', 'app', 'platform'):
        path = root / 'docs/progress' / f'{agent}.md'
        output.extend([f'## {agent.upper()}', ''])
        if not path.exists():
            output.append('Progres belum tersedia.')
        else:
            output.append(f'[Progres lengkap](progress/{agent}.md)')
            output.extend([''] + summarize_progress(path.read_text(encoding='utf-8')))
        output.append('')
    output.extend(['## Katalog', ''])
    if catalog is None:
        output.append('Katalog mesin aktual tidak tersedia.')
    else:
        implemented, planned, total = catalog_counts(catalog)
        output.append(f'Metode implemented: {implemented}; planned: {planned}; total: {total}.')
        output.append('Katalog berasal dari file masukan; periksa SHA dan asalnya sebelum menganggapnya status main terkini.')
    output.extend(['', '## Oracle', ''])
    if oracle is None:
        output.append('Laporan pembanding mesin aktual tidak tersedia.')
    else:
        unit, counts, overall = oracle_summary(oracle)
        if catalog is not None and unit == 'metode':
            expected = {m['id']: m['status'] for m in catalog['methods']}
            if set(oracle['methods']) != set(expected) or any(
                oracle['methods'][identity].get('catalog_status') != state for identity, state in expected.items()
            ):
                raise ValueError('catalog and oracle report describe different methods or statuses')
        output.append(f'Laporan per {unit}: ' + '; '.join(f'{s}: {counts[s]}' for s in ('pass', 'fail', 'not_implemented', 'not_run')) + '.')
        if overall is not None:
            output.append(f'Status keseluruhan laporan: {overall}; planned berasal dari katalog, bukan lulus numerik.')
        output.append('Catatan: asal dan SHA file masukan harus diverifikasi; laporan bukan bukti JNI atau cakupan seluruh kasus.')
    output.extend(['', '## Issue terbuka', ''])
    if issues is None:
        output.append('Daftar issue tidak diambil.')
    else:
        for agent in ('core', 'app', 'platform'):
            matches = [i for i in issues if any(label['name'] == f'for:{agent}' for label in i.get('labels', []))]
            output.append(f'- for:{agent}: {len(matches)} (maksimum 100 issue terbaru diperiksa)')
            for issue in matches:
                title = issue['title'].replace('\n', ' ').replace('[', '\\[').replace(']', '\\]')
                output.append(f"  - [{title}]({issue['url']})")
    return '\n'.join(output) + '\n'


def main():
    parser = argparse.ArgumentParser()
    parser.add_argument('--catalog', type=Path, help='catalog JSON produced by the real engine')
    parser.add_argument('--oracle-report', type=Path)
    parser.add_argument('--github-issues', action='store_true', help='fetch open GitHub issues via gh')
    parser.add_argument('--source-sha', help='full commit SHA provided by the caller (not independently verified)')
    parser.add_argument('--output', type=Path, default=ROOT / 'docs/STATUS.md')
    args = parser.parse_args()
    try:
        catalog = json.loads(args.catalog.read_text()) if args.catalog else None
        oracle = json.loads(args.oracle_report.read_text()) if args.oracle_report else None
        issues = None
        if args.github_issues:
            issues = json.loads(subprocess.check_output(['gh', 'issue', 'list', '--state', 'open', '--limit', '100', '--json', 'title,labels,url'], cwd=ROOT, text=True, timeout=30))
        result = render(ROOT, catalog, oracle, issues, args.source_sha)
        args.output.write_text(result, encoding='utf-8')
    except (OSError, ValueError, TypeError, KeyError, subprocess.SubprocessError) as exc:
        print(f'Status update failed: {exc}', file=sys.stderr)
        return 1
    print(f'Status written to {args.output}')
    return 0


if __name__ == '__main__':
    sys.exit(main())
