#!/usr/bin/env python3
"""Build a status snapshot from repository progress and optional machine outputs."""
import argparse
import json
import subprocess
from pathlib import Path

ROOT = Path(__file__).resolve().parents[1]


def summarize_progress(text):
    lines = [line.strip() for line in text.splitlines()
             if line.strip() and not line.strip().startswith(('#', '|'))]
    return lines[-4:]


def render(root, catalog=None, oracle=None, issues=None):
    output = ['# Status StatForge', '', 'Status dibuat dari sumber lokal; "tidak tersedia" bukan berarti lulus.', '']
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
        methods = catalog['methods']
        implemented = sum(m.get('status') == 'implemented' for m in methods)
        planned = sum(m.get('status') == 'planned' for m in methods)
        output.append(f'Metode implemented: {implemented}; planned: {planned}; total: {len(methods)}.')
    output.extend(['', '## Oracle', ''])
    if oracle is None:
        output.append('Laporan pembanding mesin aktual tidak tersedia.')
    else:
        counts = oracle['counts']
        output.append('; '.join(f'{s}: {counts.get(s, 0)}' for s in ('pass', 'fail', 'not_implemented', 'not_run')) + '.')
        output.append('Catatan: pembanding belum membuktikan bahwa input berasal dari mesin.')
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
    parser.add_argument('--output', type=Path, default=ROOT / 'docs/STATUS.md')
    args = parser.parse_args()
    catalog = json.loads(args.catalog.read_text()) if args.catalog else None
    oracle = json.loads(args.oracle_report.read_text()) if args.oracle_report else None
    issues = None
    if args.github_issues:
        issues = json.loads(subprocess.check_output(['gh', 'issue', 'list', '--state', 'open', '--limit', '100', '--json', 'title,labels,url'], cwd=ROOT, text=True, timeout=30))
    args.output.write_text(render(ROOT, catalog, oracle, issues), encoding='utf-8')
    print(f'Status written to {args.output}')


if __name__ == '__main__':
    main()
