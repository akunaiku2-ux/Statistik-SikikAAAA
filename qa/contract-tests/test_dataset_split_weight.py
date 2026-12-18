import copy
import math
import unittest
import check_dataset_split_weight as checker
from test_dataset_split import fixture as base_fixture


def fixture(status='executed'):
    base = base_fixture(True)
    def info(revision, split, weight):
        data = copy.deepcopy(base['initial'])
        data.update(n_rows=6, n_cols=3, revision=revision, split_cols=split, weight_col=weight,
                    can_undo=revision > 0)
        data['columns'] = [dict(data['columns'][0], index=0, name='region', n_missing=2),
                           dict(data['columns'][1], index=1, name='x'),
                           dict(data['columns'][1], index=2, name='freq')]
        return data
    def raw(revision):
        return {'dataset_id':'fixture', 'revision':revision, 'offset':0, 'row_count':6,
                'columns':[{'index':i, 'name':name, 'values':values, 'user_missing_flags':[False]*6}
                           for i,(name,values) in enumerate([('region',['A','A','B','B',None,None]),
                                ('x',[1,3,10,20,4,8]),('freq',[1,2,1,1,2,1])])]}
    output = {'status':status, 'initial':info(0, [], None), 'before':raw(0),
              'after':raw({'split_planned':0,'weight_planned':1,'executed':2}[status])}
    if status != 'split_planned': output['split'] = info(1,[0],None)
    if status != 'executed':
        output['current'] = copy.deepcopy(output['initial'] if status == 'split_planned' else output['split'])
        output['error'] = {'code':'E_METHOD_NOT_IMPLEMENTED','message_id':'planned','message_en':'planned',
                           'suggested_actions':[],'details':{},'technical':''}
        return output
    output['weighted'] = info(2,[0],2)
    output['poll'] = copy.deepcopy(base['poll'])
    metrics = ('sample_std_dev', 'min', 'median', 'max')
    for block, (n, mean, std, minimum, median, maximum) in zip(
            output['poll']['result']['blocks'],
            [(3,7/3,math.sqrt(4/3),1,3,3), (2,15,math.sqrt(50),10,15,20),
             (3,16/3,math.sqrt(16/3),4,4,8)]):
        block['columns'] = copy.deepcopy(block['columns'][:3])
        block['columns'].extend({'key': key, 'label': key, 'align': 'left', 'format': 'text', 'decimals': 0} for key in metrics)
        block['rows'] = [['x',n,mean,std,minimum,median,maximum]]
    output['repeat'] = copy.deepcopy(output['poll'])
    return output


class SplitWeightTest(unittest.TestCase):
    def test_both_planned_paths_and_executed(self):
        for status in ('split_planned', 'weight_planned', 'executed'):
            with self.subTest(status=status): self.assertEqual(checker.validate(fixture(status)), [])

    def test_planned_requires_correct_error_and_atomicity(self):
        for status in ('split_planned', 'weight_planned'):
            for mutation in ('error', 'state', 'rows'):
                value = fixture(status)
                if mutation == 'error': value['error']['code'] = 'E_INTERNAL'
                if mutation == 'state': value['current']['revision'] += 1
                if mutation == 'rows': value['after']['columns'][1]['values'][0] = 100
                with self.subTest(status=status, mutation=mutation): self.assertTrue(checker.validate(value))

    def test_grouped_values_and_determinism_are_checked(self):
        for mutation in ('mean', 'count', 'std', 'min', 'median', 'max', 'key', 'repeat', 'weight', 'row', 'duplicate', 'bool'):
            value = fixture()
            if mutation == 'mean': value['poll']['result']['blocks'][0]['rows'][0][2] = 2; value['repeat'] = copy.deepcopy(value['poll'])
            if mutation in ('std', 'min', 'median', 'max'):
                value['poll']['result']['blocks'][0]['rows'][0][{'std':3,'min':4,'median':5,'max':6}[mutation]] = 999
                value['repeat'] = copy.deepcopy(value['poll'])
            if mutation == 'count': value['poll']['result']['blocks'][1]['rows'][0][1] = 3; value['repeat'] = copy.deepcopy(value['poll'])
            if mutation == 'key': value['poll']['result']['blocks'][2]['split_group']['keys']['region'] = 'A'; value['repeat'] = copy.deepcopy(value['poll'])
            if mutation == 'repeat': value['repeat']['result']['seed'] = 4
            if mutation == 'weight': value['weighted']['weight_col'] = None
            if mutation == 'row': value['after']['columns'][2]['values'][0] = 2
            if mutation == 'bool': value['before']['columns'][1]['values'][0] = True; value['after']['columns'][1]['values'][0] = True
            if mutation == 'duplicate': value['poll']['result']['blocks'][0]['rows'].append(copy.deepcopy(value['poll']['result']['blocks'][0]['rows'][0])); value['repeat'] = copy.deepcopy(value['poll'])
            with self.subTest(mutation=mutation): self.assertTrue(checker.validate(value))
        self.assertTrue(checker.validate({}))


if __name__ == '__main__':
    unittest.main()
