import importlib.util
import json
import unittest
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
spec = importlib.util.spec_from_file_location('catalog_check', ROOT / 'qa/contract-tests/check_catalog.py')
check = importlib.util.module_from_spec(spec)
spec.loader.exec_module(check)
SCHEMA = json.loads((ROOT / 'contracts/v1/catalog.schema.json').read_text())
REGISTRY = check.registry_ids((ROOT / 'docs/CHARTER.md').read_text())


def method(mid):
    return {'id': mid, 'tier': 'general', 'family': 'x', 'title_id': 'x', 'title_en': 'x',
            'description_id': 'x', 'description_en': 'x', 'status': 'planned', 'profiles_supported': [],
            'slots': [], 'options': [], 'references': [], 'supports_canvas': False}


class CatalogTest(unittest.TestCase):
    def test_registry_expansion(self):
        self.assertGreater(len(REGISTRY), 100)
        for mid in ('general.ttest.one_sample', 'general.ttest.paired', 'econ.ts.garch', 'sem.pls.ipma', 'script.run.eviews', 'econ.panel.iv_2sls', 'sem.eval.blindfolding_q2'):
            self.assertIn(mid, REGISTRY)
        self.assertNotIn('general.ttest.independent.paired', REGISTRY)

    def test_complete_and_additive_catalog(self):
        catalog = {'contract': '1.0', 'methods': [method(mid) for mid in sorted(REGISTRY)] + [method('general.future.method')]}
        self.assertEqual(check.validate(catalog, SCHEMA, REGISTRY), [])

    def test_missing_duplicate_panic_and_bad_schema_fail(self):
        catalog = {'contract': '1.0', 'methods': [method(mid) for mid in sorted(REGISTRY)]}
        catalog['methods'].pop()
        catalog['methods'].append(catalog['methods'][0].copy())
        catalog['methods'][0]['description_en'] = 'panicked at example'
        errors = check.validate(catalog, SCHEMA, REGISTRY)
        self.assertTrue(any('missing registry' in e for e in errors))
        self.assertTrue(any('duplicate' in e for e in errors))
        self.assertTrue(any('panic' in e for e in errors))
        self.assertTrue(check.validate({'contract': '2.0', 'methods': []}, SCHEMA, REGISTRY))
