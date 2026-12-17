import hashlib
import sys
import tempfile
import unittest
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parents[2] / 'scripts'))
import render_license_draft as draft


class DraftTest(unittest.TestCase):
    def setUp(self):
        self.tmp = tempfile.TemporaryDirectory()
        self.addCleanup(self.tmp.cleanup)
        self.root = Path(self.tmp.name)
        (self.root / 'files').mkdir()
        self.source = b'License text with ``` fenced marker\n'
        self.sha = hashlib.sha256(self.source).hexdigest()
        (self.root / 'files' / f'{self.sha}.txt').write_bytes(self.source)
        self.gradle = {'scope': 'Resolved Gradle releaseRuntimeClasspath; POM declarations only',
                       'complete_distribution_audit': False, 'findings': [],
                       'components': [{'component': 'a:b:1', 'parent_depth': 0,
                                       'licenses': [{'spdx': 'MIT'}]}]}
        self.cargo = {'schema': 'statforge.cargo-license-source-evidence.v1', 'complete_distribution_audit': False,
                      'components': [{'id': 'crate 1', 'name': 'crate', 'version': '1', 'declared_license': 'MIT',
                                      'warnings': [], 'files': [{'sha256': self.sha, 'size': len(self.source),
                                                                'evidence_file': f'files/{self.sha}.txt'}]}]}

    def test_draft_contains_exact_evidence_and_strong_limitations(self):
        text = draft.build(self.gradle, self.cargo, self.root, [])
        self.assertIn('NOT APPROVED FOR DISTRIBUTION', text)
        self.assertIn(self.sha, text)
        self.assertIn(self.source.decode(), text)
        self.assertIn('````\n' + self.source.decode() + '````', text)
        self.assertIn('a:b:1', text)

    def test_supplement_is_hashed_and_explicitly_unverified(self):
        supplemental = self.root / 'upstream.txt'
        supplemental.write_text('Upstream example')
        text = draft.build(self.gradle, self.cargo, self.root, [supplemental])
        self.assertIn(hashlib.sha256(b'Upstream example').hexdigest(), text)
        self.assertIn('not verified identical to resolved artifact', text)

    def test_tampered_missing_or_unsafe_evidence_fails(self):
        (self.root / 'files' / f'{self.sha}.txt').write_bytes(b'changed')
        with self.assertRaises(ValueError):
            draft.build(self.gradle, self.cargo, self.root, [])
        (self.root / 'files' / f'{self.sha}.txt').write_bytes(self.source)
        self.cargo['components'][0]['files'][0]['evidence_file'] = '../secret'
        with self.assertRaises(ValueError):
            draft.build(self.gradle, self.cargo, self.root, [])

    def test_symlink_escape_is_rejected(self):
        file = self.root / 'files' / f'{self.sha}.txt'
        outside = self.root.parent / (self.root.name + '-outside')
        outside.write_bytes(self.source)
        self.addCleanup(outside.unlink, missing_ok=True)
        file.unlink()
        file.symlink_to(outside)
        with self.assertRaises(ValueError):
            draft.build(self.gradle, self.cargo, self.root, [])

    def test_non_text_bytes_are_not_rendered_as_license_text(self):
        source = b'\xff\x00binary'
        sha = hashlib.sha256(source).hexdigest()
        (self.root / 'files' / f'{sha}.txt').write_bytes(source)
        self.cargo['components'][0]['files'] = [{'sha256': sha, 'size': len(source), 'evidence_file': f'files/{sha}.txt'}]
        text = draft.build(self.gradle, self.cargo, self.root, [])
        self.assertIn('Non-text source omitted', text)
        self.assertIn(sha, text)

    def test_unapproved_report_and_duplicate_component_fail(self):
        self.gradle['findings'] = [{'reason': 'unknown'}]
        with self.assertRaises(ValueError):
            draft.build(self.gradle, self.cargo, self.root, [])
        self.gradle['findings'] = []
        self.cargo['components'].append(self.cargo['components'][0])
        with self.assertRaises(ValueError):
            draft.build(self.gradle, self.cargo, self.root, [])
