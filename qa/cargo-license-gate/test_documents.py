import hashlib
import stat
import sys
import tempfile
import unittest
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
sys.path.insert(0, str(ROOT / 'scripts'))
import render_license_draft as draft


SUPPLEMENTS = (
    'jna-5.18.1-LICENSE.txt',
    'jna-5.18.1-APACHE-2.0.txt',
    'uniffi-v0.33.0-MPL-2.0.txt',
    'r-efi-v7.2.0-AUTHORS.txt',
)


class LicenseDocumentTest(unittest.TestCase):
    def setUp(self):
        self.temp = tempfile.TemporaryDirectory()
        self.addCleanup(self.temp.cleanup)
        self.root = Path(self.temp.name)
        (self.root / 'files').mkdir()
        content = b'synthetic license evidence for document validation\n'
        sha = hashlib.sha256(content).hexdigest()
        (self.root / 'files' / f'{sha}.txt').write_bytes(content)
        self.gradle = {
            'scope': 'Resolved Gradle releaseRuntimeClasspath; POM declarations only',
            'complete_distribution_audit': False,
            'findings': [],
            'components': [{'component': 'a:b:1', 'parent_depth': 0,
                            'licenses': [{'spdx': 'MIT'}]}],
        }
        self.cargo = {
            'schema': 'statforge.cargo-license-source-evidence.v1',
            'complete_distribution_audit': False,
            'components': [{'id': 'crate 1', 'name': 'crate', 'version': '1',
                            'declared_license': 'MIT', 'warnings': [],
                            'files': [{'sha256': sha, 'size': len(content),
                                       'evidence_file': f'files/{sha}.txt'}]}],
        }
        self.docs = ROOT / 'docs/licenses'

    def assert_regular_utf8_text(self, path):
        self.assertFalse(path.is_symlink(), path)
        self.assertTrue(stat.S_ISREG(path.lstat().st_mode), path)
        data = path.read_bytes()
        self.assertGreater(len(data), 0, path)
        text = data.decode('utf-8')
        self.assertNotIn('\x00', text, path)

    def test_current_documents_render_as_explicitly_unapproved_draft(self):
        for path in self.docs.iterdir():
            with self.subTest(path=path.name):
                self.assert_regular_utf8_text(path)
        supplements = [self.docs / name for name in SUPPLEMENTS]
        result = draft.build(self.gradle, self.cargo, self.root, supplements)
        self.assertIn('NOT APPROVED FOR DISTRIBUTION', result)
        self.assertIn('not verified identical to resolved artifact', result)
        for path in supplements:
            with self.subTest(supplement=path.name):
                self.assertIn(hashlib.sha256(path.read_bytes()).hexdigest(), result)

    def test_missing_supplement_fails_closed(self):
        with self.assertRaises(OSError):
            draft.build(self.gradle, self.cargo, self.root, [self.docs / 'missing-license.txt'])


if __name__ == '__main__':
    unittest.main()
