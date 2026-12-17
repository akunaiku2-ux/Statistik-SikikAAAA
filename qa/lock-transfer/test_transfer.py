import importlib.util
import unittest
from pathlib import Path
spec = importlib.util.spec_from_file_location('lock_evidence', Path(__file__).resolve().parents[2] / 'scripts/encode_lock_evidence.py')
module = importlib.util.module_from_spec(spec)
spec.loader.exec_module(module)

class TransferTest(unittest.TestCase):
    def test_roundtrip_and_corruption_rejection(self):
        data = b'[[package]]\nname = "uniffi"\nversion = "0.33.0"\n' * 100
        digest, chunks = module.encode(data)
        self.assertEqual(module.decode(digest, chunks), data)
        with self.assertRaises(ValueError): module.decode('0' * 64, chunks)
        with self.assertRaises(ValueError): module.decode(digest, chunks[:-1])
        with self.assertRaises(ValueError): module.encode(b'')
        with self.assertRaises(ValueError): module.encode(b'a' * (module.MAX_BYTES + 1))

if __name__ == '__main__': unittest.main()
