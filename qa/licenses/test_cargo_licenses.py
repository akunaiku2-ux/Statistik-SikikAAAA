import importlib.util
import unittest
from pathlib import Path

spec = importlib.util.spec_from_file_location('cargo_licenses', Path(__file__).resolve().parents[2] / 'scripts/check_cargo_licenses.py')
check = importlib.util.module_from_spec(spec)
spec.loader.exec_module(check)


def package(name, license, path=None):
    return {'id': name, 'name': name, 'version': '1', 'license': license,
            'manifest_path': path or f'/registry/{name}/Cargo.toml'}


class LicensePolicyTest(unittest.TestCase):
    def test_allowed_and_disallowed_spdx(self):
        for expr in ('MIT', 'Apache-2.0 OR MIT', 'MIT AND BSD-3-Clause', 'MPL-2.0', 'Unicode-3.0'):
            self.assertTrue(check.allowed_expression(expr), expr)
        for expr in (None, '', 'GPL-3.0-only', 'LGPL-3.0-only', 'MIT AND GPL-3.0-only',
                     'MIT WITH LLVM-exception', 'LicenseRef-private', 'not-a-license', 'MIT OR'):
            self.assertFalse(check.allowed_expression(expr), expr)
        self.assertTrue(check.allowed_expression('MIT OR GPL-3.0-only'))

    def test_legacy_slash_requires_every_license_allowlisted(self):
        for expr in ('MIT/Apache-2.0', ' MIT / Apache-2.0 ', 'MIT/BSD-3-Clause/ISC'):
            self.assertTrue(check.allowed_expression(expr), expr)
        for expr in ('MIT/GPL-3.0-only', 'MIT/', '/MIT', 'MIT//Apache-2.0',
                     'MIT/(Apache-2.0 OR GPL-3.0-only)', 'MIT OR GPL-3.0-only/Apache-2.0',
                     'LicenseRef-private/MIT'):
            self.assertFalse(check.allowed_expression(expr), expr)

    def test_only_exact_project_crates_are_exempt(self):
        own = package('stat-linalg', 'GPL-3.0-only', '/repo/rust-core/stat-linalg/Cargo.toml')
        third_party = package('foreign', 'GPL-3.0-only')
        metadata = {'workspace_root': '/repo/rust-core', 'workspace_members': ['stat-linalg', 'foreign'],
                    'packages': [own, third_party, package('ok', 'MIT')]}
        self.assertEqual([f['name'] for f in check.audit(metadata)], ['foreign'])
        own['manifest_path'] = '/registry/stat-linalg/Cargo.toml'
        self.assertEqual(len(check.audit(metadata)), 2)

    def test_no_license_is_not_silently_allowed(self):
        metadata = {'workspace_root': '/repo/rust-core', 'workspace_members': ['no-license'],
                    'packages': [package('no-license', None)]}
        self.assertEqual(len(check.audit(metadata)), 1)

    def test_empty_metadata_fails_closed(self):
        with self.assertRaises(ValueError):
            check.audit({'workspace_root': '/repo/rust-core', 'workspace_members': [], 'packages': []})
