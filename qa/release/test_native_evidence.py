import importlib.util
import tempfile
import unittest
import warnings
import zipfile
from pathlib import Path

spec = importlib.util.spec_from_file_location('native_evidence', Path(__file__).resolve().parents[2] / 'scripts/reconcile_native_evidence.py')
module = importlib.util.module_from_spec(spec)
spec.loader.exec_module(module)


class NativeEvidenceTest(unittest.TestCase):
    def setUp(self):
        self.tmp = tempfile.TemporaryDirectory()
        self.addCleanup(self.tmp.cleanup)
        self.root = Path(self.tmp.name)
        self.apk = self.root / 'candidate.apk'
        self.rust = self.root / 'rust.so'
        self.cache = self.root / 'cache'
        self.aar = self.cache / module.JNA_PREFIX / 'artifact-hash/jna-5.18.1.aar'
        self.aar.parent.mkdir(parents=True)
        self.rust.write_bytes(b'rust')
        with zipfile.ZipFile(self.aar, 'w') as a:
            a.writestr('jni/arm64-v8a/libjnidispatch.so', b'jna')
        with zipfile.ZipFile(self.apk, 'w') as a:
            a.writestr(module.APK_RUST, b'rust')
            a.writestr(module.APK_JNA, b'jna')
            a.writestr('lib/arm64-v8a/libother.so', b'other')

    def test_byte_matches_are_evidence_not_license_approval(self):
        report = module.reconcile(self.apk, self.rust, self.cache)
        self.assertFalse(report['complete_distribution_audit'])
        self.assertEqual(report['comparisons'][module.APK_RUST], 'byte-identical')
        self.assertEqual(report['comparisons'][module.APK_JNA], 'byte-identical')
        self.assertEqual(len(report['apk_native_entries']), 3)
        self.assertIn('not attribution', report['scope'])

    def test_different_or_missing_sources_do_not_claim_matches(self):
        self.rust.write_bytes(b'changed')
        self.aar.unlink()
        report = module.reconcile(self.apk, self.rust, self.cache)
        self.assertEqual(report['comparisons'][module.APK_RUST], 'bytes-differ-review-needed')
        self.assertEqual(report['comparisons'][module.APK_JNA], 'reference-unavailable')

    def test_duplicate_native_entries_are_rejected(self):
        with warnings.catch_warnings():
            warnings.simplefilter('ignore', UserWarning)
            with zipfile.ZipFile(self.apk, 'a') as archive:
                archive.writestr(module.APK_RUST, b'other')
        with self.assertRaises(ValueError):
            module.reconcile(self.apk, self.rust, self.cache)

    def test_malformed_native_paths_are_rejected(self):
        for name in ('lib/../libescape.so', 'lib/arm64-v8a/deeper/file.so', 'lib/arm64-v8a/..\\evil.so'):
            with self.subTest(name=name):
                with zipfile.ZipFile(self.apk, 'w') as archive:
                    archive.writestr(name, b'not a native library')
                with self.assertRaises(ValueError):
                    module.reconcile(self.apk, self.rust, self.cache)

    def test_ambiguous_aar_does_not_select_a_version_silently(self):
        other = self.aar.parent.parent / 'other/jna-5.18.1.aar'
        other.parent.mkdir()
        with zipfile.ZipFile(other, 'w') as a:
            a.writestr('jni/arm64-v8a/libjnidispatch.so', b'different')
        report = module.reconcile(self.apk, self.rust, self.cache)
        self.assertEqual(report['comparisons'][module.APK_JNA], 'reference-unavailable')
