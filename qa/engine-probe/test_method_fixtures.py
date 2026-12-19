import importlib.util
import json
import tempfile
import unittest
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
spec = importlib.util.spec_from_file_location('check_method_fixtures', Path(__file__).with_name('check_method_fixtures.py'))
check = importlib.util.module_from_spec(spec)
spec.loader.exec_module(check)


class MethodFixtureTest(unittest.TestCase):
    def fixture(self, relative):
        return json.loads((ROOT / relative).read_text(encoding='utf-8'))

    def test_frequency_fixture_compares_categories_and_counts(self):
        fixture = self.fixture('tools/oracle_r/fixtures/general.descriptives.frequencies/frequency_01.json')
        poll = {'state': 'succeeded', 'result': {'method_id': check.FREQUENCIES, 'blocks': [{
            'type': 'table', 'id': 'descriptives.frequencies.1',
            'columns': [{'key': 'value'}, {'key': 'frequency'}],
            'rows': [['high', 4], ['low', 4], ['mid', 4]],
        }]}}
        self.assertEqual(check.compare(fixture, poll, check.FREQUENCIES),
                         {'status': 'pass', 'categories': 3, 'counts': [4, 4, 4]})
        poll['result']['blocks'][0]['rows'][0][1] = 3
        self.assertEqual(check.compare(fixture, poll, check.FREQUENCIES)['status'], 'fail')

    def test_association_fixture_compares_pearson_statistic_df_and_p_value(self):
        fixture = self.fixture('tools/oracle_r/fixtures/general.crosstabs.association/association_01.json')
        poll = {'state': 'succeeded', 'result': {'method_id': check.ASSOCIATION, 'blocks': [{
            'type': 'table', 'id': 'crosstabs.association',
            'columns': [{'key': 'statistic'}, {'key': 'value'}, {'key': 'df'}, {'key': 'p_value'}],
            'rows': [['Pearson chi-square', 4.0, 2, 0.1353352832366127]],
        }]}}
        self.assertEqual(check.compare(fixture, poll, check.ASSOCIATION)['status'], 'pass')
        poll['result']['blocks'][0]['rows'][0][1] = 5.0
        self.assertEqual(check.compare(fixture, poll, check.ASSOCIATION)['status'], 'fail')

    def test_explicit_case_selection_rejects_wrong_method_and_missing_case(self):
        directory = ROOT / 'tools/oracle_r/fixtures/general.descriptives.frequencies'
        self.assertEqual([path.name for path in check.select_cases(directory, check.FREQUENCIES, ['frequency_01.json'])],
                         ['frequency_01.json'])
        for method, case in ((check.FREQUENCIES, '../frequency_01.json'),
                             (check.FREQUENCIES, 'association_01.json'),
                             (check.ASSOCIATION, 'association_missing.json')):
            with self.subTest(method=method, case=case), self.assertRaises(ValueError):
                check.select_cases(directory, method, [case])


if __name__ == '__main__':
    unittest.main()
