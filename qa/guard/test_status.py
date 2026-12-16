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
        catalog = {'methods': [{'status': 'planned'}, {'status': 'implemented'}]}
        issues = [{'title': 'A', 'url': 'https://github.com/example', 'labels': [{'name': 'for:core'}]}]
        with tempfile.TemporaryDirectory() as tmp:
            output = status.render(Path(tmp), catalog, {'counts': {'not_run': 2}}, issues)
        self.assertIn('implemented: 1; planned: 1', output)
        self.assertIn('not_run: 2', output)
        self.assertIn('for:core: 1', output)
        self.assertIn('for:platform: 0', output)
