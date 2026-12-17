import copy
import unittest
from decimal import Decimal
import check_longley_facade as checker


class LongleyFacadeTest(unittest.TestCase):
    def setUp(self):
        self.certified = {f'B{i}': (Decimal(str(i)), Decimal('1')) for i in range(7)}
        rows = [['(Intercept)', 0, 1]] + [[f'x{i}', i, 1] for i in range(1, 7)]
        self.poll = {'state': 'succeeded', 'result': {'method_id': 'general.reg.ols', 'blocks': [
            {'type': 'table', 'id': 'ols.coefficients', 'columns': [{'key': k} for k in ('term', 'estimate', 'standard_error')], 'rows': rows}]}}

    def test_valid(self):
        self.assertEqual(checker.compare(self.certified, self.poll)['status'], 'pass')

    def test_wrong_data_and_missing_fields_fail(self):
        for mutation in ('estimate', 'standard_error', 'duplicate', 'missing', 'nonfinite', 'state', 'method'):
            poll = copy.deepcopy(self.poll)
            table = poll['result']['blocks'][0]
            if mutation == 'estimate': table['rows'][1][1] += 1e-4
            if mutation == 'standard_error': table['rows'][1][2] += 1e-4
            if mutation == 'duplicate': table['rows'].append(table['rows'][0])
            if mutation == 'missing': table['rows'].pop()
            if mutation == 'nonfinite': table['rows'][1][1] = float('nan')
            if mutation == 'state': poll['state'] = 'failed'
            if mutation == 'method': poll['result']['method_id'] = 'other'
            with self.subTest(mutation=mutation): self.assertEqual(checker.compare(self.certified, poll)['status'], 'fail')


if __name__ == '__main__':
    unittest.main()
