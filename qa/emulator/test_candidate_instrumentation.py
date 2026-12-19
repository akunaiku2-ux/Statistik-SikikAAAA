import os
import subprocess
import tempfile
import unittest
from pathlib import Path

SCRIPT = Path(__file__).resolve().parents[2] / 'scripts/run_candidate_instrumentation.sh'


class CandidateInstrumentationTest(unittest.TestCase):
    def run_mode(self, mode, filter_value=''):
        with tempfile.TemporaryDirectory() as tmp:
            Path(tmp, 'gradlew').write_text('printf "%s\\n" "$@"\n')
            return subprocess.run(['bash', str(SCRIPT)], cwd=tmp,
                                  env={**os.environ, 'NATIVE_SMOKE': mode,
                                       'ANDROID_TEST_FILTER': filter_value},
                                  text=True, capture_output=True)

    def test_native_smoke_is_targeted(self):
        result = self.run_mode('true')
        self.assertEqual(result.returncode, 0)
        self.assertIn(':app:connectedDebugAndroidTest', result.stdout)
        self.assertIn('class=id.statforge.platforme2e.NativeEngineSmokeTest', result.stdout)

    def test_app_suite_not_narrowed(self):
        result = self.run_mode('false')
        self.assertEqual(result.returncode, 0)
        self.assertIn('connectedDebugAndroidTest', result.stdout)
        self.assertNotIn('InstrumentationRunnerArguments.class', result.stdout)

    def test_method_filter_targets_one_android_test(self):
        selector = 'id.statforge.app.WorkspaceUiTest#datasetImportAndExportUseTheSelectedSafDocuments'
        result = self.run_mode('false', selector)
        self.assertEqual(result.returncode, 0)
        self.assertIn(f'-Pandroid.testInstrumentationRunnerArguments.class={selector}', result.stdout)

    def test_invalid_filter_is_rejected_without_execution(self):
        for selector in ('id.example.Test;touch /tmp/pwned', 'id.example.Test#method && false', 'bad class'):
            with self.subTest(selector=selector):
                result = self.run_mode('false', selector)
                self.assertEqual(result.returncode, 2)
                self.assertIn('fully-qualified class', result.stderr)
                self.assertNotIn('connectedDebugAndroidTest', result.stdout)

    def test_filter_cannot_be_combined_with_native_smoke(self):
        result = self.run_mode('true', 'id.example.Test#method')
        self.assertEqual(result.returncode, 2)
        self.assertIn('cannot be combined', result.stderr)
        self.assertNotIn('connectedDebugAndroidTest', result.stdout)

    def test_unknown_mode_rejected(self):
        self.assertNotEqual(self.run_mode('yes').returncode, 0)


if __name__ == '__main__':
    unittest.main()
