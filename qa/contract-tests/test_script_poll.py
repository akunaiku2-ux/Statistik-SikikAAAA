import importlib.util
import unittest
from pathlib import Path
spec = importlib.util.spec_from_file_location('script_poll', Path(__file__).with_name('check_script_poll.py'))
checker = importlib.util.module_from_spec(spec)
spec.loader.exec_module(checker)

class ScriptPollTest(unittest.TestCase):
    def test_array_result_is_rejected(self):
        errors = checker.validate({'state': 'succeeded', 'progress': 100, 'stage': 'complete', 'result': []})
        self.assertIn('result: expected object, got array', errors)
    def test_success_without_result_rejected(self):
        self.assertTrue(checker.validate({'state': 'succeeded', 'progress': 100, 'stage': 'complete'}))
    def test_canonical_result_accepted(self):
        result = {'contract': '1.0', 'method_id': 'script.run.stata', 'profile': 'neutral', 'seed': 0,
                  'engine_version': 'test', 'options_effective': {}, 'warnings': [], 'blocks': [], 'references': []}
        self.assertEqual(checker.validate({'state': 'succeeded', 'progress': 100, 'stage': 'complete', 'result': result}), [])
    def test_failed_is_not_pass(self):
        self.assertTrue(checker.validate({'state': 'failed', 'progress': 100, 'stage': 'failed'}))

if __name__ == '__main__': unittest.main()
