"""Exercise audit control flow with fake Cargo metadata, not actual dependencies."""
import json
import os
import shutil
import subprocess
import tempfile
import unittest
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]


class CargoGateTest(unittest.TestCase):
    def setUp(self):
        self.temp = tempfile.TemporaryDirectory()
        self.addCleanup(self.temp.cleanup)
        self.root = Path(self.temp.name)
        for directory in ('scripts', 'rust-core/stat-ffi', 'bin', 'out'):
            (self.root / directory).mkdir(parents=True)
        for name in ('audit_cargo_licenses.sh', 'check_cargo_licenses.py', 'annotate_failure.py'):
            shutil.copy(ROOT / 'scripts' / name, self.root / 'scripts' / name)
        (self.root / 'rust-core/Cargo.toml').touch()
        (self.root / 'rust-core/Cargo.lock').touch()
        self.metadata = self.root / 'metadata.json'
        self.cargo = self.root / 'bin/cargo'
        self.cargo.write_text('#!/bin/sh\ncase "$*" in *"metadata --locked --all-features --format-version 1"*) cat "$TEST_METADATA";; *) exit 9;; esac\n')
        self.cargo.chmod(0o755)
        self.env = os.environ.copy()
        self.env.update(PATH=str(self.root / 'bin') + os.pathsep + self.env['PATH'], TEST_METADATA=str(self.metadata))
        self.write_metadata('MIT')

    def write_metadata(self, license):
        member = {'id': 'own', 'name': 'stat-ffi', 'version': '0.1.0', 'license': 'GPL-3.0-only',
                  'manifest_path': str(self.root / 'rust-core/stat-ffi/Cargo.toml')}
        external = {'id': 'dependency', 'name': 'example', 'version': '1.0', 'license': license,
                    'manifest_path': str(self.root / 'elsewhere/Cargo.toml')}
        self.metadata.write_text(json.dumps({'workspace_root': str(self.root / 'rust-core'),
                                             'workspace_members': ['own'], 'packages': [member, external]}))

    def run_gate(self):
        return subprocess.run(['bash', str(self.root / 'scripts/audit_cargo_licenses.sh'), str(self.root / 'out')],
                              env=self.env, capture_output=True, text=True)

    def test_pass_and_evidence(self):
        result = self.run_gate()
        self.assertEqual(result.returncode, 0, result.stderr + result.stdout)
        self.assertIn('not an APK license-text or distribution audit', result.stdout)
        self.assertTrue((self.root / 'out/cargo-metadata.json').is_file())

    def test_rejects_missing_lock_and_disallowed_or_broken_metadata(self):
        self.write_metadata('GPL-3.0-only')
        self.assertNotEqual(self.run_gate().returncode, 0)
        self.metadata.write_text('{bad json')
        self.assertNotEqual(self.run_gate().returncode, 0)
        (self.root / 'rust-core/Cargo.lock').unlink()
        self.assertNotEqual(self.run_gate().returncode, 0)

    def test_cargo_failure_is_not_masked(self):
        self.cargo.write_text('#!/bin/sh\necho cargo-failed >&2\nexit 42\n')
        result = self.run_gate()
        self.assertEqual(result.returncode, 42)
        self.assertIn('cargo-failed', result.stdout)
