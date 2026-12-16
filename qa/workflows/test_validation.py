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

    def test_release_license_gate_precedes_signing(self):
        path = Path(__file__).resolve().parents[2] / '.github/workflows/release.yml'
        data = module.yaml.load(path.read_text(), Loader=module.yaml.BaseLoader)
        steps = data['jobs']['release']['steps']
        audit = next(i for i, step in enumerate(steps) if step.get('name') == 'Audit release runtime dependency POM licenses')
        build = next(i for i, step in enumerate(steps) if step.get('name') == 'Build and verify arm64 candidate')
        self.assertLess(audit, build)
        self.assertIn('audit_gradle_licenses.sh', steps[audit]['run'])
        self.assertNotEqual(steps[audit].get('continue-on-error'), 'true')
        self.assertNotIn('always()', steps[build].get('if', ''))
        self.assertNotIn('env', steps[audit])  # signing secrets must not reach the audit process

    def test_cross_agent_uses_immutable_pr_base_and_never_publishes_to_base(self):
        path = Path(__file__).resolve().parents[2] / '.github/workflows/ci-cross-agent.yml'
        data = module.yaml.load(path.read_text(), Loader=module.yaml.BaseLoader)
        for name in ('app-integration', 'core-integration', 'core-contract'):
            target = data['jobs'][name]['env']['TARGET_SHA']
            self.assertIn('github.event.pull_request.base.sha', target)
            self.assertIn('inputs.commit_sha', target)
        for job in data['jobs'].values():
            self.assertNotEqual(job.get('permissions', {}).get('checks'), 'write')
