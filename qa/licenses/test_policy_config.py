import importlib.util
import tomllib
import unittest
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
spec = importlib.util.spec_from_file_location('cargo_licenses', ROOT / 'scripts/check_cargo_licenses.py')
module = importlib.util.module_from_spec(spec)
spec.loader.exec_module(module)


class DenyPolicyConfigTest(unittest.TestCase):
    def test_allowlist_and_project_exceptions_match_metadata_guard(self):
        policy = tomllib.loads((ROOT / 'deny.toml').read_text())['licenses']
        self.assertEqual(set(policy['allow']), module.ALLOWED)
        exceptions = policy['exceptions']
        self.assertEqual({item['crate'] for item in exceptions}, module.OWN_NAMES)
        self.assertEqual(len(exceptions), len(module.OWN_NAMES))
        for item in exceptions:
            self.assertEqual(set(item['allow']), {'GPL-3.0-only', 'GPL-3.0-or-later'})
