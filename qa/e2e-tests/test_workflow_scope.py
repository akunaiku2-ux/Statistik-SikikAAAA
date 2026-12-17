"""The independent native smoke must build and run only the owning app module."""
import unittest
from pathlib import Path

WORKFLOW = Path(__file__).resolve().parents[2] / '.github/workflows/ci-e2e.yml'


class SmokeWorkflowScopeTest(unittest.TestCase):
    def test_app_tasks_are_explicit_and_device_evidence_is_still_required(self):
        text = WORKFLOW.read_text(encoding='utf-8')
        self.assertIn(':app:assembleDebug :app:assembleDebugAndroidTest', text)
        self.assertGreaterEqual(text.count(':app:assembleDebug :app:assembleDebugAndroidTest'), 2)
        self.assertIn('python3 scripts/check_bridge_readiness.py', text)
        self.assertIn('Native bridge or locked Rust workspace missing', text)
        self.assertIn(':app:connectedDebugAndroidTest -Pandroid.testInstrumentationRunnerArguments.class=id.statforge.platforme2e.NativeEngineSmokeTest', text)
        self.assertIn('python3 scripts/check_native_e2e_apk.py', text)
        self.assertIn('python3 scripts/verify_native_e2e.py', text)
        self.assertIn("github.event_name == 'pull_request'", text)
        self.assertIn("github.event_name != 'pull_request'", text)


if __name__ == '__main__':
    unittest.main()
