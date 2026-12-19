import importlib.util
import json
import tempfile
import unittest
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]


def load(name):
    spec = importlib.util.spec_from_file_location(name, Path(__file__).with_name(name + '.py'))
    module = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(module)
    return module


ols = load('check_ols')
summary = load('check_summary')
explore = load('check_explore')
coverage = load('check_coverage')


class QuickPrSubsetTest(unittest.TestCase):
    def test_explicit_case_selection_is_bounded_and_validated(self):
        with tempfile.TemporaryDirectory() as tmp:
            root = Path(tmp)
            for module, prefix in ((ols, 'ols'), (summary, 'summary'), (explore, 'explore')):
                for number in (1, 2):
                    (root / f'{prefix}_{number:02d}.json').write_text('{}')
                self.assertEqual([p.name for p in module.select_cases(root, None)],
                                 [f'{prefix}_01.json', f'{prefix}_02.json'])
                self.assertEqual([p.name for p in module.select_cases(root, [f'{prefix}_02.json'])],
                                 [f'{prefix}_02.json'])
                bad = ([], [f'{prefix}_01.json', f'{prefix}_01.json'], ['../' + f'{prefix}_01.json'],
                       ['wrong_01.json'], [f'{prefix}_missing.json'])
                for requested in bad:
                    with self.subTest(module=module.__name__, requested=requested):
                        with self.assertRaises(ValueError):
                            module.select_cases(root, requested)

    def test_subset_passes_only_exact_selected_reports(self):
        reports = Path(self.temp.name) / 'reports'
        reports.mkdir()
        catalog = {'methods': [
            {'id': 'general.reg.ols', 'status': 'implemented'},
            {'id': 'general.descriptives.summary', 'status': 'implemented'},
            {'id': 'planned.one', 'status': 'planned'},
        ]}
        (reports / 'ols-report.json').write_text(json.dumps({'ols_01.json': {'status': 'pass'}}))
        (reports / 'summary-report.json').write_text(json.dumps({'summary_01.json': {'status': 'pass'}}))
        fixtures = ROOT / 'tools/oracle_r/fixtures'
        self.assertEqual(coverage.validate(catalog, fixtures, reports, subset=coverage.PR_SUBSET_CASES), [])
        summary = coverage.summarize(catalog, [], scope='quick PR subset; full oracle NOT RUN')
        self.assertEqual(summary['overall'], 'pass')
        self.assertIn('full oracle NOT RUN', summary['scope'])
        (reports / 'ols-report.json').write_text(json.dumps({
            'ols_01.json': {'status': 'pass'}, 'ols_02.json': {'status': 'pass'}}))
        self.assertTrue(any('exact selected fixture set' in error
                            for error in coverage.validate(catalog, fixtures, reports,
                                                           subset=coverage.PR_SUBSET_CASES)))

    def test_implemented_explore_requires_its_selected_report(self):
        reports = Path(self.temp.name) / 'reports'
        reports.mkdir()
        for name in ('ols', 'summary'):
            (reports / f'{name}-report.json').write_text(json.dumps({f'{name}_01.json': {'status': 'pass'}}))
        catalog = {'methods': [
            {'id': 'general.reg.ols', 'status': 'implemented'},
            {'id': 'general.descriptives.summary', 'status': 'implemented'},
            {'id': 'general.descriptives.explore', 'status': 'implemented'},
        ]}
        fixtures = ROOT / 'tools/oracle_r/fixtures'
        errors = coverage.validate(catalog, fixtures, reports, subset=coverage.PR_SUBSET_CASES)
        self.assertTrue(any('explore-report.json' in error for error in errors))
        (reports / 'explore-report.json').write_text(json.dumps({'explore_01.json': {'status': 'pass'}}))
        self.assertEqual(coverage.validate(catalog, fixtures, reports, subset=coverage.PR_SUBSET_CASES), [])

    def test_frequency_and_association_are_covered_by_the_explicit_subset(self):
        reports = Path(self.temp.name)
        for name, fixture in (('frequency-report.json', 'frequency_01.json'),
                              ('association-report.json', 'association_01.json')):
            (reports / name).write_text(json.dumps({fixture: {'status': 'pass'}}))
        catalog = {'methods': [
            {'id': 'general.descriptives.frequencies', 'status': 'implemented'},
            {'id': 'general.crosstabs.association', 'status': 'implemented'},
        ]}
        errors = coverage.validate(catalog, ROOT / 'tools/oracle_r/fixtures', reports,
                                   subset=coverage.PR_SUBSET_CASES)
        self.assertEqual(errors, [])

    def test_subset_rejects_new_implemented_method_and_missing_fixture(self):
        with tempfile.TemporaryDirectory() as tmp:
            reports = Path(tmp)
            (reports / 'ols-report.json').write_text(json.dumps({'ols_01.json': {'status': 'pass'}}))
            (reports / 'summary-report.json').write_text(json.dumps({'summary_01.json': {'status': 'pass'}}))
            catalog = {'methods': [
                {'id': 'general.reg.ols', 'status': 'implemented'},
                {'id': 'general.descriptives.summary', 'status': 'implemented'},
                {'id': 'new.implemented', 'status': 'implemented'},
            ]}
            errors = coverage.validate(catalog, ROOT / 'tools/oracle_r/fixtures', reports,
                                       subset=coverage.PR_SUBSET_CASES)
            self.assertTrue(any('new.implemented: implemented method is outside the quick PR subset' in error
                                for error in errors))
            (reports / 'summary-report.json').unlink()
            errors = coverage.validate(catalog, ROOT / 'tools/oracle_r/fixtures', reports,
                                       subset=coverage.PR_SUBSET_CASES)
            self.assertTrue(any('summary-report.json' in error for error in errors))

    def setUp(self):
        self.temp = tempfile.TemporaryDirectory()
        self.addCleanup(self.temp.cleanup)


if __name__ == '__main__':
    unittest.main()
