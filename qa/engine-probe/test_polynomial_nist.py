import unittest
import check_polynomial_nist as check
from check_longley_facade import compare


class NistPolynomialTest(unittest.TestCase):
    def test_design_reconstructs_polynomial(self):
        for name, degree, rows in [('Wampler1', 5, 21), ('Filip', 10, 82)]:
            with self.subTest(name=name):
                certified, fixture, request = check.fixture_and_request(name)
                columns = fixture['dataset']['columns']
                self.assertEqual(len(certified), degree + 1)
                self.assertEqual(len(columns['y']), rows)
                self.assertEqual(request['roles']['predictors'], [f'x{i}' for i in range(1, degree + 1)])
                for i in range(1, degree + 1):
                    self.assertEqual(columns[f'x{i}'], [x**i for x in columns['x1']])

    def test_compare_arbitrary_degree_rejects_wrong_values(self):
        certified, _, request = check.fixture_and_request('Wampler1')
        terms = ['(Intercept)'] + request['roles']['predictors']
        rows = [[term, float(certified[f'B{i}'][0]), float(certified[f'B{i}'][1])] for i, term in enumerate(terms)]
        result = {'state': 'succeeded', 'result': {'method_id': 'general.reg.ols', 'blocks': [
            {'type': 'table', 'id': 'ols.coefficients', 'columns': [{'key': k} for k in ('term', 'estimate', 'standard_error')], 'rows': rows}]}}
        self.assertEqual(compare(certified, result, terms)['status'], 'pass')
        rows[-1][1] += 0.01
        self.assertEqual(compare(certified, result, terms)['status'], 'fail')


if __name__ == '__main__':
    unittest.main()
