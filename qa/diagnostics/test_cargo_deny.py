import importlib.util
import io
import contextlib
import unittest
from pathlib import Path

spec = importlib.util.spec_from_file_location('deny_summary', Path(__file__).resolve().parents[2] / 'scripts/summarize_cargo_deny.py')
summary = importlib.util.module_from_spec(spec)
spec.loader.exec_module(summary)

class CargoDenyErrorTest(unittest.TestCase):
    def test_selects_error_and_context(self):
        log = 'INFO starting\nerror[unlicensed]: license was not found\n  ┌─ crate v1\n  │ missing license\nINFO done'
        self.assertIn('error[unlicensed]', summary.extract(log))
        self.assertIn('crate v1', summary.extract(log))
        self.assertNotIn('INFO starting', summary.extract(log))
    def test_fallback_and_bounded(self):
        self.assertIn('ending', summary.extract('log\nending'))
        with contextlib.redirect_stdout(io.StringIO()) as out:
            summary.annotations('error: ' + 'x%' * 6000)
        self.assertLessEqual(len(out.getvalue().splitlines()), 8)
        self.assertIn('%25', out.getvalue())

if __name__ == '__main__':
    unittest.main()
