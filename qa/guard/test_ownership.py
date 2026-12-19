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

    def test_charter_prompt_memory_paths_have_role_owners(self):
        examples = {
            'agent-core/': ['docs/agents/core/MASTER_PROMPT.md', 'docs/progress/core/LEDGER.md'],
            'agent-app/': ['docs/agents/app/MASTER_PROMPT.md', 'docs/progress/app/JOURNAL.md'],
            'agent-platform/': [
                '.editorconfig', '.gitignore', 'SECURITY.md', 'PROGRESS.md',
                'docs/agents/platform/MASTER_PROMPT.md',
                'docs/progress/platform/LEDGER.md',
            ],
        }
        for owner, paths in examples.items():
            for path in paths:
                with self.subTest(owner=owner, path=path):
                    self.assertTrue(guard.allowed(path, M[owner]))
                    other_owners = [role for role, patterns in M.items()
                                    if role != owner and guard.allowed(path, patterns)]
                    self.assertEqual([], other_owners)

    def test_non_owner_cannot_change_guard(self):
        self.assertFalse(guard.allowed('.github/ownership.yml', M['agent-core/']))
        self.assertTrue(guard.allowed('.github/ownership.yml', M['agent-platform/']))

    def test_arena_requires_exactly_one_role_label(self):
        prefix, patterns, label = guard.owner_for('arena/test', ['for:core'], M)
        self.assertEqual(prefix, 'agent-core/')
        self.assertEqual(patterns, M['agent-core/'])
        self.assertEqual(label, 'for:core')
        for labels in ([], ['for:core', 'for:app'], ['unrelated']):
            with self.subTest(labels=labels), self.assertRaises(ValueError):
                guard.owner_for('arena/test', labels, M)
        self.assertEqual(guard.owner_for('human/test', [], M), (None, None, None))

    def test_label_payload_is_validated(self):
        self.assertEqual(guard.parse_labels('[{"name":"for:app"}]'), ['for:app'])
        self.assertEqual(guard.parse_labels('["for:platform"]'), ['for:platform'])
        for raw in ('{}', 'null', 'not-json', '[1]'):
            with self.subTest(raw=raw), self.assertRaises(ValueError):
                guard.parse_labels(raw)

    def test_label_environment_fallback(self):
        import os
        import sys
        from unittest import mock
        argv = ['check_ownership.py', '--branch', 'arena/test', '--base', 'HEAD', '--head', 'HEAD']
        with mock.patch.dict(os.environ, {'PR_LABELS': '[{"name":"for:platform"}]'}), \
                mock.patch.object(sys, 'argv', argv):
            self.assertEqual(guard.main(), 0)

    def test_every_tracked_path_has_exactly_one_owner(self):
        import subprocess
        paths = subprocess.check_output(['git', 'ls-files'], cwd=ROOT, text=True).splitlines()
        self.assertTrue(paths)
        problems = []
        for path in paths:
            owners = [role for role, patterns in M.items() if guard.allowed(path, patterns)]
            if len(owners) != 1:
                problems.append((path, owners))
        self.assertEqual([], problems)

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
            def check(branch, labels='[]', head=None):
                command = ['python3', str(repo / 'scripts/check_ownership.py'), '--branch', branch,
                           '--base', base, '--labels', labels]
                if head is not None:
                    command += ['--head', head]
                return subprocess.run(command, cwd=repo, capture_output=True, text=True)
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
            # Human exemption is decided before label parsing or git diff.
            self.assertEqual(check('human/test', labels='not-json', head='missing-ref').returncode, 0)

            arena_core_label = json.dumps([{'name': 'for:core'}])
            arena = check('arena/test', arena_core_label)
            self.assertEqual(arena.returncode, 1)
            self.assertIn('android-app/source', arena.stderr)
            self.assertEqual(check('arena/test', arena_core_label, head=base).returncode, 0)
            self.assertEqual(check('arena/test').returncode, 1)
            malformed = check('arena/test', labels='not-json', head='missing-ref')
            self.assertEqual(malformed.returncode, 1)
            self.assertIn('JSON array', malformed.stderr)
            self.assertNotIn('missing-ref', malformed.stderr)
            ambiguous = check('arena/test', json.dumps([{'name': 'for:core'}, {'name': 'for:app'}]))
            self.assertEqual(ambiguous.returncode, 1)
            self.assertIn('tepat satu label', ambiguous.stderr)


if __name__ == '__main__':
    unittest.main()
