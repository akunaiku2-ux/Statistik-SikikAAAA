import copy
import unittest

import check_filter_group as checker
from test_dataset_split import fixture as base_fixture
from test_dataset_weight import fixture as weight_fixture


def fixture():
    base = base_fixture(True)
    value = {}
    for name, revision in (('initial', 0), ('and_info', 1), ('or_info', 2), ('after_invalid', 2), ('undone', 3), ('redone', 4)):
        info = copy.deepcopy(base['initial'])
        info.update(n_rows=6, n_cols=2, revision=revision, filter_active=name != 'initial')
        info['columns'] = [dict(info['columns'][1], index=i, name=label) for i, label in enumerate(('x', 'group'))]
        value[name] = info
    for name, revision in (('before', 0), ('invalid_rows', 2), ('after', 4)):
        value[name] = {'dataset_id':'fixture', 'revision':revision, 'offset':0, 'row_count':6,
                       'columns':[{'index':0, 'name':'x', 'values':[1,2,3,4,5,None], 'user_missing_flags':[False]*6},
                                  {'index':1, 'name':'group', 'values':['A','B','A','B',None,'A'], 'user_missing_flags':[False]*6}]}
    value['invalid'] = copy.deepcopy(base['invalid'])
    for name, n, missing, mean in (('and_poll',1,0,3), ('or_poll',4,1,3.25), ('invalid_poll',4,1,3.25), ('undone_poll',1,0,3), ('redone_poll',4,1,3.25)):
        poll = copy.deepcopy(weight_fixture()['summary'])
        block = poll['result']['blocks'][0]
        block['columns'] = [dict(block['columns'][0], key=key, label=key) for key in ('variable','n','missing','mean')]
        block['rows'] = [['x', n, missing, mean]]
        value[name] = poll
    missing = {}
    for name, revision in (('initial',1), ('or_info',2), ('and_info',3), ('after_invalid',3), ('undone',4), ('redone',5)):
        info = copy.deepcopy(base['initial'])
        info.update(n_rows=6, n_cols=3, revision=revision, filter_active=name != 'initial')
        info['columns'] = [dict(info['columns'][1], index=i, name=label, user_missing=[-99] if i == 0 else [])
                           for i, label in enumerate(('x','group','marker'))]
        missing[name] = info
    for name, revision in (('before',1), ('invalid_rows',3), ('after',5)):
        missing[name] = {'dataset_id':'fixture', 'revision':revision, 'offset':0, 'row_count':6,
                         'columns':[{'index':0,'name':'x','values':[1,None,-99,4,5,6], 'user_missing_flags':[False,False,True,False,False,False]},
                                    {'index':1,'name':'group','values':['A','A','A','B','B',None], 'user_missing_flags':[False]*6},
                                    {'index':2,'name':'marker','values':[0,1,2,3,4,5], 'user_missing_flags':[False]*6}]}
    missing['invalid'] = copy.deepcopy(base['invalid'])
    missing['invalid']['code'] = 'E_TYPE_MISMATCH'
    for name,n,mean in (('or_poll',4,2.5), ('and_poll',1,0), ('invalid_poll',1,0), ('undone_poll',4,2.5), ('redone_poll',1,0)):
        poll = copy.deepcopy(weight_fixture()['summary'])
        block = poll['result']['blocks'][0]
        block['columns'] = [dict(block['columns'][0], key=key, label=key) for key in ('variable','n','missing','mean')]
        block['rows'] = [['marker',n,0,mean]]
        missing[name] = poll
    value['missing_fixture'] = missing
    return value


class FilterGroupTest(unittest.TestCase):
    def test_valid(self):
        self.assertEqual(checker.validate(fixture()), [])

    def test_mutations_fail(self):
        for case in ('and', 'or', 'missing', 'undo', 'redo', 'invalid', 'atomic', 'invalid_mask', 'invalid_rows', 'raw', 'revision'):
            value = fixture()
            if case == 'and': value['and_poll']['result']['blocks'][0]['rows'][0][3] = 2
            if case == 'or': value['or_poll']['result']['blocks'][0]['rows'][0][3] = 4
            if case == 'missing': value['or_poll']['result']['blocks'][0]['rows'][0][2] = 0
            if case == 'undo': value['undone_poll']['result']['blocks'][0]['rows'][0][1] = 4
            if case == 'redo': value['redone_poll']['result']['blocks'][0]['rows'][0][1] = 1
            if case == 'invalid': value['invalid']['code'] = 'E_INTERNAL'
            if case == 'atomic': value['after_invalid']['revision'] = 3
            if case == 'invalid_mask': value['invalid_poll']['result']['blocks'][0]['rows'][0][1] = 1
            if case == 'invalid_rows': value['invalid_rows']['columns'][0]['values'][0] = 99
            if case == 'raw': value['after']['columns'][0]['values'][0] = 99
            if case == 'revision': value['redone']['revision'] = 5
            with self.subTest(case=case): self.assertTrue(checker.validate(value))
        for case in ('or_missing','ne_missing','invalid_code','invalid_selection','invalid_rows','metadata','undo','redo'):
            value = fixture()
            missing = value['missing_fixture']
            if case == 'or_missing': missing['or_poll']['result']['blocks'][0]['rows'][0][1] = 3
            if case == 'ne_missing': missing['and_poll']['result']['blocks'][0]['rows'][0][1] = 3
            if case == 'invalid_code': missing['invalid']['code'] = 'E_INVALID_REQUEST'
            if case == 'invalid_selection': missing['invalid_poll']['result']['blocks'][0]['rows'][0][3] = 1
            if case == 'invalid_rows': missing['invalid_rows']['columns'][0]['values'][2] = 0
            if case == 'metadata': missing['redone']['columns'][0]['user_missing'] = []
            if case == 'undo': missing['undone_poll']['result']['blocks'][0]['rows'][0][3] = 0
            if case == 'redo': missing['redone_poll']['result']['blocks'][0]['rows'][0][1] = 4
            with self.subTest(missing_case=case): self.assertTrue(checker.validate(value))
        self.assertTrue(checker.validate({}))


if __name__ == '__main__':
    unittest.main()
