import importlib.util
import tempfile
import unittest
import warnings
import zipfile
from pathlib import Path

spec = importlib.util.spec_from_file_location('apk_inventory', Path(__file__).resolve().parents[2] / 'scripts/inventory_apk.py')
mod = importlib.util.module_from_spec(spec)
spec.loader.exec_module(mod)

class InventoryTest(unittest.TestCase):
    def test_deterministic_inventory_and_native_classification(self):
        with tempfile.TemporaryDirectory() as directory:
            path = Path(directory) / 'test.apk'
            with zipfile.ZipFile(path, 'w') as archive:
                archive.writestr('lib/arm64-v8a/libengine.so', b'native')
                archive.writestr('classes.dex', b'dex')
            report = mod.inventory(path)
            self.assertEqual(report, mod.inventory(path))
            self.assertEqual([entry['path'] for entry in report['entries']], ['classes.dex', 'lib/arm64-v8a/libengine.so'])
            self.assertEqual(report['entries'][1]['kind'], 'native-library')
            self.assertEqual(len(report['apk_sha256']), 64)
            self.assertIn('not dependency attribution', report['scope'])

    def test_ambiguous_or_unsafe_entries_rejected(self):
        with tempfile.TemporaryDirectory() as directory:
            path = Path(directory) / 'test.apk'
            for paths in (['x', 'x'], ['../x'], ['/abs'], ['lib/./bad'], ['dir\\bad']):
                with warnings.catch_warnings(), zipfile.ZipFile(path, 'w') as archive:
                    warnings.simplefilter('ignore')
                    for name in paths: archive.writestr(name, b'data')
                with self.subTest(paths=paths), self.assertRaises(ValueError): mod.inventory(path)
            with zipfile.ZipFile(path, 'w'): pass
            with self.assertRaises(ValueError): mod.inventory(path)

if __name__ == '__main__': unittest.main()
