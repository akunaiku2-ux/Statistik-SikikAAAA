import hashlib
import importlib.util
import json
import tempfile
import unittest
from pathlib import Path

spec = importlib.util.spec_from_file_location('finalize_evidence', Path(__file__).resolve().parents[2] / 'scripts/finalize_release_evidence.py')
finalizer = importlib.util.module_from_spec(spec)
spec.loader.exec_module(finalizer)


class FinalizeEvidenceTest(unittest.TestCase):
    def setUp(self):
        self.temp = tempfile.TemporaryDirectory()
        self.addCleanup(self.temp.cleanup)
        self.root = Path(self.temp.name)
        self.apk = self.root / 'statforge-arm64-debug-signed.apk'
        self.apk.write_bytes(b'test APK bytes')
        self.inventory = self.root / 'APK_CONTENT_INVENTORY.json'
        self.inventory.write_text(json.dumps({'schema': 'statforge.apk-inventory.v1', 'apk_sha256': hashlib.sha256(self.apk.read_bytes()).hexdigest()}))
        (self.root / 'RELEASE_NOTES.md').write_text('Debug only')
        self.draft = self.root / 'THIRD_PARTY_LICENSES.DRAFT.md'
        self.draft.write_text('NOT APPROVED FOR DISTRIBUTION')

    def test_manifest_binds_apk_inventory_notes_and_draft(self):
        hashes = finalizer.finalize(self.root, True)
        expected = ''.join(f'{digest}  {name}\n' for name, digest in sorted(hashes.items()))
        self.assertEqual((self.root / 'SHA256SUMS').read_text(), expected)
        self.assertEqual(len(hashes), 4)
        self.assertEqual(finalizer.finalize(self.root, True), hashes)

    def test_tampered_missing_and_ambiguous_evidence_rejected(self):
        self.apk.write_bytes(b'modified')
        with self.assertRaises(ValueError): finalizer.finalize(self.root, True)
        self.apk.write_bytes(b'test APK bytes')
        self.draft.unlink()
        with self.assertRaises(ValueError): finalizer.finalize(self.root, True)
        self.assertEqual(len(finalizer.finalize(self.root)), 3)
        (self.root / 'other.apk').write_bytes(b'other')
        with self.assertRaises(ValueError): finalizer.finalize(self.root)

    def test_native_report_is_required_bound_and_checksummed(self):
        report = self.root / 'APK_NATIVE_EVIDENCE.json'
        with self.assertRaises(ValueError):
            finalizer.finalize(self.root, True, True)
        native = {'schema': 'statforge.apk-native-evidence.v1',
                  'apk_sha256': hashlib.sha256(self.apk.read_bytes()).hexdigest(),
                  'complete_distribution_audit': False}
        report.write_text(json.dumps(native))
        hashes = finalizer.finalize(self.root, True, True)
        self.assertEqual(hashes[report.name], hashlib.sha256(report.read_bytes()).hexdigest())
        for key, value in [('apk_sha256', 'wrong'), ('schema', 'other'), ('complete_distribution_audit', True)]:
            with self.subTest(key=key):
                report.write_text(json.dumps({**native, key: value}))
                with self.assertRaises(ValueError):
                    finalizer.finalize(self.root, True, True)
        report.unlink()
        report.symlink_to(self.apk)
        with self.assertRaises(ValueError):
            finalizer.finalize(self.root, True, True)

    def test_archive_evidence_scope_and_input_hashes(self):
        path = self.root / 'CARGO_ARCHIVE_EVIDENCE.json'
        with self.assertRaises(ValueError): finalizer.finalize(self.root, require_cargo_archive=True)
        report = {'schema': 'statforge.cargo-archive-evidence.v1', 'complete_distribution_audit': False,
                  'inputs_sha256': {'metadata': 'a' * 64, 'lock': 'b' * 64, 'source_evidence': 'c' * 64}}
        path.write_text(json.dumps(report))
        result = finalizer.finalize(self.root, require_cargo_archive=True)
        self.assertEqual(result[path.name], hashlib.sha256(path.read_bytes()).hexdigest())
        for update in ({'schema': 'other'}, {'complete_distribution_audit': True}, {'inputs_sha256': {'lock': 'b' * 64}}):
            path.write_text(json.dumps({**report, **update}))
            with self.assertRaises(ValueError): finalizer.finalize(self.root, require_cargo_archive=True)
        path.unlink()
        path.symlink_to(self.apk)
        with self.assertRaises(ValueError): finalizer.finalize(self.root, require_cargo_archive=True)

    def test_warning_and_symlink_rejected(self):
        self.draft.write_text('approved')
        with self.assertRaises(ValueError): finalizer.finalize(self.root, True)
        self.draft.unlink()
        self.draft.symlink_to(self.apk)
        with self.assertRaises(ValueError): finalizer.finalize(self.root, True)
        self.draft.unlink()
        (self.root / 'SHA256SUMS').symlink_to(self.apk)
        with self.assertRaises(ValueError): finalizer.finalize(self.root)


if __name__ == '__main__':
    unittest.main()
