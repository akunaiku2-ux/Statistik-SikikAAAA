import copy
import unittest
import check_dataset_sort as checker


def fixture():
    def column(index, name):
        return {'index': index, 'name': name, 'label': '', 'dtype': 'f64', 'measure': 'scale',
                'value_labels': {}, 'user_missing': [99] if index == 0 else [], 'n_missing': 2 if index == 0 else 0}
    result = {}
    for name, (revision, undo, redo) in checker.INFO.items():
        result[name] = {'dataset_id': 'fixture', 'name': 'Sort probe', 'n_rows': 5, 'n_cols': 2,
                        'revision': revision, 'can_undo': undo, 'can_redo': redo, 'filter_active': False,
                        'weight_col': None, 'split_cols': [], 'columns': [column(0, 'x'), column(1, 'marker')]}
    for name, (revision, x, marker, flags) in checker.WINDOWS.items():
        result[name] = {'dataset_id': 'fixture', 'revision': revision, 'offset': 0, 'row_count': 5,
                        'columns': [{'index': 0, 'name': 'x', 'values': copy.deepcopy(x), 'user_missing_flags': copy.deepcopy(flags)},
                                    {'index': 1, 'name': 'marker', 'values': copy.deepcopy(marker), 'user_missing_flags': [False] * 5}]}
    result['invalid'] = {'code': 'E_INVALID_REQUEST', 'message_id': 'bad', 'message_en': 'bad',
                         'suggested_actions': [], 'details': {}, 'technical': ''}
    return result


class DatasetSortTest(unittest.TestCase):
    def test_valid(self):
        self.assertEqual(checker.validate(fixture()), [])

    def test_sort_alignment_and_missing_flags_checked(self):
        for name, index, value in [('sorted', 0, [2, 2, 1, 99, None]),
                                   ('sorted', 1, [14, 10, 13, 11, 12]),
                                   ('ascending', 0, [True, 2, 2, None, 99])]:
            with self.subTest(name=name, index=index):
                result = fixture()
                result[name]['columns'][index]['values'] = value
                self.assertTrue(checker.validate(result))
        result = fixture()
        result['sorted']['columns'][0]['user_missing_flags'][3] = True
        self.assertTrue(checker.validate(result))

    def test_error_history_and_metadata_checked(self):
        for change in ('error', 'revision', 'redo', 'metadata', 'panic'):
            result = fixture()
            if change == 'error': result['invalid']['code'] = 'E_OTHER'
            if change == 'revision': result['after_invalid']['revision'] = 2
            if change == 'redo': result['undo_info']['can_redo'] = False
            if change == 'metadata': result['sorted_info']['columns'][0]['user_missing'] = []
            if change == 'panic': result['invalid']['technical'] = 'panicked at file.rs'
            with self.subTest(change=change): self.assertTrue(checker.validate(result))
        self.assertTrue(checker.validate({}))
        self.assertTrue(checker.validate([]))


if __name__ == '__main__':
    unittest.main()
