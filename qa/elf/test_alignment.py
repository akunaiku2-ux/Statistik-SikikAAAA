import subprocess
import tempfile
import unittest
import zipfile
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
SCRIPT = ROOT / 'scripts/verify_elf_alignment.sh'


class ElfAlignmentTest(unittest.TestCase):
    @classmethod
    def setUpClass(cls):
        cls.temp = tempfile.TemporaryDirectory()
        cls.root = Path(cls.temp.name)
        source = cls.root / 'test.c'
        source.write_text('int example(void) { return 1; }\n')
        for size in (4096, 16384):
            subprocess.run(['gcc', '-shared', '-fPIC', f'-Wl,-z,max-page-size={size}', '-o', str(cls.root / f'{size}.so'), str(source)], check=True)

    @classmethod
    def tearDownClass(cls):
        cls.temp.cleanup()

    def check(self, path):
        return subprocess.run([str(SCRIPT), str(path)], capture_output=True, text=True)

    def test_elf_good_and_bad(self):
        self.assertEqual(self.check(self.root / '16384.so').returncode, 0)
        self.assertNotEqual(self.check(self.root / '4096.so').returncode, 0)

    def test_apk_checks_every_library_and_requires_one(self):
        apk = self.root / 'test.apk'
        with zipfile.ZipFile(apk, 'w') as archive:
            archive.write(self.root / '16384.so', 'lib/arm64-v8a/good.so')
            archive.write(self.root / '4096.so', 'lib/arm64-v8a/bad.so')
        result = self.check(apk)
        self.assertNotEqual(result.returncode, 0)
        self.assertIn('bad.so', result.stderr)
        with zipfile.ZipFile(apk, 'w') as archive:
            archive.writestr('AndroidManifest.xml', 'fixture')
        self.assertNotEqual(self.check(apk).returncode, 0)


if __name__ == '__main__':
    unittest.main()
