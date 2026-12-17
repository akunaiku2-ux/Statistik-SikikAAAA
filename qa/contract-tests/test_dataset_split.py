import copy
import unittest
import check_dataset_split as check


def fixture(executed):
    def col(index, name, dtype, measure):
        return {'index': index, 'name': name, 'label': '', 'dtype': dtype, 'measure': measure,
                'value_labels': {}, 'user_missing': [], 'n_missing': 3 if index == 0 else 0}
    def info(revision, split, undo=False, redo=False):
        return {'dataset_id': 'fixture', 'name': 'Split probe', 'n_rows': 9, 'n_cols': 2,
                'revision': revision, 'can_undo': undo, 'can_redo': redo, 'filter_active': False,
                'weight_col': None, 'split_cols': split,
                'columns': [col(0, 'region', 'str', 'nominal'), col(1, 'x', 'f64', 'scale')]}
    def rows(revision):
        return {'dataset_id': 'fixture', 'revision': revision, 'offset': 0, 'row_count': 9,
                'columns': [{'index': 0, 'name': 'region', 'values': ['A'] * 3 + ['B'] * 3 + [None] * 3, 'user_missing_flags': [False] * 9},
                            {'index': 1, 'name': 'x', 'values': [1,2,4,10,20,30,3,6,9], 'user_missing_flags': [False] * 9}]}
    result = {'status': 'executed' if executed else 'not_implemented', 'initial': info(0, []),
              'before': rows(0), 'after': rows(3 if executed else 0)}
    if not executed:
        result['current'] = info(0, [])
        result['error'] = {'code':'E_METHOD_NOT_IMPLEMENTED', 'message_id':'planned', 'message_en':'planned', 'suggested_actions':[], 'details':{}, 'technical':''}
        return result
    result['applied'] = info(1, [0], True)
    result['after_invalid'] = copy.deepcopy(result['applied'])
    result['invalid'] = {'code':'E_INVALID_REQUEST', 'message_id':'bad', 'message_en':'bad', 'suggested_actions':[], 'details':{}, 'technical':''}
    result['undone'] = info(2, [], False, True)
    result['redone'] = info(3, [0], True)
    columns = [{'key': key, 'label': key, 'align': 'left', 'format': 'text', 'decimals': 0} for key in ('variable', 'n', 'mean')]
    blocks = [{'type': 'table', 'id': f'split_group_{i}_descriptives.summary', 'title': 'summary',
               'split_group': {'index': i, 'keys': {'region': key}}, 'columns': columns,
               'rows': [['x', 3, mean]], 'notes': []} for i,(key,mean) in enumerate([('A',7/3),('B',20),(None,6)], 1)]
    payload = {'contract':'1.0', 'method_id':'general.descriptives.summary', 'profile':'neutral', 'seed':99,
               'engine_version':'1', 'options_effective':{}, 'warnings':[], 'blocks':blocks, 'references':[]}
    result['poll'] = {'state':'succeeded','result':payload}
    result['repeat'] = copy.deepcopy(result['poll'])
    return result


class SplitContractTest(unittest.TestCase):
    def test_planned_and_implemented(self):
        self.assertEqual(check.validate(fixture(False)), [])
        self.assertEqual(check.validate(fixture(True)), [])

    def test_planned_is_not_a_false_success(self):
        for change in ('error', 'revision', 'rows'):
            value = fixture(False)
            if change == 'error': value['error']['code'] = 'E_INTERNAL'
            if change == 'revision': value['current']['revision'] = 1
            if change == 'rows': value['after']['columns'][1]['values'][0] = 10
            with self.subTest(change=change): self.assertTrue(check.validate(value))

    def test_wrong_group_or_history_is_rejected(self):
        for change in ('mean', 'keys', 'order', 'invalid', 'revision', 'repeat', 'row'):
            value = fixture(True)
            if change == 'mean': value['poll']['result']['blocks'][0]['rows'][0][2] += 0.1; value['repeat'] = copy.deepcopy(value['poll'])
            if change == 'keys': value['poll']['result']['blocks'][0]['split_group']['keys'] = {'region': 'B'}; value['repeat'] = copy.deepcopy(value['poll'])
            if change == 'order': value['poll']['result']['blocks'].reverse(); value['repeat'] = copy.deepcopy(value['poll'])
            if change == 'invalid': value['invalid']['code'] = 'E_INTERNAL'
            if change == 'revision': value['redone']['revision'] = 2
            if change == 'repeat': value['repeat']['result']['seed'] = 12
            if change == 'row': value['after']['columns'][1]['values'][0] = 5
            with self.subTest(change=change): self.assertTrue(check.validate(value))


if __name__ == '__main__':
    unittest.main()
