import importlib.util
import unittest
from pathlib import Path

spec = importlib.util.spec_from_file_location('repository_check', Path(__file__).resolve().parents[2] / 'scripts/check_repository.py')
module = importlib.util.module_from_spec(spec)
spec.loader.exec_module(module)


class RepositoryCheckTest(unittest.TestCase):
    def test_size_and_secrets_are_detected_but_redacted(self):
        secret = b'ghp_' + b'x' * 36
        findings = module.inspect('example', secret, 8)
        self.assertEqual(len(findings), 2)
        self.assertNotIn(secret.decode(), ' '.join(findings))

    def test_clean_data(self):
        self.assertEqual(module.inspect('example', b'normal documentation', 100), [])

    def test_private_key_header(self):
        header = b'-----BEGIN ' + b'PRIVATE KEY-----'
        self.assertTrue(module.inspect('example', header, 100))
