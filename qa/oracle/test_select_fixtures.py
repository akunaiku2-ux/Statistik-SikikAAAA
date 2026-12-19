import importlib.util
import json
import tempfile
import unittest
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
spec = importlib.util.spec_from_file_location('select_oracle_fixtures', ROOT / 'scripts/select_oracle_fixtures.py')
selector = importlib.util.module_from_spec(spec)
spec.loader.exec_module(selector)


class SelectOracleFixturesTest(unittest.TestCase):
    def setUp(self):
        self.temp = tempfile.TemporaryDirectory()
        self.root = Path(self.temp.name)
        self.source = self.root / 'source'
        self.source.mkdir()
        self.target = self.root / 'selected'
        self._write('general.summary/a.json', 'general.summary', 'neutral')
        self._write('general.summary/b.json', 'general.summary', 'stata')
        self._write('general.ols/a.json', 'general.ols', 'neutral')

    def tearDown(self):
        self.temp.cleanup()

    def _write(self, relative, method, profile):
        path = self.source / relative
        path.parent.mkdir(parents=True, exist_ok=True)
        path.write_text(json.dumps({'method_id': method, 'profile': profile}), encoding='utf-8')

    def test_selects_exact_method_and_profile(self):
        count = selector.select_fixtures(self.source, self.target, 'general.summary', '', 'stata')
        self.assertEqual(count, 1)
        self.assertTrue((self.target / 'general.summary/b.json').is_file())
        self.assertFalse((self.target / 'general.summary/a.json').exists())

    def test_selects_family(self):
        self.assertEqual(selector.select_fixtures(self.source, self.target, '', 'general.summary', ''), 2)

    def test_rejects_no_selector_and_unsafe_selector(self):
        for method, family in (('', ''), ('../../secret', ''), ('', 'general;rm') ):
            with self.subTest(method=method, family=family), self.assertRaises(ValueError):
                selector.select_fixtures(self.source, self.target, method, family, '')

    def test_rejects_target_inside_source(self):
        with self.assertRaisesRegex(ValueError, 'outside'):
            selector.select_fixtures(self.source, self.source / 'selected', 'general.summary', '', '')

    def test_rejects_no_matches_and_existing_target(self):
        with self.assertRaisesRegex(ValueError, 'No fixtures'):
            selector.select_fixtures(self.source, self.target, 'unknown.method', '', '')
        self.target.mkdir()
        with self.assertRaisesRegex(ValueError, 'already exist'):
            selector.select_fixtures(self.source, self.target, 'general.summary', '', '')


if __name__ == '__main__':
    unittest.main()
