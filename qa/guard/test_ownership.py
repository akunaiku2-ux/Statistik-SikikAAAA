import importlib.util
import json
import unittest
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
spec = importlib.util.spec_from_file_location('guard', ROOT / 'scripts/check_ownership.py')
guard = importlib.util.module_from_spec(spec)
spec.loader.exec_module(guard)
M = json.loads((ROOT / '.github/ownership.yml').read_text())


class OwnershipTest(unittest.TestCase):
    def test_core(self):
        self.assertTrue(guard.allowed('rust-core/src/lib.rs', M['agent-core/']))
        self.assertFalse(guard.allowed('android-app/app/build.gradle.kts', M['agent-core/']))

    def test_bridge_is_platform_only(self):
        path = 'android-app/engine-bridge/build.gradle.kts'
        self.assertTrue(guard.allowed(path, M['agent-platform/']))
        self.assertFalse(guard.allowed(path, M['agent-app/']))
        self.assertTrue(guard.allowed('android-app/app/build.gradle.kts', M['agent-app/']))

    def test_non_owner_cannot_change_guard(self):
        self.assertFalse(guard.allowed('.github/ownership.yml', M['agent-core/']))
        self.assertTrue(guard.allowed('.github/ownership.yml', M['agent-platform/']))


if __name__ == '__main__':
    unittest.main()
