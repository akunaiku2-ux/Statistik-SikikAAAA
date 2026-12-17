import copy
import json
import unittest
from pathlib import Path
import check_ols_oracle

FIXTURES = Path(__file__).resolve().parents[2] / 'tools/oracle_r/fixtures/general.reg.ols'


class BridgeOlsOracleTest(unittest.TestCase):
    def test_requires_all_full_and_correct_results(self):
        files = sorted(FIXTURES.glob('ols_*.json'))
        polls = {}
        for path in files:
            expected = json.loads(path.read_text())['expected']
            polls[path.name] = {'state': 'succeeded', 'result': {'method_id': 'general.reg.ols', 'blocks': [
                {'type': 'table', 'id': 'ols.coefficients', 'columns': [{'key': k} for k in ('term', 'estimate', 'standard_error')],
                 'rows': [['(Intercept)', expected['intercept'], expected['intercept_se']], ['x', expected['slope'], expected['slope_se']]]},
                {'type': 'table', 'id': 'ols.fit', 'columns': [{'key': 'statistic'}, {'key': 'value'}],
                 'rows': [['Residual degrees of freedom', expected['residual_df']], ['R squared', expected['r_squared']]]}]}}
        self.assertTrue(all(x['status'] == 'pass' for x in check_ols_oracle.validate(FIXTURES, polls).values()))
        changed = copy.deepcopy(polls)
        changed[files[0].name]['result']['blocks'][0]['rows'][1][1] += 1
        self.assertEqual(check_ols_oracle.validate(FIXTURES, changed)[files[0].name]['status'], 'fail')
        changed = copy.deepcopy(polls)
        table = changed[files[0].name]['result']['blocks'][0]
        table['columns'].pop()
        for row in table['rows']: row.pop()
        self.assertEqual(check_ols_oracle.validate(FIXTURES, changed)[files[0].name]['status'], 'partial')
        polls.pop(files[0].name)
        with self.assertRaises(ValueError): check_ols_oracle.validate(FIXTURES, polls)


if __name__ == '__main__': unittest.main()
