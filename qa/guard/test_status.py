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
        self.assertIn('Progres belum tersedia', output)
        self.assertIn('Katalog mesin aktual tidak tersedia', output)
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
