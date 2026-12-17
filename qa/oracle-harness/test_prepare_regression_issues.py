import copy
import json
import tempfile
import unittest
from pathlib import Path
import prepare_regression_issues as script


class IssuePreparationTest(unittest.TestCase):
    def setUp(self):
        self.temp = tempfile.TemporaryDirectory()
        self.addCleanup(self.temp.cleanup)
        self.root = Path(self.temp.name)
        method = 'general.reg.ols'
        (self.root / method).mkdir()
        (self.root / method / 'ols_01.json').write_text(json.dumps({'method_id': method, 'request': {'method_id': method},
            'dataset': {'columns': {'x': [1, 2]}}, 'expected': {'slope': 1.0}, 'tolerance': {'abs': 0.01, 'rel': 0.0}}))
        self.case = {'method_id': method, 'fixture': method + '/ols_01.json', 'status': 'fail', 'differences': [
            {'key': 'slope', 'actual': 2.0, 'expected': 1.0, 'difference': 1.0, 'tolerance': 0.01}]}
        self.report = {'schema': 'statforge.rust-oracle-report.v1', 'cases': [self.case]}
        self.sha = 'a' * 40
        self.url = 'https://github.com/example/repo/actions/runs/123'

    def test_valid_numeric_case_and_structural_error(self):
        result = script.prepare(self.report, self.root, self.sha, self.url)
        self.assertIn('"Rust": 2.0', result['general.reg.ols'])
        self.assertIn('"R": 1.0', result['general.reg.ols'])
        self.case['differences'] = []
        self.assertEqual(script.prepare(self.report, self.root, self.sha, self.url), {})

    def test_rejects_unsafe_and_false_claims(self):
        for mode in ('path', 'method', 'nan', 'wrong_expected', 'wrong_delta', 'not_failure', 'bad_sha', 'bad_url'):
            report = copy.deepcopy(self.report)
            case = report['cases'][0]
            sha, url = self.sha, self.url
            if mode == 'path': case['fixture'] = '../secret.json'
            if mode == 'method': case['method_id'] = 'bad/evil'
            if mode == 'nan': case['differences'][0]['actual'] = float('nan')
            if mode == 'wrong_expected': case['differences'][0]['expected'] = 5
            if mode == 'wrong_delta': case['differences'][0]['difference'] = 42
            if mode == 'not_failure': case['differences'][0]['actual'] = 1.0
            if mode == 'bad_sha': sha = 'abc'
            if mode == 'bad_url': url = 'https://example.com'
            with self.subTest(mode=mode), self.assertRaises(ValueError): script.prepare(report, self.root, sha, url)


if __name__ == '__main__':
    unittest.main()
