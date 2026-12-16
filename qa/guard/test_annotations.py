import importlib.util
import unittest
from pathlib import Path

spec = importlib.util.spec_from_file_location('annotations', Path(__file__).resolve().parents[2] / 'scripts/annotate_failure.py')
module = importlib.util.module_from_spec(spec)
spec.loader.exec_module(module)


class AnnotationTest(unittest.TestCase):
    def test_escape_workflow_command_delimiters(self):
        self.assertEqual(module.escape('a%\r\nb'), 'a%25%0D%0Ab')
