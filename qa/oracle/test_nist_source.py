import importlib.util
import tempfile
import unittest
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
spec = importlib.util.spec_from_file_location('nist_source', ROOT / 'tools/oracle_r/nist/compare_longley.py')
module = importlib.util.module_from_spec(spec)
spec.loader.exec_module(module)
SOURCE = ROOT / 'tools/oracle_r/nist/Longley.dat'


class NistSourceTest(unittest.TestCase):
    def test_parse_and_detect_mutation(self):
        expected = module.parse(SOURCE)
        self.assertEqual(len(expected[0]), 7)
        self.assertEqual(len(expected[1]), 16)
        with tempfile.TemporaryDirectory() as tmp:
            altered = Path(tmp) / 'Longley.dat'
            altered.write_text(SOURCE.read_text().replace('60323    83.0', '60324    83.0'))
            self.assertNotEqual(module.parse(altered), expected)

    def test_truncated_file_rejected(self):
        with tempfile.TemporaryDirectory() as tmp:
            altered = Path(tmp) / 'Longley.dat'
            altered.write_text('NIST/ITL StRD\n')
            with self.assertRaises(ValueError):
                module.parse(altered)
