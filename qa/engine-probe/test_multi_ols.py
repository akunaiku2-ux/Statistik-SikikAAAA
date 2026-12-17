import copy
import json
import unittest
from pathlib import Path
import check_multi_ols as check

ROOT = Path(__file__).resolve().parents[2]


class MultiOlsTest(unittest.TestCase):
    def setUp(self):
        self.fixture = json.loads((ROOT / 'tools/oracle_r/multivariate/general.reg.ols/multi_03.json').read_text())
        e = self.fixture['expected']
        rows = [[term, e[key], e[key + '_se']] for term, key in zip(check.TERMS, ('intercept','x1','x2','x3'))]
        self.poll = {'state':'succeeded', 'result': {'method_id':'general.reg.ols', 'profile':'neutral',
                     'warnings':[{'code':'W_LISTWISE_DELETION'}], 'blocks':[
                         {'type':'table','id':'ols.coefficients', 'columns':[{'key':k} for k in ('term','estimate','standard_error')], 'rows':rows},
                         {'type':'table','id':'ols.fit', 'columns':[{'key':'statistic'},{'key':'value'}], 'rows':[
                             ['Residual degrees of freedom',e['residual_df']], ['R squared',e['r_squared']]]}]}}

    def test_12_valid_fixtures(self):
        paths = sorted((ROOT / 'tools/oracle_r/multivariate/general.reg.ols').glob('multi_*.json'))
        self.assertEqual(len(paths), 12)
        self.assertEqual([check.validate_fixture(json.loads(p.read_text())) for p in paths].count(18), 4)

    def test_reject_bad_results(self):
        self.assertEqual(check.compare(self.fixture, self.poll)['status'], 'pass')
        for kind in ('estimate','se','term','duplicate','warning','df','nonfinite','profile','state'):
            poll = copy.deepcopy(self.poll)
            table = poll['result']['blocks'][0]
            if kind == 'estimate': table['rows'][1][1] += 0.001
            if kind == 'se': table['rows'][1][2] += 0.001
            if kind == 'term': table['rows'][1][0] = 'wrong'
            if kind == 'duplicate': table['rows'].append(table['rows'][0])
            if kind == 'warning': poll['result']['warnings'] = []
            if kind == 'df': poll['result']['blocks'][1]['rows'][0][1] += 1
            if kind == 'nonfinite': table['rows'][1][1] = float('nan')
            if kind == 'profile': poll['result']['profile'] = 'stata'
            if kind == 'state': poll['state'] = 'failed'
            with self.subTest(kind=kind): self.assertEqual(check.compare(self.fixture, poll)['status'], 'fail')


if __name__ == '__main__':
    unittest.main()
