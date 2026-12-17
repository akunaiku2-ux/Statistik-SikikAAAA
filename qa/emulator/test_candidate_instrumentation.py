import os
import subprocess
import tempfile
import unittest
from pathlib import Path

SCRIPT = Path(__file__).resolve().parents[2] / 'scripts/run_candidate_instrumentation.sh'


class CandidateInstrumentationTest(unittest.TestCase):
    def run_mode(self, mode):
        with tempfile.TemporaryDirectory() as tmp:
            Path(tmp, 'gradlew').write_text('printf "%s\\n" "$@"\n')
            return subprocess.run(['bash', str(SCRIPT)], cwd=tmp, env={**os.environ, 'NATIVE_SMOKE': mode}, text=True, capture_output=True)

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

    def test_unknown_mode_rejected(self):
        self.assertNotEqual(self.run_mode('yes').returncode, 0)


if __name__ == '__main__':
    unittest.main()
