import importlib.util
import tempfile
import unittest
import warnings
import zipfile
from pathlib import Path

spec = importlib.util.spec_from_file_location('apk_abi', Path(__file__).resolve().parents[2] / 'scripts/check_apk_abi.py')
module = importlib.util.module_from_spec(spec)
spec.loader.exec_module(module)


class ApkAbiTest(unittest.TestCase):
    def create(self, root, names):
        path = root / 'test.apk'
        with zipfile.ZipFile(path, 'w') as archive:
            for name in names:
                archive.writestr(name, b'not an ELF: ABI test only')
        return path

    def test_arm64_only(self):
        with tempfile.TemporaryDirectory() as tmp:
            self.assertEqual(module.check(self.create(Path(tmp), ['lib/arm64-v8a/lib.so'])), {'arm64-v8a'})

    def test_missing_and_mixed_abis_fail(self):
        with tempfile.TemporaryDirectory() as tmp:
            root = Path(tmp)
            for names in ([], ['lib/x86_64/lib.so'], ['lib/arm64-v8a/a.so', 'lib/x86_64/b.so']):
                with self.assertRaises(ValueError):
                    module.check(self.create(root, names))

    def test_reject_empty_duplicate_and_malformed_native_entries(self):
        with tempfile.TemporaryDirectory() as tmp:
            root = Path(tmp)
            apk = root / 'test.apk'
            for name, data in [('lib/arm64-v8a/libstatforge.so', b''),
                               ('lib/arm64-v8a/extra/hidden.so', b'x'),
                               ('lib/../libbad.so', b'x'),
                               ('lib/arm64-v8a/evil\\name.so', b'x')]:
                with self.subTest(name=name), zipfile.ZipFile(apk, 'w') as archive:
                    archive.writestr(name, data)
                with self.assertRaises(ValueError):
                    module.check(apk, require_engine=True)
            with warnings.catch_warnings():
                warnings.simplefilter('ignore', UserWarning)
                with zipfile.ZipFile(apk, 'w') as archive:
                    archive.writestr('lib/arm64-v8a/libstatforge.so', b'x')
                    archive.writestr('lib/arm64-v8a/libstatforge.so', b'y')
            with self.assertRaises(ValueError):
                module.check(apk, require_engine=True)

    def test_canonical_r_runtime_is_rejected_not_similar_names(self):
        with tempfile.TemporaryDirectory() as tmp:
            root = Path(tmp)
            apk = self.create(root, ['lib/arm64-v8a/libstatforge.so', 'lib/arm64-v8a/libR.so'])
            with self.assertRaisesRegex(ValueError, 'forbidden canonical R runtime'):
                module.check(apk, require_engine=True)
            apk = self.create(root, ['lib/arm64-v8a/libstatforge.so', 'lib/arm64-v8a/libRextra.so'])
            self.assertEqual(module.check(apk, require_engine=True), {'arm64-v8a'})

    def test_native_engine_can_be_required(self):
        with tempfile.TemporaryDirectory() as tmp:
            root = Path(tmp)
            with self.assertRaises(ValueError):
                module.check(self.create(root, ['lib/arm64-v8a/libother.so']), require_engine=True)
            self.assertEqual(module.check(self.create(root, ['lib/arm64-v8a/libstatforge.so']), require_engine=True), {'arm64-v8a'})
