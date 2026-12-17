import hashlib
import json
import sys
import tempfile
import unittest
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parents[2] / 'scripts'))
import collect_cargo_license_evidence as evidence


class EvidenceTest(unittest.TestCase):
    def setUp(self):
        self.tmp = tempfile.TemporaryDirectory()
        self.addCleanup(self.tmp.cleanup)
        self.root = Path(self.tmp.name)
        self.workspace = self.root / 'workspace'
        self.workspace.mkdir()
        self.home = self.root / 'cargo'
        self.crate = self.home / 'registry/example'
        self.crate.mkdir(parents=True)
        self.own = self.workspace / 'stat-ffi'
        self.own.mkdir()
        self.data = {'workspace_root': str(self.workspace), 'workspace_members': ['own'], 'packages': [
            {'id': 'own', 'name': 'stat-ffi', 'version': '1', 'manifest_path': str(self.own / 'Cargo.toml')},
            {'id': 'external', 'name': 'example', 'version': '1', 'license': 'MIT',
             'manifest_path': str(self.crate / 'Cargo.toml')}]}
        self.output = self.root / 'evidence'

    def test_source_bytes_are_hashed_and_scope_is_explicit(self):
        text = b'Example MIT license evidence\n'
        (self.crate / 'LICENSE-MIT').write_bytes(text)
        report = evidence.collect(self.data, self.output, self.home)
        digest = hashlib.sha256(text).hexdigest()
        self.assertFalse(report['complete_distribution_audit'])
        self.assertEqual((self.output / 'files' / f'{digest}.txt').read_bytes(), text)
        self.assertEqual(report['components'][0]['files'][0]['sha256'], digest)
        self.assertEqual(json.loads((self.output / 'CARGO_LICENSE_SOURCE_EVIDENCE.json').read_text()), report)
        with self.assertRaises(FileExistsError):
            evidence.collect(self.data, self.output, self.home)

    def test_missing_and_unsafe_files_reported_not_silently_passed(self):
        outside = self.root / 'secret'
        outside.write_text('do not collect')
        (self.crate / 'LICENSE').symlink_to(outside)
        self.data['packages'][1]['license_file'] = '../outside.txt'
        report = evidence.collect(self.data, self.output, self.home)
        self.assertEqual(report['components_with_no_files'], 1)
        self.assertTrue(report['components'][0]['warnings'])
        self.assertEqual(list((self.output / 'files').iterdir()), [])

    def test_authors_is_evidence_but_not_a_complete_license(self):
        (self.crate / 'AUTHORS').write_text('Attribution, possibly license text')
        report = evidence.collect(self.data, self.output, self.home)
        component = report['components'][0]
        self.assertEqual(component['files'][0]['kind'], 'authors')
        self.assertTrue(component['warnings'])
        self.assertEqual(report['components_with_warnings'], 1)

    def test_oversized_and_absolute_license_files_are_not_collected(self):
        large = self.crate / 'LICENSE-large'
        with large.open('wb') as stream:
            stream.truncate(evidence.MAX_FILE + 1)
        outside = self.root / 'secret.txt'
        outside.write_text('private')
        self.data['packages'][1]['license_file'] = str(outside)
        report = evidence.collect(self.data, self.output, self.home)
        component = report['components'][0]
        self.assertFalse(component['files'])
        self.assertTrue(any('exceeds size' in warning for warning in component['warnings']))
        self.assertTrue(any('escapes package root' in warning for warning in component['warnings']))
        self.assertEqual(list((self.output / 'files').iterdir()), [])

    def test_policy_and_untrusted_roots_fail_closed(self):
        self.data['packages'][1]['license'] = 'GPL-3.0-only'
        with self.assertRaises(ValueError):
            evidence.collect(self.data, self.output, self.home)
        self.data['packages'][1]['license'] = 'MIT'
        self.data['packages'][1]['manifest_path'] = str(self.root / 'outside/Cargo.toml')
        report = evidence.collect(self.data, self.output, self.home)
        self.assertEqual(report['components_with_no_files'], 1)
        self.assertIn('outside approved', report['components'][0]['warnings'][0])
