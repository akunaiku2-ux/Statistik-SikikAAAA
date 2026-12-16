import importlib.util
import json
import tempfile
import unittest
from pathlib import Path

spec = importlib.util.spec_from_file_location('coverage_check', Path(__file__).with_name('check_coverage.py'))
module = importlib.util.module_from_spec(spec)
spec.loader.exec_module(module)


class CoverageTest(unittest.TestCase):
    def setUp(self):
        self.tmp = tempfile.TemporaryDirectory()
        self.addCleanup(self.tmp.cleanup)
        self.root = Path(self.tmp.name)
        self.fixtures = self.root / 'fixtures'
        self.reports = self.root / 'reports'
        self.reports.mkdir()
        self.catalog = {'methods': [{'id': 'general.reg.ols', 'status': 'implemented'},
                                    {'id': 'planned.one', 'status': 'planned'}]}
        self.method = self.fixtures / 'general.reg.ols'
        self.method.mkdir(parents=True)
        (self.method / 'ols_01.json').write_text('{}')
        (self.reports / 'ols-report.json').write_text(json.dumps({'ols_01.json': {'status': 'pass'}}))

    def check(self):
        return module.validate(self.catalog, self.fixtures, self.reports)

    def test_passing(self):
        self.assertEqual(self.check(), [])

    def test_summary_distinguishes_planned_and_failed(self):
        summary = module.summarize(self.catalog, self.check())
        self.assertEqual(summary['overall'], 'pass')
        self.assertEqual(summary['methods']['general.reg.ols']['status'], 'pass')
        self.assertEqual(summary['methods']['planned.one']['status'], 'not_implemented')
        text = module.markdown(summary)
        self.assertIn('not a numerical pass', text)
        (self.reports / 'ols-report.json').unlink()
        summary = module.summarize(self.catalog, self.check())
        self.assertEqual(summary['overall'], 'fail')
        self.assertEqual(summary['methods']['general.reg.ols']['status'], 'fail')

    def test_new_implementation_without_adapter_fails(self):
        self.catalog['methods'][1]['status'] = 'implemented'
        self.assertTrue(any('no real-engine oracle adapter' in error for error in self.check()))

    def test_missing_extra_and_nonpassing_report_fail(self):
        path = self.reports / 'ols-report.json'
        for report in ({}, {'ols_01.json': {'status': 'partial'}},
                       {'ols_01.json': {'status': 'pass'}, 'extra.json': {'status': 'pass'}}):
            path.write_text(json.dumps(report))
            with self.subTest(report=report): self.assertTrue(self.check())
        path.unlink()
        self.assertTrue(self.check())

    def test_no_implemented_duplicate_unknown_or_missing_fixtures_fail(self):
        self.catalog['methods'][0]['status'] = 'planned'
        self.assertTrue(self.check())
        self.catalog['methods'][0]['status'] = 'implemented'
        self.catalog['methods'].append(dict(self.catalog['methods'][0]))
        self.assertTrue(self.check())
        self.catalog['methods'].pop()
        (self.method / 'ols_01.json').unlink()
        self.assertTrue(self.check())
        self.catalog['methods'][0]['status'] = 'other'
        self.assertTrue(self.check())


if __name__ == '__main__': unittest.main()
