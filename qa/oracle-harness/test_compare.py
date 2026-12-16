import json
import tempfile
import unittest
from pathlib import Path
from compare import compare, markdown, report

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

    def test_invalid_or_overflowing_tolerance_never_passes(self):
        response = {'status': 'implemented', 'values': {'value': 10, 'other': 0}}
        for tolerance in ({'abs': float('nan'), 'rel': 0}, {'abs': float('inf'), 'rel': 0},
                          {'abs': -1, 'rel': 0}, {'abs': True, 'rel': 0}, {'abs': 10**500, 'rel': 0}, {'abs': 0}):
            with self.subTest(tolerance=tolerance), self.assertRaises(ValueError):
                compare({**FIXTURE, 'tolerance': tolerance}, response)
        with self.assertRaises(ValueError):
            compare({'expected': {'x': 1e308}, 'tolerance': {'abs': 1, 'rel': 1e308}},
                    {'status': 'implemented', 'values': {'x': 0}})

    def test_invalid_fixture_is_rejected_even_for_unrun_or_planned(self):
        invalid = {'expected': {}, 'tolerance': {'abs': 0, 'rel': 0}}
        for response in (None, {'status': 'planned'}):
            with self.assertRaises(ValueError):
                compare(invalid, response)

    def test_difference_overflow_is_a_serializable_failure(self):
        result = compare({'expected': {'x': 1e308}, 'tolerance': {'abs': 0, 'rel': 0}},
                         {'status': 'implemented', 'values': {'x': -1e308}})
        self.assertEqual(result['status'], 'fail')
        json.dumps(result, allow_nan=False)

    def test_method_reporting_and_inconsistent_status(self):
        with tempfile.TemporaryDirectory() as tmp:
            root = Path(tmp)
            method = root / 'general.test.method'
            method.mkdir()
            fixture = {**FIXTURE, 'method_id': 'general.test.method'}
            for name in ('one.json', 'two.json'):
                (method / name).write_text(json.dumps(fixture))
            responses = {
                'general.test.method/one.json': {'status': 'implemented', 'values': {'value': 10, 'other': 0}},
                'general.test.method/two.json': {'status': 'planned'},
            }
            result = report(root, responses)
            self.assertEqual(result['methods']['general.test.method']['status'], 'fail')
            self.assertIn('| general.test.method | fail | 1 | 0 | 1 | 0 |', markdown(result))
            responses.pop('general.test.method/two.json')
            self.assertEqual(report(root, responses)['methods']['general.test.method']['status'], 'not_run')
            responses['unknown/file.json'] = {'status': 'planned'}
            with self.assertRaises(ValueError):
                report(root, responses)

    def test_planned_and_unrun_are_distinct(self):
        self.assertEqual(compare(FIXTURE, {'status': 'planned'})['status'], 'not_implemented')
        self.assertEqual(compare(FIXTURE, None)['status'], 'not_run')
        self.assertEqual(compare(FIXTURE, {})['status'], 'fail')


if __name__ == '__main__':
    unittest.main()
