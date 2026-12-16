import importlib.util
import tempfile
import unittest
from pathlib import Path

spec = importlib.util.spec_from_file_location('validate_workflows', Path(__file__).resolve().parents[2] / 'scripts/validate_workflows.py')
module = importlib.util.module_from_spec(spec)
spec.loader.exec_module(module)


class WorkflowValidationTest(unittest.TestCase):
    def test_current_workflows(self):
        for path in (Path(__file__).resolve().parents[2] / '.github/workflows').glob('*.yml'):
            module.validate(path)

    def test_duplicate_push_and_bad_yaml_rejected(self):
        with tempfile.TemporaryDirectory() as tmp:
            path = Path(tmp) / 'ci.yml'
            path.write_text('on:\n  push:\n    branches: ["**"]\n')
            with self.assertRaises(ValueError):
                module.validate(path)
            path.write_text('on: [unterminated\n')
            with self.assertRaises(module.yaml.YAMLError):
                module.validate(path)
