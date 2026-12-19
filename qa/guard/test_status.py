import importlib.util
import tempfile
import unittest
from pathlib import Path

spec = importlib.util.spec_from_file_location('status', Path(__file__).resolve().parents[2] / 'scripts/status.py')
status = importlib.util.module_from_spec(spec)
spec.loader.exec_module(status)


class StatusTest(unittest.TestCase):
    def test_missing_sources_reported_not_passed(self):
        with tempfile.TemporaryDirectory() as tmp:
            output = status.render(Path(tmp))
        self.assertIn('Progress belum tersedia', output)
        self.assertIn('Katalog runtime dari probe tidak tersedia', output)
        self.assertIn('Laporan pembanding mesin aktual tidak tersedia', output)

    def test_counts_and_labels(self):
        catalog = {'methods': [{'id': 'a', 'status': 'planned'}, {'id': 'b', 'status': 'implemented'}]}
        issues = [{'title': 'A', 'url': 'https://github.com/example', 'labels': [{'name': 'for:core'}]}]
        with tempfile.TemporaryDirectory() as tmp:
            output = status.render(Path(tmp), catalog, {'counts': {'pass': 0, 'fail': 0, 'not_implemented': 0, 'not_run': 2}}, issues)
        self.assertIn('implemented: 1; planned: 1', output)
        self.assertIn('not_run: 2', output)
        self.assertIn('for:core: 1', output)
        self.assertIn('for:platform: 0', output)

    def test_direct_engine_report_is_method_scoped_and_planned_not_pass(self):
        report = {'overall': 'pass', 'methods': {'a': {'status': 'pass', 'catalog_status': 'implemented'}, 'b': {'status': 'not_implemented', 'catalog_status': 'planned'}}}
        with tempfile.TemporaryDirectory() as tmp:
            output = status.render(Path(tmp), oracle=report)
        self.assertIn('Laporan per metode: pass: 1; fail: 0; not_implemented: 1; not_run: 0', output)
        self.assertIn('planned berasal dari katalog, bukan lulus numerik', output)
        self.assertIn('asal dan SHA file masukan harus diverifikasi', output)

    def test_reject_malformed_or_misleading_input(self):
        for catalog in ({'methods': []}, {'methods': [{'id': 'a', 'status': 'unknown'}]},
                        {'methods': [{'id': 'a', 'status': 'planned'}, {'id': 'a', 'status': 'implemented'}]}):
            with self.subTest(catalog=catalog), self.assertRaises(ValueError): status.catalog_counts(catalog)
        for report in ({'counts': {}}, {'counts': {'pass': True, 'fail': 0, 'not_implemented': 0, 'not_run': 0}},
                       {'overall': 'pass', 'methods': {'x': {'status': 'fail'}}},
                       {'overall': 'pass', 'methods': {}}, {'overall': 'pass', 'methods': {'x': {'status': 'unknown'}}}):
            with self.subTest(report=report), self.assertRaises(ValueError): status.oracle_summary(report)

    def test_cli_does_not_overwrite_on_bad_input(self):
        import subprocess
        import sys
        with tempfile.TemporaryDirectory() as tmp:
            root = Path(tmp)
            source, output = root / 'bad.json', root / 'status.md'
            source.write_text('{"counts": {}}')
            output.write_text('original')
            result = subprocess.run([sys.executable, str(Path(__file__).resolve().parents[2] / 'scripts/status.py'),
                                     '--oracle-report', str(source), '--output', str(output)], capture_output=True, text=True)
            self.assertNotEqual(result.returncode, 0)
            self.assertEqual(output.read_text(), 'original')

    def test_legacy_report_and_consistency_between_inputs(self):
        old = {'counts': {'pass': 1, 'fail': 0, 'not_implemented': 1, 'not_run': 0},
               'methods': {'a': {'status': 'pass'}}}
        self.assertEqual(status.oracle_summary(old)[0], 'fixture')
        catalog = {'methods': [{'id': 'a', 'status': 'implemented'}]}
        oracle = {'overall': 'pass', 'methods': {'a': {'status': 'pass', 'catalog_status': 'implemented'}}}
        with tempfile.TemporaryDirectory() as tmp:
            status.render(Path(tmp), catalog=catalog, oracle=oracle)
            oracle['methods']['a']['catalog_status'] = 'planned'
            with self.assertRaises(ValueError): status.render(Path(tmp), catalog=catalog, oracle=oracle)

    def test_source_sha_is_explicit_and_validated(self):
        with tempfile.TemporaryDirectory() as tmp:
            output = status.render(Path(tmp), source_sha='a' * 40)
            self.assertIn('SHA sumber yang diberikan pemanggil', output)
            self.assertIn('a' * 40, output)
            with self.assertRaises(ValueError): status.render(Path(tmp), source_sha='HEAD')

    def test_static_registry_count_is_labelled_as_non_runtime_fallback(self):
        root = Path(__file__).resolve().parents[2]
        implemented, planned, total, fingerprint = status.registry_source_counts(
            root / 'rust-core/stat-engine/src/registry.rs')
        self.assertEqual((implemented, planned, total), (3, 118, 121))
        self.assertEqual(len(fingerprint), 64)

    def test_oracle_run_annotation_is_reported_without_overclaiming_per_method_results(self):
        evidence = {'run_id': 50448937574, 'head_sha': '3968ec85a75c912048dcfbf7437881395d0602b1',
                    'conclusion': 'success', 'harness_summary': '18 methods, 180 not_implemented, 36 pass',
                    'url': 'https://github.com/akunaiku2-ux/Statistik-SikikAAAA/actions/runs/50448937574'}
        with tempfile.TemporaryDirectory() as tmp:
            output = status.render(Path(tmp), oracle_evidence=evidence)
        self.assertIn('run [50448937574]', output)
        self.assertIn('36 pass', output)
        self.assertIn('tidak menggantikan laporan oracle per metode', output)
        evidence['head_sha'] = 'invalid'
        with tempfile.TemporaryDirectory() as tmp, self.assertRaises(ValueError):
            status.render(Path(tmp), oracle_evidence=evidence)

    def test_progress_summary_selects_latest_dated_narrative(self):
        text = '## Old (2026-12-16)\n\nOld facts.\n\n## New (2026-12-19)\n\nCurrent evidence.\n'
        self.assertIn('Current evidence.', '\n'.join(status.summarize_progress(text)))

    def test_journal_summary_uses_latest_entry_heading(self):
        entries = '## Older entry\n\nDetails\n\n## 2026-12-19 — Latest entry\n\nMore details\n'
        self.assertEqual(status.summarize_journal(entries), ['Entri terbaru: 2026-12-19 — Latest entry'])

    def test_charter_matches_platform_prompt_section_a_exactly(self):
        root = Path(__file__).resolve().parents[2]
        prompt = (root / 'docs/agents/platform/MASTER_PROMPT.md').read_text(encoding='utf-8')
        start = prompt.index('# BAGIAN A')
        end = prompt.index('\n# BAGIAN B:')
        expected = prompt[start:end].rstrip() + '\n'
        actual = (root / 'docs/CHARTER.md').read_text(encoding='utf-8')
        self.assertEqual(actual, expected)

    def test_progress_summary_reports_ledger_states_not_arbitrary_tail(self):
        ledger = '''# Ledger\n\n| ID | Task | Acceptance | Status | Evidence |\n|---|---|---|---|---|\n| P-001 | A | x | DONE | proof A |\n| P-002 | B | y | IN_PROGRESS | proof B |\n| P-003 | C | z | BLOCKED_EXTERNAL | proof C |\n'''
        summary = status.summarize_progress(ledger)
        text = '\n'.join(summary)
        self.assertIn('DONE: 1', text)
        self.assertIn('IN_PROGRESS: 1', text)
        self.assertIn('BLOCKED_EXTERNAL: 1', text)
        self.assertIn('P-002', text)
        self.assertNotIn('TODO', text)
