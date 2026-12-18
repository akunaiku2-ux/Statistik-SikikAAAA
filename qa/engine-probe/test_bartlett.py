import importlib.util
import json
import tempfile
import unittest
from pathlib import Path

spec = importlib.util.spec_from_file_location('check_bartlett', Path(__file__).with_name('check_bartlett.py'))
module = importlib.util.module_from_spec(spec)
spec.loader.exec_module(module)
FIXTURES = Path(__file__).resolve().parents[2] / 'tools/oracle_r/fixtures/general.assumptions.bartlett'


class BartlettComparatorTest(unittest.TestCase):
    def test_selects_only_valid_explicit_fixture_names(self):
        with tempfile.TemporaryDirectory() as tmp:
            root = Path(tmp)
            (root / 'bartlett_01.json').write_text('{}')
            (root / 'bartlett_02.json').write_text('{}')
            self.assertEqual([case.name for case in module.select_cases(root, ['bartlett_02.json'])],
                             ['bartlett_02.json'])
            for requested in ([], ['../bartlett_01.json'], ['wrong_01.json'],
                              ['bartlett_01.json', 'bartlett_01.json'], ['bartlett_missing.json']):
                with self.subTest(requested=requested), self.assertRaises(ValueError):
                    module.select_cases(root, requested)

    def test_compares_the_real_result_table_against_base_r_fixture(self):
        fixture = json.loads((FIXTURES / 'bartlett_01.json').read_text())
        expected = fixture['expected']
        columns = [
            {'key': 'variable'}, {'key': 'groups'}, {'key': 'n'}, {'key': 'missing'},
            {'key': 'statistic'}, {'key': 'df'}, {'key': 'p_value'},
        ]
        row = ['value', 3, 15, 0, expected['statistic'], expected['df'], expected['p_value']]
        poll = {
            'state': 'succeeded',
            'result': {
                'method_id': fixture['method_id'],
                'options_effective': {'na_action': 'fail'},
                'blocks': [{'type': 'table', 'id': 'assumptions.bartlett',
                            'columns': columns, 'rows': [row]}],
            },
        }
        self.assertEqual(module.compare(fixture, poll)['status'], 'pass')
        poll['result']['blocks'][0]['rows'][0][4] += 1
        self.assertEqual(module.compare(fixture, poll)['status'], 'fail')


if __name__ == '__main__':
    unittest.main()
