import copy
import json
import unittest
from pathlib import Path

from prepare_multivariate_issues import convert
from prepare_regression_issues import prepare

ROOT = Path(__file__).resolve().parents[2] / 'tools/oracle_r/multivariate'
SHA = 'a' * 40
URL = 'https://github.com/example/project/actions/runs/123'


class MultivariateIssueTest(unittest.TestCase):
    def setUp(self):
        self.fixture = json.loads((ROOT / 'general.reg.ols/multi_01.json').read_text())
        target = self.fixture['expected']['x1']
        actual = target + 0.1
        self.report = {'multi_01.json': {'status': 'fail', 'errors': [], 'differences': {
            'x1': {'expected': target, 'actual': actual, 'absolute_difference': abs(actual-target), 'tolerance': 1e-10}}}}

    def test_prepare_and_dont_claim_role_translation(self):
        issues = prepare(convert(self.report), ROOT, SHA, URL)
        body = issues['general.reg.ols']
        self.assertIn('absolute_difference', body)
        self.assertIn('predictors', body)
        self.assertNotIn('maps fixture roles', body)

    def test_infrastructure_error_not_numeric(self):
        self.report['multi_01.json']['differences'] = {}
        self.report['multi_01.json']['errors'] = ['process failed']
        self.assertEqual(prepare(convert(self.report), ROOT, SHA, URL), {})

    def test_reject_malformed_and_fabricated(self):
        for kind in ('path', 'forged', 'tolerance', 'pass'):
            report = copy.deepcopy(self.report)
            item = report['multi_01.json']
            if kind == 'path': report['../multi_01.json'] = report.pop('multi_01.json')
            if kind == 'forged': item['differences']['x1']['expected'] += 5
            if kind == 'tolerance': item['differences']['x1']['tolerance'] = 1
            if kind == 'pass': item['status'] = 'pass'
            with self.subTest(kind=kind), self.assertRaises(ValueError):
                prepare(convert(report), ROOT, SHA, URL)


if __name__ == '__main__':
    unittest.main()
