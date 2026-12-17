import copy
import hashlib
import io
import sys
import tarfile
import tempfile
import unittest
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parents[2] / 'scripts'))
import verify_cargo_archive_evidence as verifier


class ArchiveEvidenceTest(unittest.TestCase):
    def setUp(self):
        self.temp = tempfile.TemporaryDirectory()
        self.addCleanup(self.temp.cleanup)
        self.root = Path(self.temp.name)
        self.cache = self.root / 'registry/cache/index'
        self.cache.mkdir(parents=True)
        self.path = self.cache / 'example-1.0.0.crate'
        self.metadata = {'workspace_root': str(self.root / 'workspace'), 'workspace_members': [], 'packages': [
            {'id': 'example-id', 'name': 'example', 'version': '1.0.0', 'license': 'MIT',
             'source': verifier.SOURCE, 'manifest_path': str(self.root / 'registry/src/example-1.0.0/Cargo.toml')}]}
        self.content = b'license bytes\n'
        self.evidence = {'schema': 'statforge.cargo-license-source-evidence.v1', 'complete_distribution_audit': False,
                         'components': [{'id': 'example-id', 'name': 'example', 'version': '1.0.0', 'declared_license': 'MIT',
                                         'files': [{'source_path': 'LICENSE', 'sha256': hashlib.sha256(self.content).hexdigest(), 'size': len(self.content)}]}]}
        self.write_archive()

    def write_archive(self, license_bytes=None, manifest=None, extra=()):
        license_bytes = self.content if license_bytes is None else license_bytes
        manifest = manifest if manifest is not None else b'[package]\nname="example"\nversion="1.0.0"\nlicense="MIT"\n'
        with tarfile.open(self.path, 'w:gz') as archive:
            for name, data in [('Cargo.toml', manifest), ('LICENSE', license_bytes), *extra]:
                info = tarfile.TarInfo('example-1.0.0/' + name)
                info.size = len(data)
                archive.addfile(info, io.BytesIO(data))
        self.lock = {'package': [{'name': 'example', 'version': '1.0.0', 'source': verifier.SOURCE,
                                 'checksum': hashlib.sha256(self.path.read_bytes()).hexdigest()}]}

    def run_check(self):
        return verifier.reconcile(self.metadata, self.lock, self.evidence, self.root)

    def test_archive_and_collected_bytes_match(self):
        result = self.run_check()
        self.assertEqual((result['archive_matched'], result['unverified']), (1, 0))
        self.assertFalse(result['complete_distribution_audit'])
        self.assertEqual(result['components'][0]['files'][0]['sha256'], hashlib.sha256(self.content).hexdigest())

    def test_missing_archive_not_claimed_as_verified(self):
        self.path.unlink()
        result = self.run_check()
        self.assertEqual(result['unverified'], 1)
        self.assertIn('absent', result['components'][0]['reason'])

    def test_checksum_content_manifest_and_duplicate_rejected(self):
        for kind in ('checksum', 'content', 'manifest', 'duplicate'):
            with self.subTest(kind=kind):
                self.write_archive()
                if kind == 'checksum': self.lock['package'][0]['checksum'] = '0' * 64
                if kind == 'content': self.write_archive(license_bytes=b'changed')
                if kind == 'manifest': self.write_archive(manifest=b'[package]\nname="example"\nversion="1.0.0"\nlicense="Apache-2.0"\n')
                if kind == 'duplicate': self.write_archive(extra=[('LICENSE', b'duplicate')])
                with self.assertRaises(ValueError): self.run_check()

    def test_untrusted_paths_and_omitted_or_duplicate_packages_rejected(self):
        original = copy.deepcopy(self.evidence)
        for path in ('../secret', '/absolute', 'a//b', 'a\\b'):
            self.evidence = copy.deepcopy(original)
            self.evidence['components'][0]['files'][0]['source_path'] = path
            with self.subTest(path=path), self.assertRaises(ValueError): self.run_check()
        self.evidence = copy.deepcopy(original)
        self.evidence['components'].append(copy.deepcopy(self.evidence['components'][0]))
        with self.assertRaises(ValueError): self.run_check()
        self.evidence = copy.deepcopy(original)
        extra = copy.deepcopy(self.metadata['packages'][0])
        extra.update(id='second-id', name='second')
        self.metadata['packages'].append(extra)
        with self.assertRaises(ValueError): self.run_check()

    def test_nonregistry_sources_are_unverified(self):
        self.metadata['packages'][0]['source'] = 'git+https://example.invalid/repo'
        self.assertEqual(self.run_check()['components'][0]['status'], 'unverified')


if __name__ == '__main__':
    unittest.main()
