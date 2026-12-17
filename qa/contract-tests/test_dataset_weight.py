import copy
import math
import unittest
import check_dataset_weight as checker
from test_dataset_split import fixture as split_fixture


def fixture(executed=True):
    source = split_fixture(executed)
    result = {key: copy.deepcopy(source[key]) for key in ('status','initial','before','after')}
    def make_column(index, name, values):
        return {'index':index, 'name':name, 'values':values, 'user_missing_flags':[False]*6}
    for name in ('before','after'):
        result[name]['row_count'] = 6
        result[name]['columns'] = [make_column(0,'x',[0,1,2,3,4,5]),
                                   make_column(1,'y',[1,4,10,20,None,42]),
                                   make_column(2,'freq',[1,2,1,0,1,None])]
    for name in (('initial','applied','after_invalid','undone','redone') if executed else ('initial','current')):
        result[name] = copy.deepcopy(source[name])
        info = result[name]
        info['n_rows'], info['n_cols'] = 6, 3
        info['columns'] = [dict(info['columns'][1], index=i, name=column, n_missing=1 if i in (1,2) else 0) for i,column in enumerate(('x','y','freq'))]
        info['weight_col'] = 2 if name in ('applied','after_invalid','redone') else None
        info['split_cols'] = []
    if not executed:
        result['error'] = copy.deepcopy(source['error'])
        return result
    result['invalid'] = copy.deepcopy(source['invalid'])
    def table(identity, keys, table_rows):
        return {'type':'table','id':identity,'title':'t','notes':[],
                'columns':[{'key':k,'label':k,'align':'left','format':'text','decimals':0} for k in keys],
                'rows':table_rows}
    def poll(method, blocks):
        return {'state':'succeeded','result':{'contract':'1.0','method_id':method,'profile':'neutral',
                'seed':99,'engine_version':'1','options_effective':{},'warnings':[], 'blocks':blocks,'references':[]}}
    expected = {'variable':'y','n':4,'missing':2,'mean':4.75,'sample_std_dev':math.sqrt(14.25),
                'standard_error_mean':math.sqrt(14.25)/2,'min':1,'q1':3.25,'median':4,'q3':5.5,'max':10,'iqr':2.25}
    result['summary'] = poll('general.descriptives.summary', [table('descriptives.summary', list(expected), [list(expected.values())])])
    result['filtered_info'] = copy.deepcopy(result['redone'])
    result['filtered_info']['revision'] = 4
    result['filtered_info']['filter_active'] = True
    result['filtered_rows'] = copy.deepcopy(result['after'])
    result['filtered_rows']['revision'] = 4
    filtered = {'variable':'y','n':3,'missing':2,'mean':6,'sample_std_dev':math.sqrt(12),
                'standard_error_mean':2,'min':4,'q1':4,'median':4,'q3':7,'max':10,'iqr':3}
    result['filtered'] = poll('general.descriptives.summary', [table('descriptives.summary', list(filtered), [list(filtered.values())])])
    result['ols'] = poll('general.reg.ols', [table('ols.coefficients',['term','estimate','standard_error'],
                          [['(Intercept)',.25,math.sqrt(.84375)],['x',4.5,.75]]),
                          table('ols.fit',['statistic','value'], [['Residual degrees of freedom',2],['R squared',1-2.25/42.75]])])
    return result


class WeightContractTest(unittest.TestCase):
    def test_planned_and_implemented(self):
        self.assertEqual(checker.validate(fixture(False)), [])
        self.assertEqual(checker.validate(fixture(True)), [])

    def test_planned_cannot_pass_numeric_failure(self):
        for change in ('error','revision','rows'):
            value = fixture(False)
            if change == 'error': value['error']['code'] = 'E_INTERNAL'
            if change == 'revision': value['current']['revision'] = 1
            if change == 'rows': value['after']['columns'][1]['values'][0] = 10
            with self.subTest(change=change): self.assertTrue(checker.validate(value))

    def test_numeric_and_atomicity_mutations_fail(self):
        for change in ('mean','missing','quantile','coefficient','se','rsquared','df','weight','invalid','rows','filter_mean','filter_metadata','filter_rows'):
            value = fixture()
            if change == 'mean': value['summary']['result']['blocks'][0]['rows'][0][3] = 4.7
            if change == 'missing': value['summary']['result']['blocks'][0]['rows'][0][2] = 0
            if change == 'quantile': value['summary']['result']['blocks'][0]['rows'][0][7] = 3
            if change == 'coefficient': value['ols']['result']['blocks'][0]['rows'][1][1] = 4.4
            if change == 'se': value['ols']['result']['blocks'][0]['rows'][1][2] = 1
            if change == 'rsquared': value['ols']['result']['blocks'][1]['rows'][1][1] = .9
            if change == 'df': value['ols']['result']['blocks'][1]['rows'][0][1] = 3
            if change == 'weight': value['redone']['weight_col'] = None
            if change == 'invalid': value['invalid']['code'] = 'E_INTERNAL'
            if change == 'rows': value['after']['columns'][1]['values'][0] = 100
            if change == 'filter_mean': value['filtered']['result']['blocks'][0]['rows'][0][3] = 4.75
            if change == 'filter_metadata': value['filtered_info']['filter_active'] = False
            if change == 'filter_rows': value['filtered_rows']['columns'][0]['values'][0] = 1
            with self.subTest(change=change): self.assertTrue(checker.validate(value))
        self.assertTrue(checker.validate({}))


if __name__ == '__main__':
    unittest.main()
