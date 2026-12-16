import importlib.util
import io
import contextlib
import unittest
from pathlib import Path

spec = importlib.util.spec_from_file_location('summary', Path(__file__).resolve().parents[2] / 'scripts/summarize_build_error.py')
summary = importlib.util.module_from_spec(spec)
spec.loader.exec_module(summary)

class BuildErrorTest(unittest.TestCase):
    def test_aar_details_are_extracted_not_stack_trace(self):
        log = '''Gradle banner
* What went wrong:
Execution failed.
* Exception is:
stack
Caused by: java.lang.RuntimeException: 4 issues were found when checking AAR metadata:

  1. Dependency foo requires compileSdk 37.
     This project uses 36.
  2. Dependency bar needs newer AGP.

Caused by: SomeException
'''
        result = summary.extract(log)
        self.assertIn('foo requires compileSdk 37', result)
        self.assertIn('bar needs newer AGP', result)
        self.assertNotIn('SomeException', result)
    def test_fallback(self):
        self.assertEqual(summary.extract('* What went wrong:\n> Broken\n* Try:\nRun again'), '> Broken')
        self.assertEqual(summary.extract(''), 'Build failed without log output.')
    def test_annotations_bounded_and_escape(self):
        with contextlib.redirect_stdout(io.StringIO()) as output:
            summary.annotations('x%' * 6000)
        lines = output.getvalue().splitlines()
        self.assertLessEqual(len(lines), 8)
        self.assertIn('%25', lines[0])
        with contextlib.redirect_stdout(io.StringIO()) as output:
            summary.annotations('broken', 'LICENSE\n::error::injected')
        self.assertEqual(len(output.getvalue().splitlines()), 1)
        self.assertIn('LICENSE___error__injected', output.getvalue())

if __name__ == '__main__':
    unittest.main()
