import copy
import sys
import unittest
from pathlib import Path
sys.path.insert(0, str(Path(__file__).parent))
import check_ols_edges as edge


def sample_poll():
    def table(identity, columns, rows):
        return {'type': 'table', 'id': identity, 'columns': [{'key': c} for c in columns], 'rows': rows}
    return {'state': 'succeeded', 'result': {'method_id': 'general.reg.ols',
        'blocks': [table('ols.coefficients', ['term', 'estimate', 'standard_error'], [['(Intercept)', 1, 0], ['x', 2, 0]]),
                   table('ols.fit', ['statistic', 'value'], [['Residual degrees of freedom', 2], ['R squared', 1]])],
        'warnings': [{'code': 'W_LISTWISE_DELETION'}]}}


class OlsEdgeTest(unittest.TestCase):
    def test_valid(self):
        self.assertEqual(edge.validate(edge.CASES['listwise-deletion'], sample_poll()), [])
        self.assertEqual(edge.validate(edge.CASES['singular'], {'state': 'failed', 'error': {'code': 'E_SINGULAR_MATRIX'}}), [])

    def test_bad_values_warning_and_panic_rejected(self):
        for change in ('value', 'warning', 'panic', 'duplicated'):
            poll = sample_poll()
            if change == 'value': poll['result']['blocks'][0]['rows'][1][1] = 3
            if change == 'warning': poll['result']['warnings'] = []
            if change == 'panic': poll['diagnostic'] = 'panicked at leak'
            if change == 'duplicated': poll['result']['blocks'].append(copy.deepcopy(poll['result']['blocks'][0]))
            with self.subTest(change=change): self.assertTrue(edge.validate(edge.CASES['listwise-deletion'], poll))

    def test_wrong_error_or_partial_result_rejected(self):
        for poll in ({'state': 'failed', 'error': {'code': 'E_INTERNAL'}},
                     {'state': 'failed', 'error': {'code': 'E_NOT_ENOUGH_OBS'}, 'result': {}},
                     {'state': 'succeeded'}):
            self.assertTrue(edge.validate(edge.CASES['too-few'], poll))


if __name__ == '__main__': unittest.main()
