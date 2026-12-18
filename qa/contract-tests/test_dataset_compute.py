import copy
import unittest

import check_dataset_compute as checker
from test_dataset_split import fixture as base_fixture


def fixture():
    base = base_fixture(True)
    output = {}
    for name, (revision, ncols) in checker.INFO.items():
        info = copy.deepcopy(base['initial'])
        info.update(name='Compute probe', n_rows=4, n_cols=ncols, revision=revision,
                    can_undo=revision > 0, can_redo=name == 'undone_info')
        info['columns'] = [dict(copy.deepcopy(info['columns'][1]), index=i, name=colname,
                                n_missing=1 if i < 3 else 0)
                           for i, (colname, _) in enumerate(checker.EXPECTED[:ncols])]
        output[name] = info
    for name, (revision, ncols) in checker.WINDOWS.items():
        output[name] = {'dataset_id': 'fixture', 'revision': revision, 'offset': 0, 'row_count': 4,
                        'columns': [{'index': i, 'name': colname, 'values': copy.deepcopy(values),
                                     'user_missing_flags': [False]*4}
                                    for i, (colname, values) in enumerate(checker.EXPECTED[:ncols])]}
    output['invalid'] = {'code': 'E_INVALID_REQUEST', 'message_id': 'invalid', 'message_en': 'invalid',
                         'suggested_actions': [], 'details': {}, 'technical': ''}
    output['invalid_lag'] = copy.deepcopy(output['invalid'])
    output['too_large'] = copy.deepcopy(output['invalid'])
    return output


class ComputeContractTest(unittest.TestCase):
    def test_valid(self):
        self.assertEqual(checker.validate(fixture()), [])

    def test_mutations_rejected(self):
        for change in ('zscore', 'square', 'power', 'missing', 'bool', 'revision', 'error', 'atomic', 'undo', 'redo', 'lag', 'lag_error', 'lag_atomic', 'max_lag', 'limit_error', 'limit_atomic'):
            value = fixture()
            if change == 'zscore': value['computed']['columns'][1]['values'][0] = -0.5
            if change == 'square': value['computed']['columns'][2]['values'][0] = -4
            if change == 'power': value['computed']['columns'][3]['values'][0] = 64
            if change == 'missing': value['computed']['columns'][1]['values'][3] = 0
            if change == 'bool': value['computed']['columns'][1]['values'][2] = True
            if change == 'revision': value['redone_info']['revision'] = 4
            if change == 'error': value['invalid']['code'] = 'E_INTERNAL'
            if change == 'atomic': value['after_invalid_info']['n_cols'] = 5
            if change == 'undo': value['undone']['columns'][1]['values'][0] = 9
            if change == 'redo': value['redone']['columns'][3]['values'][0] = 64
            if change == 'lag': value['lagged']['columns'][4]['values'][2] = 0
            if change == 'lag_error': value['invalid_lag']['code'] = 'E_INTERNAL'
            if change == 'lag_atomic': value['after_invalid_lag_info']['revision'] = 7
            if change == 'max_lag': value['max_lag']['columns'][5]['values'][0] = 0
            if change == 'limit_error': value['too_large']['code'] = 'E_INTERNAL'
            if change == 'limit_atomic': value['after_too_large']['columns'][0]['values'][0] = 10
            with self.subTest(change=change): self.assertTrue(checker.validate(value))
        self.assertTrue(checker.validate({}))


if __name__ == '__main__':
    unittest.main()
