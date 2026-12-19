import copy
import json
import tempfile
import unittest
from pathlib import Path
import verify_rust_report as checker


class VerifyRustReportTest(unittest.TestCase):
    def setUp(self):
        self.temp = tempfile.TemporaryDirectory()
        self.addCleanup(self.temp.cleanup)
        self.root = Path(self.temp.name)
        for method in ('implemented', 'planned'):
            path = self.root / method
            path.mkdir()
            (path / 'test.json').write_text(json.dumps({'method_id': method}))
        self.catalog = {'methods': [{'id': 'implemented', 'status': 'implemented'}, {'id': 'planned', 'status': 'planned'}]}
        self.report = {'schema': 'statforge.rust-oracle-report.v1', 'errors': [], 'cases': [
            {'fixture': 'implemented/test.json', 'method_id': 'implemented', 'status': 'pass', 'differences': []},
            {'fixture': 'planned/test.json', 'method_id': 'planned', 'status': 'not_implemented', 'differences': []}],
            'methods': {'implemented': {'status': 'pass', 'pass': 1, 'fail': 0, 'not_implemented': 0},
                        'planned': {'status': 'not_implemented', 'pass': 0, 'fail': 0, 'not_implemented': 1}}}

    def test_real_shape(self):
        self.assertEqual(checker.validate(self.root, self.catalog, self.report), {'pass': 1, 'not_implemented': 1, 'methods': 2})

    def test_coverage_report_preserves_catalog_states_without_planned_pass_claims(self):
        report = checker.coverage_report(self.catalog, self.report)
        self.assertEqual(report['overall'], 'pass')
        self.assertEqual(report['methods']['implemented']['status'], 'pass')
        self.assertEqual(report['methods']['implemented']['catalog_status'], 'implemented')
        self.assertEqual(report['methods']['planned']['status'], 'not_implemented')
        self.assertEqual(report['methods']['planned']['catalog_status'], 'planned')
        self.assertEqual(report['methods']['planned']['errors'], [])

    def test_missing_duplicate_failed_and_bad_counts_rejected(self):
        for kind in ('missing', 'duplicate', 'planned_pass', 'error', 'counts', 'boolean_count', 'method_status', 'uncovered'):
            report, catalog = copy.deepcopy(self.report), copy.deepcopy(self.catalog)
            if kind == 'missing': report['cases'].pop()
            if kind == 'duplicate': report['cases'].append(report['cases'][0])
            if kind == 'planned_pass': report['cases'][1]['status'] = 'pass'
            if kind == 'error': report['cases'][0]['error'] = 'failed'
            if kind == 'counts': report['methods']['planned']['not_implemented'] = 9
            if kind == 'boolean_count': report['methods']['planned']['not_implemented'] = True
            if kind == 'method_status': report['methods']['planned']['status'] = 'pass'
            if kind == 'uncovered': catalog['methods'].append({'id': 'new', 'status': 'implemented'})
            with self.subTest(kind=kind), self.assertRaises(ValueError): checker.validate(self.root, catalog, report)


if __name__ == '__main__':
    unittest.main()
