import importlib.util
import sys
import tempfile
import unittest
import warnings
import zipfile
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parents[2] / 'scripts'))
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

    def test_gradle_candidates_use_only_audited_coordinates(self):
        coord = 'androidx.graphics:graphics-path:1.0'
        path = self.cache / 'androidx.graphics/graphics-path/1.0/cache/graphics-path-1.0.aar'
        path.parent.mkdir(parents=True)
        with zipfile.ZipFile(path, 'w') as archive:
            archive.writestr('jni/arm64-v8a/libother.so', b'other')
        report = {'scope': 'Resolved Gradle releaseRuntimeClasspath; POM declarations only',
                  'findings': [], 'complete_distribution_audit': False,
                  'components': [{'component': coord}]}
        result = module.reconcile(self.apk, self.rust, self.cache, report)
        candidates = result['gradle_cache_candidates']['candidates']['lib/arm64-v8a/libother.so']
        self.assertEqual([(c['coordinate'], c['comparison']) for c in candidates], [(coord, 'byte-identical')])
        self.assertIn('actual APK variant selection is not proven', result['gradle_cache_candidates']['scope'])
        self.assertEqual(result['gradle_cache_candidates']['candidates'][module.APK_JNA], [])
        for unsafe in ('../outside:bad:1', '..:bad:1', 'ok:..:1', 'ok:good:..'):
            report['components'] = [{'component': unsafe}]
            with self.subTest(coordinate=unsafe), self.assertRaises(ValueError):
                module.reconcile(self.apk, self.rust, self.cache, report)

    def test_rejects_duplicate_or_unverified_gradle_graph(self):
        report = {'scope': 'Resolved Gradle releaseRuntimeClasspath; POM declarations only',
                  'findings': [], 'complete_distribution_audit': False,
                  'components': [{'component': 'a:b:1'}, {'component': 'a:b:1'}]}
        with self.assertRaises(ValueError):
            module.reconcile(self.apk, self.rust, self.cache, report)
        report['components'].pop()
        report['findings'] = [{'reason': 'unknown'}]
        with self.assertRaises(ValueError):
            module.reconcile(self.apk, self.rust, self.cache, report)
