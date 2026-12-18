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
    def test_ignores_source_variable_and_finds_compiler_error(self):
        log = ("   Compiling stat-ffi v0.1.0\n"
               "error[E0308]: mismatched types\n"
               " --> stat-ffi/src/lib.rs:3748:5\n"
               "     | fn ffi_error_code(error: &UniFfiBridgeError) -> String {\n"
               "error: could not compile `stat-ffi` (lib test) due to 1 previous error\n")
        result = rustcheck.extract(log)
        self.assertIn('error[E0308]: mismatched types', result)
        self.assertIn('stat-ffi/src/lib.rs:3748:5', result)
        self.assertNotIn('fn ffi_error_code', result)

    def test_cargo_short_and_panic(self):
        log = ('stat-data/src/lib.rs:476:10: error: use of deprecated method\n'
               "thread 'tests::foo' panicked at stat-data/src/lib.rs:42:9:\n")
        result = rustcheck.extract(log)
        self.assertIn('stat-data/src/lib.rs:476:10: error:', result)
        self.assertIn('panicked at', result)

    def test_panic_includes_bounded_assertion_values_without_unrelated_output(self):
        log = ("thread 'tests::first' panicked at src/lib.rs:42:9:\n"
               "assertion `left == right` failed: mismatch\n"
               "  left: [1, 2, 3]\n right: [3, 2, 1]\n"
               "note: run with RUST_BACKTRACE=1\nnot a diagnostic\n"
               "thread 'tests::second' panicked at src/lib.rs:50:3:\n"
               "  left: " + "x" * 1000 + "\n  right: ok\n")
        result = rustcheck.extract(log)
        self.assertIn('assertion `left == right` failed: mismatch', result)
        self.assertIn('left: [1, 2, 3]', result)
        self.assertIn('right: [3, 2, 1]', result)
        self.assertIn('right: ok', result)
        self.assertNotIn('not a diagnostic', result)
        self.assertNotIn('x' * 500, result)

    def test_ansi_escaped_diagnostics_are_detected(self):
        result = rustcheck.extract('\x1b[1;31merror[E0308]:\x1b[0m mismatched types\n --> src/lib.rs:3:2\n')
        self.assertIn('error[E0308]: mismatched types', result)
        self.assertIn('src/lib.rs:3:2', result)

    def test_three_annotation_limit(self):
        with contextlib.redirect_stdout(io.StringIO()) as out:
            rustcheck.annotations('error: ' + 'x%' * 3000, 'clippy')
        self.assertLessEqual(len(out.getvalue().splitlines()), 3)
        self.assertIn('%25', out.getvalue())

if __name__ == '__main__': unittest.main()
