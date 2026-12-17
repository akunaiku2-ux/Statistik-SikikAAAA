import sys
import tempfile
import unittest
import warnings
import zipfile
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parents[2] / 'scripts'))
import check_native_e2e_apk as checker


class NativeApkTest(unittest.TestCase):
    def test_requires_one_nonempty_x86_engine(self):
        with tempfile.TemporaryDirectory() as tmp:
            apk = Path(tmp) / 'test.apk'
            for entries, valid in [([], False), ([(checker.ENGINE, b'')], False),
                                   ([('lib/arm64-v8a/libstatforge.so', b'ELF')], False),
                                   ([(checker.ENGINE, b'ELF')], True),
                                   ([(checker.ENGINE, b'ELF')] * 2, False)]:
                with warnings.catch_warnings():
                    warnings.simplefilter('ignore', UserWarning)
                    with zipfile.ZipFile(apk, 'w') as archive:
                        for name, data in entries:
                            archive.writestr(name, data)
                with self.subTest(entries=entries):
                    if valid:
                        checker.check(apk)
                    else:
                        with self.assertRaises(ValueError):
                            checker.check(apk)
