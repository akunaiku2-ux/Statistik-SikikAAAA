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

class OwnershipIntegrationTest(unittest.TestCase):
    def test_rename_checks_both_names_and_human_branch_is_free(self):
        import shutil
        import subprocess
        import tempfile

        with tempfile.TemporaryDirectory() as tmp:
            repo = Path(tmp)
            (repo / 'scripts').mkdir()
            (repo / '.github').mkdir()
            shutil.copy(ROOT / 'scripts/check_ownership.py', repo / 'scripts')
            shutil.copy(ROOT / '.github/ownership.yml', repo / '.github')
            def git(*args):
                return subprocess.run(['git', *args], cwd=repo, check=True, stdout=subprocess.PIPE, stderr=subprocess.PIPE)
            git('init', '-q')
            git('config', 'user.name', 'Test')
            git('config', 'user.email', 'test@example.invalid')
            (repo / 'rust-core').mkdir()
            (repo / 'rust-core/source').write_text('content\n')
            git('add', '.')
            git('commit', '-qm', 'base')
            (repo / 'android-app').mkdir()
            git('mv', 'rust-core/source', 'android-app/source')
            git('commit', '-qam', 'rename')
            base = git('rev-parse', 'HEAD^').stdout.decode().strip()
            def check(branch):
                return subprocess.run(['python3', str(repo / 'scripts/check_ownership.py'), '--branch', branch, '--base', base], cwd=repo, capture_output=True, text=True)
            core = check('agent-core/test')
            self.assertEqual(core.returncode, 1)
            self.assertIn('android-app/source', core.stderr)
            app = check('agent-app/test')
            self.assertEqual(app.returncode, 1)
            self.assertIn('rust-core/source', app.stderr)
            platform = check('agent-platform/test')
            self.assertEqual(platform.returncode, 1)
            self.assertIn('rust-core/source', platform.stderr)
            self.assertEqual(check('human/test').returncode, 0)


if __name__ == '__main__':
    unittest.main()
