import copy
import unittest
from decimal import Decimal
import check_nist_facade as nist


class NistFacadeTest(unittest.TestCase):
    def setUp(self):
        self.cert = {'B0': (Decimal('1'), Decimal('0.5')), 'B1': (Decimal('2'), Decimal('0.1'))}
        self.poll = {'state': 'succeeded', 'result': {'method_id': 'general.reg.ols', 'blocks': [
            {'type': 'table', 'id': 'ols.coefficients', 'columns': [{'key': 'term'}, {'key': 'estimate'}, {'key': 'standard_error'}],
             'rows': [['(Intercept)', 1, 0.5], ['x', 2, 0.1]]}]}}

    def test_correct_and_wrong_values(self):
        self.assertEqual(nist.compare('Norris', self.cert, self.poll)['status'], 'pass')
        self.poll['result']['blocks'][0]['rows'][1][2] = 0.11
        self.assertEqual(nist.compare('Norris', self.cert, self.poll)['status'], 'fail')

    def test_invalid_output_fails(self):
        for value in (None, True, float('nan'), float('inf')):
            poll = copy.deepcopy(self.poll)
            poll['result']['blocks'][0]['rows'][1][1] = value
            self.assertEqual(nist.compare('Norris', self.cert, poll)['status'], 'fail')
        self.poll['result']['blocks'][0]['rows'].append(['x', 2, 0.1])
        self.assertEqual(nist.compare('Norris', self.cert, self.poll)['status'], 'fail')
        self.assertEqual(nist.compare('Norris', self.cert, {'state': 'failed'})['status'], 'fail')

    def test_no_intercept_design(self):
        self.poll['result']['blocks'][0]['rows'].pop(0)
        self.assertEqual(nist.compare('NoInt1', {'B1': self.cert['B1']}, self.poll)['status'], 'pass')
        self.assertEqual(nist.compare('Norris', self.cert, self.poll)['status'], 'fail')


if __name__ == '__main__':
    unittest.main()
