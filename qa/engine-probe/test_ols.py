import importlib.util
import unittest
from pathlib import Path
spec = importlib.util.spec_from_file_location('ols', Path(__file__).with_name('check_ols.py'))
ols = importlib.util.module_from_spec(spec)
spec.loader.exec_module(ols)

class OlsTest(unittest.TestCase):
    def setUp(self):
        self.fixture = {'expected': {'intercept': 2, 'slope': 3, 'residual_df': 8, 'r_squared': .9,
                                     'intercept_se': 1, 'slope_se': 1}, 'tolerance': {'abs': 1e-10, 'rel': 0}}
        self.poll = {'state': 'succeeded', 'result': {'method_id': 'general.reg.ols', 'blocks': [
            {'id':'ols.coefficients','type':'table','columns':[{'key':'term'}, {'key':'estimate'}], 'rows':[['(Intercept)',2], ['x',3]]},
            {'id':'ols.fit','type':'table','columns':[{'key':'statistic'}, {'key':'value'}], 'rows':[['Residual degrees of freedom',8], ['R squared',.9]]}]}}
    def test_missing_standard_errors_reported_as_partial(self):
        result = ols.compare(self.fixture, self.poll)
        self.assertEqual(result['status'], 'partial')
        self.assertEqual(result['not_checked'], ['intercept_se', 'slope_se'])
    def test_difference_fails(self):
        self.poll['result']['blocks'][0]['rows'][1][1] = 4
        self.assertEqual(ols.compare(self.fixture, self.poll)['status'], 'fail')
    def test_standard_error_column_enables_complete_pass(self):
        table = self.poll['result']['blocks'][0]
        table['columns'].append({'key': 'standard_error'})
        for row in table['rows']:
            row.append(1)
        self.assertEqual(ols.compare(self.fixture, self.poll)['status'], 'pass')
    def test_reject_wrong_method(self):
        self.poll['result']['method_id'] = 'general.other.method'
        self.assertEqual(ols.compare(self.fixture, self.poll)['status'], 'fail')
    def test_duplicate_column_rejected(self):
        self.poll['result']['blocks'][0]['columns'][1]['key'] = 'term'
        self.assertEqual(ols.compare(self.fixture, self.poll)['status'], 'fail')
    def test_invalid_fixture_tolerance_or_expected_fails(self):
        for value in (float('nan'), float('inf'), -1, True, 10**500):
            fixture = {**self.fixture, 'tolerance': {'abs': value, 'rel': 0}}
            self.assertEqual(ols.compare(fixture, self.poll)['status'], 'fail')
        fixture = {**self.fixture, 'expected': {**self.fixture['expected'], 'slope': float('nan')}}
        self.assertEqual(ols.compare(fixture, self.poll)['status'], 'fail')
    def test_invalid_output_is_json_serializable(self):
        import json
        self.poll['result']['blocks'][0]['rows'][1][1] = float('nan')
        result = ols.compare(self.fixture, self.poll)
        self.assertEqual(result['status'], 'fail')
        json.dumps(result, allow_nan=False)
        self.assertEqual(ols.compare(self.fixture, {'state': 'succeeded', 'result': []})['status'], 'fail')

    def test_difference_overflow_is_a_serializable_failure(self):
        import json
        self.fixture['expected']['slope'] = 1e308
        self.poll['result']['blocks'][0]['rows'][1][1] = -1e308
        result = ols.compare(self.fixture, self.poll)
        self.assertEqual(result['status'], 'fail')
        json.dumps(result, allow_nan=False)

    def test_failed_job_is_not_accepted(self):
        self.assertEqual(ols.compare(self.fixture, {'state':'failed'})['status'], 'fail')

if __name__ == '__main__': unittest.main()
