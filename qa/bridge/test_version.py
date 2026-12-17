import importlib.util
import tempfile
import unittest
from pathlib import Path

spec = importlib.util.spec_from_file_location('bridge_version', Path(__file__).resolve().parents[2] / 'scripts/check_bridge_version.py')
version = importlib.util.module_from_spec(spec)
spec.loader.exec_module(version)

class VersionTest(unittest.TestCase):
    def test_requires_exact_single_version(self):
        with tempfile.TemporaryDirectory() as temp:
            lock, gen = Path(temp) / 'lock', Path(temp) / 'gen'
            gen.write_text('[dependencies]\nuniffi = {version = "=0.33.0"}\n')
            for entries, good in [('[[package]]\nname="uniffi"\nversion="0.33.0"\n', True),
                                  ('', False),
                                  ('[[package]]\nname="uniffi"\nversion="0.32.0"\n', False),
                                  ('[[package]]\nname="uniffi"\nversion="0.33.0"\n[[package]]\nname="uniffi"\nversion="0.32.0"\n', False)]:
                lock.write_text(entries)
                if good: self.assertEqual(version.verify(lock, gen), '0.33.0')
                else:
                    with self.assertRaises(ValueError): version.verify(lock, gen)
            gen.write_text('[dependencies]\nuniffi = {version = "0.33.0"}\n')
            with self.assertRaises(ValueError): version.verify(lock, gen)

if __name__ == '__main__': unittest.main()
