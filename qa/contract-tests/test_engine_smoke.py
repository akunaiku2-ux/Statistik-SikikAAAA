import importlib.util
import unittest
from pathlib import Path
spec = importlib.util.spec_from_file_location('smoke', Path(__file__).with_name('check_engine_smoke.py'))
smoke = importlib.util.module_from_spec(spec)
spec.loader.exec_module(smoke)

class EngineSmokeTest(unittest.TestCase):
    def test_absent_data_fails_closed(self):
        self.assertEqual(len(smoke.validate({})), len(smoke.CASES))
    def test_completed_result_must_remain_available(self):
        first = {'state': 'succeeded', 'result': {'value': 1}}
        self.assertTrue(smoke.retained_result(first, {'state': 'succeeded', 'result': {'value': 1}}))
        self.assertFalse(smoke.retained_result(first, {'state': 'succeeded'}))
        self.assertFalse(smoke.retained_result(first, {'state': 'failed', 'result': {'value': 1}}))
        self.assertFalse(smoke.retained_result(first, {'state': 'succeeded', 'result': {'value': 2}}))

    def test_invalid_schema_fails(self):
        data = {name: {} for name in smoke.CASES}
        errors = smoke.validate(data)
        self.assertTrue(any('dataset_info' in e for e in errors))
        self.assertTrue(any('planned_poll' in e for e in errors))

if __name__ == '__main__': unittest.main()
