import importlib.util
import unittest
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
spec = importlib.util.spec_from_file_location('check_explore_edges', ROOT / 'qa/engine-probe/check_explore_edges.py')
edges = importlib.util.module_from_spec(spec)
spec.loader.exec_module(edges)


def successful_poll(case):
    values = {'variable': 'z', **case['expected']}
    values.setdefault('skewness', 0.5)
    values.setdefault('mean_ci95_low', 0.0)
    values.setdefault('mean_ci95_high', 10.0)
    columns = [{'key': key} for key in values]
    bins = case.get('options', {}).get('histogram_bins', 8)
    return {'state': 'succeeded', 'result': {
        'method_id': edges.REQUEST['method_id'],
        'options_effective': {'histogram_bins': bins},
        'blocks': [
            {'type': 'table', 'id': 'descriptives.explore', 'columns': columns,
             'rows': [list(values.values())]},
            {'type': 'chart', 'id': 'descriptives.explore.histogram.0',
             'series': [{'y': [case['expected']['n']]}]},
        ],
    }}


class ExploreEdgeValidationTest(unittest.TestCase):
    def test_valid_successful_boundary_shapes(self):
        for name in ('one-observation', 'constant', 'small-sample'):
            with self.subTest(name=name):
                case = edges.CASES[name]
                self.assertEqual(edges.validate(case, successful_poll(case)), [])

    def test_constant_sample_standard_errors_are_defined_by_sample_size(self):
        case = edges.CASES['constant']
        self.assertAlmostEqual(case['expected']['skewness_standard_error'], 1.01418510567422)
        self.assertAlmostEqual(case['expected']['kurtosis_standard_error'], 2.6186146828319083)
        poll = successful_poll(case)
        self.assertEqual(edges.validate(case, poll), [])
        table = poll['result']['blocks'][0]
        keys = [column['key'] for column in table['columns']]
        table['rows'][0][keys.index('skewness_standard_error')] = None
        self.assertTrue(edges.validate(case, poll))

    def test_error_contract_and_panic_leak_are_rejected(self):
        case = edges.CASES['all-missing']
        failed = {'state': 'failed', 'error': {'code': 'E_NOT_ENOUGH_OBS'}}
        self.assertEqual(edges.validate(case, failed), [])
        self.assertTrue(edges.validate(case, {**failed, 'result': {}}))
        self.assertTrue(edges.validate(case, {**failed, 'error': {'code': 'E_NOT_ENOUGH_OBS', 'technical': 'panicked at test'}}))
        success = successful_poll(edges.CASES['constant'])
        success['error'] = {'code': 'E_INTERNAL'}
        self.assertTrue(edges.validate(edges.CASES['constant'], success))

    def test_extreme_number_is_a_validation_failure_not_an_exception(self):
        case = edges.CASES['constant']
        poll = successful_poll(case)
        table = poll['result']['blocks'][0]
        mean_index = [column['key'] for column in table['columns']].index('mean')
        table['rows'][0][mean_index] = 10 ** 1000
        self.assertTrue(edges.validate(case, poll))

    def test_missing_expected_column_is_rejected(self):
        case = edges.CASES['constant']
        poll = successful_poll(case)
        table = poll['result']['blocks'][0]
        index = [column['key'] for column in table['columns']].index('mean')
        table['columns'].pop(index)
        table['rows'][0].pop(index)
        self.assertTrue(edges.validate(case, poll))


if __name__ == '__main__':
    unittest.main()
