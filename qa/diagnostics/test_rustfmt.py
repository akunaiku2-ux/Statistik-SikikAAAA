import contextlib
import importlib.util
import io
import unittest
from pathlib import Path
spec = importlib.util.spec_from_file_location('rustfmt', Path(__file__).resolve().parents[2] / 'scripts/summarize_rustfmt.py')
rustfmt = importlib.util.module_from_spec(spec)
spec.loader.exec_module(rustfmt)

class RustfmtSummaryTest(unittest.TestCase):
    def test_collects_multiple_changes(self):
        value = rustfmt.extract('Diff in first.rs:1:\n x\n-foo\n+bar\nDiff in second.rs:2:\n-old\n+new')
        self.assertIn('first.rs:1', value)
        self.assertIn('second.rs:2', value)
        self.assertIn('+new', value)
    def test_bounded(self):
        with contextlib.redirect_stdout(io.StringIO()) as out:
            rustfmt.annotations('+' + 'x%' * 6000, 'fmt')
        self.assertLessEqual(len(out.getvalue().splitlines()), 8)
        self.assertIn('%25', out.getvalue())

if __name__ == '__main__': unittest.main()
