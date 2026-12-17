import contextlib
import importlib.util
import io
import unittest
from pathlib import Path
spec = importlib.util.spec_from_file_location('rustcheck', Path(__file__).resolve().parents[2] / 'scripts/summarize_rust_check.py')
rustcheck = importlib.util.module_from_spec(spec)
spec.loader.exec_module(rustcheck)

class RustCheckSummaryTest(unittest.TestCase):
    def test_prioritizes_clippy_error(self):
        text = rustcheck.extract('checking crate\nerror: this is wrong\n --> src/lib.rs:3\n more details')
        self.assertIn('error: this is wrong', text)
        self.assertIn('src/lib.rs:3', text)
        self.assertNotIn('checking crate', text)
    def test_three_annotation_limit(self):
        with contextlib.redirect_stdout(io.StringIO()) as out:
            rustcheck.annotations('error: ' + 'x%' * 3000, 'clippy')
        self.assertLessEqual(len(out.getvalue().splitlines()), 3)
        self.assertIn('%25', out.getvalue())

if __name__ == '__main__': unittest.main()
