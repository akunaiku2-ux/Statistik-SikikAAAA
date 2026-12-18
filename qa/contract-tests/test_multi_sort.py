import copy
import unittest

import check_multi_sort as checker
from test_dataset_sort import fixture as sort_fixture
from test_dataset_weight import fixture as weight_fixture


def fixture():
    source = sort_fixture()
    out = {}
    for name, revision in (('initial',3), ('after_invalid_info',3), ('sorted_info',4), ('undo_info',5), ('redo_info',6), ('reverse_info',7)):
        info = copy.deepcopy(source['initialized'])
        info.update(n_rows=8, n_cols=4, revision=revision, filter_active=True, weight_col=3)
        info['columns'] = [dict(info['columns'][1], index=i, name=label) for i, label in enumerate(('group','score','marker','freq'))]
        out[name] = info
    for name, revision, order in (('before',3,list(range(8))), ('after_invalid',3,list(range(8))), ('sorted',4,checker.ORDER), ('undone',5,list(range(8))), ('redone',6,checker.ORDER), ('reverse',7,checker.REVERSE_ORDER)):
        columns = [('group',[checker.GROUP[i] for i in order]), ('score',[checker.SCORE[i] for i in order]),
                   ('marker',copy.deepcopy(order)), ('freq',[i+1 for i in order])]
        out[name] = {'dataset_id':'fixture','revision':revision,'offset':0,'row_count':8,
                     'columns':[{'index':i,'name':label,'values':values,
                                 'user_missing_flags':[j == 5 for j in order] if label == 'score' else [False]*8}
                                for i,(label,values) in enumerate(columns)]}
    out['invalid'] = copy.deepcopy(source['invalid'])
    for name in ('before_poll','sorted_poll','undone_poll','redone_poll','reverse_poll'):
        poll = copy.deepcopy(weight_fixture()['summary'])
        block = poll['result']['blocks'][0]
        block['columns'] = [dict(block['columns'][0],key=k,label=k) for k in ('variable','n','mean')]
        block['rows'] = [['marker',33,166/33]]
        out[name] = poll
    return out


class MultiSortTest(unittest.TestCase):
    def test_valid(self):
        self.assertEqual(checker.validate(fixture()), [])

    def test_mutations_fail(self):
        for case in ('tie', 'missing', 'flags', 'weight', 'mask', 'undo', 'redo', 'invalid', 'atomic', 'bool', 'reverse', 'reverse_mask'):
            value = fixture()
            if case == 'tie': value['sorted']['columns'][2]['values'][1:3] = [2,1]
            if case == 'missing': value['sorted']['columns'][1]['values'][3] = None
            if case == 'flags': value['sorted']['columns'][1]['user_missing_flags'][3] = False
            if case == 'weight': value['sorted']['columns'][3]['values'][0] = 1
            if case == 'mask': value['sorted_poll']['result']['blocks'][0]['rows'][0][2] = 4
            if case == 'undo': value['undone']['columns'][2]['values'][0] = 1
            if case == 'redo': value['redone_poll']['result']['blocks'][0]['rows'][0][1] = 6
            if case == 'invalid': value['invalid']['code'] = 'E_INTERNAL'
            if case == 'atomic': value['after_invalid_info']['revision'] = 4
            if case == 'reverse': value['reverse']['columns'][2]['values'][0] = 3
            if case == 'reverse_mask': value['reverse_poll']['result']['blocks'][0]['rows'][0][2] = 2
            if case == 'bool': value['before']['columns'][2]['values'][1] = True
            with self.subTest(case=case): self.assertTrue(checker.validate(value))
        self.assertTrue(checker.validate({}))


if __name__ == '__main__':
    unittest.main()
