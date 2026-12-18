import copy
import unittest

import check_profile_export as checker
from test_dataset_export import fixture as export_fixture


def error(code):
    return {
        'code': code,
        'message_id': 'test',
        'message_en': 'test',
        'suggested_actions': [],
        'details': {},
        'technical': '',
    }


def fixture():
    info = copy.deepcopy(export_fixture()['before'])
    info.update(dataset_id='profile-v1', name='Profile probe', revision=2)
    info['columns'][0].update(name='score', n_missing=2)
    info['columns'][1].update(name='group', n_missing=2)
    value = {
        'score': copy.deepcopy(checker.EXPECTED_PROFILES['score']),
        'group': copy.deepcopy(checker.EXPECTED_PROFILES['group']),
        'before': info,
        'after': copy.deepcopy(info),
        'before_rows': copy.deepcopy(checker.EXPECTED_ROWS),
        'after_rows': copy.deepcopy(checker.EXPECTED_ROWS),
    }
    for name, code in checker.ERROR_CODES.items():
        value[name] = error(code)
    for name, exported in checker.EXPECTED_EXPORTS.items():
        value[name] = copy.deepcopy(exported)
    return value


class ProfileExportContractTest(unittest.TestCase):
    def test_valid(self):
        self.assertEqual(checker.validate(fixture()), [])

    def test_profile_export_and_error_mutations_are_rejected(self):
        changes = (
            'score_missing', 'group_unique', 'score_mean', 'bins', 'csv',
            'html', 'latex', 'invalid_column', 'unsupported', 'invalid_table',
            'after', 'before', 'after_rows', 'boolean_number', 'panic',
        )
        for change in changes:
            value = fixture()
            if change == 'score_missing':
                value['score']['missing_count'] += 1
            elif change == 'group_unique':
                value['group']['n_unique'] = 2
            elif change == 'score_mean':
                value['score']['stats']['mean'] += 1
            elif change == 'bins':
                value['score']['sparkline_bins'][0] = 0
            elif change == 'csv':
                value['csv']['content'] = value['csv']['content'].replace('Nilai, Δ', 'Nilai Delta')
            elif change == 'html':
                value['html']['content'] = value['html']['content'].replace('&lt;', '<')
            elif change == 'latex':
                value['latex_booktabs']['content'] = value['latex_booktabs']['content'].replace('\\toprule', 'toprule')
            elif change in checker.ERROR_CODES:
                value[change]['code'] = 'E_INTERNAL'
            elif change == 'after':
                value['after']['revision'] += 1
            elif change == 'before':
                value['before']['dataset_id'] = 'other'
            elif change == 'after_rows':
                value['after_rows']['columns'][0]['values'][0] = 999
            elif change == 'boolean_number':
                value['group']['n_unique'] = True
            elif change == 'panic':
                value['invalid_column']['technical'] = 'panicked at test'
            with self.subTest(change=change):
                self.assertTrue(checker.validate(value))
        self.assertTrue(checker.validate({}))

    def test_non_finite_values_are_rejected(self):
        value = fixture()
        value['score']['stats']['mean'] = float('nan')
        self.assertTrue(checker.validate(value))


if __name__ == '__main__':
    unittest.main()
