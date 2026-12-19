#!/usr/bin/env python3
"""Build a status snapshot from repository progress and optional machine outputs."""
import argparse
import hashlib
import json
import re
import subprocess
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parents[1]


def summarize_progress(text):
    """Summarize ledger rows or the newest dated progress entry without claiming completion."""
    statuses = ('DONE', 'IN_PROGRESS', 'BLOCKED_EXTERNAL', 'TODO')
    rows = []
    for line in text.splitlines():
        if not line.lstrip().startswith('|'):
            continue
        columns = [part.strip().strip('`') for part in line.strip().strip('|').split('|')]
        if len(columns) < 5 or columns[0] in ('ID', '---') or set(columns[0]) <= {'-', ':'}:
            continue
        if columns[3] in statuses:
            rows.append((columns[0], columns[1], columns[3]))
    if not rows:
        lines = text.splitlines()
        dated = [(index, re.search(r'20\d{2}-\d{2}-\d{2}', line).group(0))
                 for index, line in enumerate(lines) if re.search(r'20\d{2}-\d{2}-\d{2}', line)]
        start = max(dated, key=lambda item: (item[1], item[0]))[0] if dated else 0
        paragraphs = [line.strip() for line in lines[start + 1:]
                      if line.strip() and not line.strip().startswith('#')]
        if not paragraphs:
            paragraphs = [line.strip() for line in lines
                          if line.strip() and not line.strip().startswith('#')]
        if not paragraphs:
            return ['Ringkasan status tidak tersedia.']
        excerpt = paragraphs[0]
        if len(excerpt) > 500:
            excerpt = excerpt[:497].rsplit(' ', 1)[0] + '...'
        return ['Ringkasan terbaru dari entri bertanggal (up to 500 characters): ' + excerpt]
    counts = {state: sum(row[2] == state for row in rows) for state in statuses}
    labels = {'DONE': 'DONE', 'IN_PROGRESS': 'IN_PROGRESS',
              'BLOCKED_EXTERNAL': 'BLOCKED_EXTERNAL', 'TODO': 'belum dimulai'}
    summary = ['Tugas: ' + '; '.join(f'{labels[state]}: {counts[state]}' for state in statuses) + f'; total: {len(rows)}.']
    active = [f'{identity} {title} [{state}]' for identity, title, state in rows if state in ('IN_PROGRESS', 'BLOCKED_EXTERNAL')]
    if active:
        summary.append('Aktif/terblokir: ' + '; '.join(active[:4]))
    return summary


def summarize_journal(text):
    headings = [line.strip('# ').strip() for line in text.splitlines() if line.startswith('## ')]
    if not headings:
        return ['JOURNAL tidak memiliki entri bertanggal yang dapat diringkas.']
    latest = headings[-1]
    return [f'Entri terbaru: {latest}']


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


def registry_source_counts(source):
    """Count the current catalog factory only when its status logic matches its source.

    This is an explicitly static fallback, never represented as a runtime probe.
    """
    text = source.read_text(encoding='utf-8')
    ids_block = re.search(r'const METHOD_IDS:\s*&\[&str\]\s*=\s*&\[(.*?)\n\];', text, re.S)
    if not ids_block:
        raise ValueError('canonical registry ID block not found')
    ids = re.findall(r'"([^"\n]+)"', ids_block.group(1))
    if not ids or len(set(ids)) != len(ids):
        raise ValueError('canonical registry IDs are empty or duplicated')
    constants = []
    for name in ('DESCRIPTIVES_SUMMARY_ID', 'DESCRIPTIVES_EXPLORE_ID', 'OLS_ID'):
        match = re.search(rf'const {name}:\s*&str\s*=\s*"([^"]+)"\s*;', text)
        if not match:
            raise ValueError(f'catalog implementation ID constant missing: {name}')
        constants.append(match.group(1))
    if len(set(constants)) != len(constants) or not set(constants).issubset(ids):
        raise ValueError('implemented registry IDs do not match canonical IDs')
    if not re.search(r'let implemented = is_descriptives \|\| is_explore \|\| is_ols;', text):
        raise ValueError('registry implementation classification changed; runtime catalog required')
    return len(constants), len(ids) - len(constants), len(ids), hashlib.sha256(text.encode('utf-8')).hexdigest()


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


def render(root, catalog=None, oracle=None, issues=None, source_sha=None, oracle_evidence=None):
    if source_sha is not None and (not isinstance(source_sha, str) or not re.fullmatch(r'[0-9a-f]{40}', source_sha)):
        raise ValueError('source SHA must be a full lowercase commit SHA')
    output = ['# Status StatForge', '', 'Status dibuat dari sumber local; "tidak tersedia" bukan berarti lulus.', '']
    if source_sha:
        output.extend([f'SHA sumber yang diberikan pemanggil: `{source_sha}`; verifikasi asal input dan konteks run CI.', ''])
    for agent in ('core', 'app', 'platform'):
        path = root / 'docs/progress' / f'{agent}.md'
        output.extend([f'## {agent.upper()}', ''])
        if not path.exists():
            output.append('Progress belum tersedia.')
        else:
            output.append(f'[Progress lengkap](progress/{agent}.md)')
            output.extend([''] + summarize_progress(path.read_text(encoding='utf-8')))
            ledger_path = root / 'docs/progress' / agent / 'LEDGER.md'
            if ledger_path.is_file():
                output.append('Rincian ledger agen:')
                output.extend('- ' + item for item in summarize_progress(ledger_path.read_text(encoding='utf-8')))
            else:
                output.append('Ledger terstruktur agen tidak tersedia.')
            journal_path = root / 'docs/progress' / agent / 'JOURNAL.md'
            if journal_path.is_file():
                output.extend(summarize_journal(journal_path.read_text(encoding='utf-8')))
            else:
                output.append('JOURNAL.md agen tidak tersedia.')
        output.append('')
    output.extend(['## Katalog', ''])
    if catalog is None:
        output.append('Katalog runtime dari probe tidak tersedia.')
        registry = root / 'rust-core/stat-engine/src/registry.rs'
        if registry.is_file():
            try:
                implemented, planned, total, fingerprint = registry_source_counts(registry)
            except (OSError, ValueError) as exc:
                output.append(f'Hitungan dari sumber registri juga tidak tersedia: {exc}.')
            else:
                output.append(f'Sumber registri: {total} metode; implemented: {implemented}; planned: {planned}.')
                output.append(f'Static fallback, not runtime-probe evidence; source SHA-256 `registry.rs`: `{fingerprint}`.')
    else:
        implemented, planned, total = catalog_counts(catalog)
        output.append(f'Metode implemented: {implemented}; planned: {planned}; total: {total}.')
        output.append('Katalog berasal dari file masukan; periksa SHA dan asalnya sebelum menganggapnya status main terkini.')
    output.extend(['', '## Oracle', ''])
    if oracle is None:
        output.append('Laporan pembanding mesin aktual tidak tersedia.')
        if oracle_evidence is not None:
            required = {'run_id', 'head_sha', 'conclusion', 'harness_summary', 'url'}
            if not isinstance(oracle_evidence, dict) or set(oracle_evidence) != required:
                raise ValueError('invalid oracle workflow evidence fields')
            if (type(oracle_evidence['run_id']) is not int or oracle_evidence['run_id'] <= 0
                    or not isinstance(oracle_evidence['head_sha'], str)
                    or not re.fullmatch(r'[0-9a-f]{40}', oracle_evidence['head_sha'])
                    or oracle_evidence['conclusion'] not in ('success', 'failure')
                    or not isinstance(oracle_evidence['harness_summary'], str)
                    or not oracle_evidence['harness_summary']
                    or not isinstance(oracle_evidence['url'], str)
                    or not oracle_evidence['url'].startswith('https://github.com/')):
                raise ValueError('invalid oracle workflow evidence value')
            output.append(f"Workflow oracle terakhir yang dibaca: run [{oracle_evidence['run_id']}]({oracle_evidence['url']}) "
                          f"({oracle_evidence['conclusion']}) pada SHA `{oracle_evidence['head_sha']}`.")
            output.append('Ringkasan anotasi harness: ' + oracle_evidence['harness_summary'])
            output.append('Berkas coverage method-level tidak tersedia untuk dibaca; angka harness tidak menggantikan laporan oracle per metode.')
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
    parser.add_argument('--oracle-evidence', type=Path, help='JSON metadata and annotation from a verified GitHub oracle run')
    parser.add_argument('--github-issues', action='store_true', help='fetch open GitHub issues via gh')
    parser.add_argument('--source-sha', help='full commit SHA provided by the caller (not independently verified)')
    parser.add_argument('--output', type=Path, default=ROOT / 'docs/STATUS.md')
    args = parser.parse_args()
    try:
        catalog = json.loads(args.catalog.read_text()) if args.catalog else None
        oracle = json.loads(args.oracle_report.read_text()) if args.oracle_report else None
        oracle_evidence = json.loads(args.oracle_evidence.read_text()) if args.oracle_evidence else None
        issues = None
        if args.github_issues:
            issues = json.loads(subprocess.check_output(['gh', 'issue', 'list', '--state', 'open', '--limit', '100', '--json', 'title,labels,url'], cwd=ROOT, text=True, timeout=30))
        result = render(ROOT, catalog, oracle, issues, args.source_sha, oracle_evidence)
        args.output.write_text(result, encoding='utf-8')
    except (OSError, ValueError, TypeError, KeyError, subprocess.SubprocessError) as exc:
        print(f'Status update failed: {exc}', file=sys.stderr)
        return 1
    print(f'Status written to {args.output}')
    return 0


if __name__ == '__main__':
    sys.exit(main())
