import importlib.util
import unittest
import json
import subprocess
import sys
import tempfile
from pathlib import Path
spec = importlib.util.spec_from_file_location('bootstrap_readiness', Path(__file__).with_name('check_bootstrap_readiness.py'))
bootstrap = importlib.util.module_from_spec(spec)
spec.loader.exec_module(bootstrap)

class BootstrapTest(unittest.TestCase):
    def test_statuses_are_distinct(self):
        for status in ('planned', 'implemented'):
            self.assertEqual(bootstrap.check({'methods': [{'id': bootstrap.METHOD, 'status': status}]}), status)
    def test_cli_distinguishes_unrun_and_implemented(self):
        with tempfile.TemporaryDirectory() as directory:
            path = Path(directory) / 'catalog.json'
            script = Path(__file__).with_name('check_bootstrap_readiness.py')
            for status, expected in (('planned', 0), ('implemented', 1)):
                path.write_text(json.dumps({'methods': [{'id': bootstrap.METHOD, 'status': status}]}))
                result = subprocess.run([sys.executable, str(script), str(path)], capture_output=True, text=True)
                self.assertEqual(result.returncode, expected)
                self.assertIn('NOT RUN' if status == 'planned' else 'no 5000-replicate benchmark', result.stdout + result.stderr)
    def test_absent_duplicate_and_invalid_fail(self):
        valid = {'id': bootstrap.METHOD, 'status': 'planned'}
        for value in ({}, {'methods': []}, {'methods': [valid, valid]}, {'methods': [{'id': bootstrap.METHOD, 'status': 'unknown'}]}):
            with self.assertRaises(ValueError): bootstrap.check(value)

if __name__ == '__main__': unittest.main()
