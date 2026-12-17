import importlib.util
import json
import tempfile
import unittest
from pathlib import Path

spec = importlib.util.spec_from_file_location('drift', Path(__file__).with_name('check_fixture_drift.py'))
drift = importlib.util.module_from_spec(spec)
spec.loader.exec_module(drift)


class FixtureDriftTest(unittest.TestCase):
    def test_detects_numeric_and_input_drift(self):
        fixture = {'method_id': 'm', 'profile': 'neutral', 'request': {}, 'dataset': {},
                   'tolerance': {'abs': 1e-10, 'rel': 0}, 'seed': 1, 'expected': {'value': 1.0}}
        with tempfile.TemporaryDirectory() as tmp:
            root = Path(tmp)
            for sub in ('old', 'new'):
                (root / sub / 'm').mkdir(parents=True)
                (root / sub / 'm/a.json').write_text(json.dumps(fixture))
            drift.verify(root / 'old', root / 'new')
            changed = {**fixture, 'expected': {'value': 1.001}}
            (root / 'new/m/a.json').write_text(json.dumps(changed))
            with self.assertRaises(ValueError):
                drift.verify(root / 'old', root / 'new')
            changed = {**fixture, 'dataset': {'x': [2]}}
            (root / 'new/m/a.json').write_text(json.dumps(changed))
            with self.assertRaises(ValueError):
                drift.verify(root / 'old', root / 'new')

    def test_rejects_empty_set(self):
        with tempfile.TemporaryDirectory() as tmp:
            with self.assertRaises(ValueError):
                drift.verify(Path(tmp), Path(tmp))
