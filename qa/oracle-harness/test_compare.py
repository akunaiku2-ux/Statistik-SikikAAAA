import unittest
from compare import compare

FIXTURE = {'expected': {'value': 10.0, 'other': 0.0}, 'tolerance': {'abs': 1e-10, 'rel': 1e-10}}


class CompareTest(unittest.TestCase):
    def test_close_and_extra_fields(self):
        self.assertEqual(compare(FIXTURE, {'status': 'implemented', 'values': {'value': 10.0 + 1e-10, 'other': 0, 'future': 1}})['status'], 'pass')

    def test_wrong_value_fails(self):
        result = compare(FIXTURE, {'status': 'implemented', 'values': {'value': 11, 'other': 0}})
        self.assertEqual(result['status'], 'fail')
        self.assertEqual(result['differences'][0]['key'], 'value')

    def test_missing_nan_and_bool_never_pass(self):
        for value in (None, float('nan'), float('inf'), True):
            self.assertEqual(compare(FIXTURE, {'status': 'implemented', 'values': {'value': value, 'other': 0}})['status'], 'fail')

    def test_empty_expected_fails_closed(self):
        with self.assertRaises(ValueError):
            compare({'expected': {}, 'tolerance': {'abs': 1e-10, 'rel': 1e-10}}, {'status': 'implemented', 'values': {}})

    def test_planned_and_unrun_are_distinct(self):
        self.assertEqual(compare(FIXTURE, {'status': 'planned'})['status'], 'not_implemented')
        self.assertEqual(compare(FIXTURE, None)['status'], 'not_run')
        self.assertEqual(compare(FIXTURE, {})['status'], 'fail')


if __name__ == '__main__':
    unittest.main()
