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

    def test_repository_quality_guard_is_incremental_and_pinned(self):
        root = Path(__file__).resolve().parents[2]
        path = root / '.github/workflows/ci-guard.yml'
        data = module.yaml.load(path.read_text(), Loader=module.yaml.BaseLoader)
        job = data['jobs']['repository-quality']
        self.assertEqual(job['timeout-minutes'], '15')
        steps = job['steps']
        self.assertTrue(any(step.get('uses', '').startswith('actions/setup-node@') for step in steps))
        install = next(step for step in steps if step.get('name') == 'Install pinned Node quality tools')
        self.assertIn('npm ci --prefix qa/repository-quality', install['run'])
        go_setup = next(step for step in steps if step.get('uses') == 'actions/setup-go@v6')
        self.assertEqual(go_setup['with']['go-version'], '1.27.5')
        editorconfig = next(step for step in steps if step.get('name') == 'Install pinned editorconfig-checker')
        self.assertIn('@v4.1.0', editorconfig['run'])
        runs = '\\n'.join(step.get('run', '') for step in steps)
        for command in ('check_repo_quality.py', 'typos', 'editorconfig-checker', 'markdownlint-cli2'):
            self.assertIn(command, runs)
        self.assertTrue(any(step.get('name') == 'Check spelling in changed source and configuration' for step in steps))
        spelling_report = next(step for step in steps if step.get('name') == 'Surface spelling diagnostics')
        self.assertIn("steps.typos.outcome == 'failure'", spelling_report['if'])
        self.assertIn('report.read_text', spelling_report['run'])
        link_check = next(step for step in steps if step.get('name') == 'Check links in changed Markdown files')
        self.assertTrue(link_check['uses'].startswith('lycheeverse/lychee-action@'))
        self.assertIn('steps.quality.outputs.args', link_check['with']['args'])
        report = next(step for step in steps if step.get('name') == 'Surface broken-link report')
        self.assertIn("steps.lychee.outcome == 'failure'", report['if'])
        self.assertIn('report.read_text', report['run'])
        self.assertTrue((root / 'qa/repository-quality/package-lock.json').is_file())

    def test_performance_is_not_triggered_by_pull_requests(self):
        path = Path(__file__).resolve().parents[2] / '.github/workflows/ci-performance.yml'
        data = module.yaml.load(path.read_text(), Loader=module.yaml.BaseLoader)
        self.assertNotIn('pull_request', data['on'])
        self.assertEqual(data['on']['push']['branches'], ['main'])
        validate = next(step for step in data['jobs']['performance']['steps']
                        if step.get('name') == 'Validate and identify performance revisions')
        self.assertIn('"$GITHUB_REF" != \'refs/heads/main\'', validate['run'])

    def test_rust_and_gradle_caches_are_trusted_only_on_main(self):
        root = Path(__file__).resolve().parents[2] / '.github/workflows'
        for path in root.glob('*.yml'):
            data = module.yaml.load(path.read_text(), Loader=module.yaml.BaseLoader)
            for job in (data.get('jobs') or {}).values():
                for step in job.get('steps', []):
                    action = step.get('uses', '')
                    if action.startswith('Swatinem/rust-cache@'):
                        self.assertEqual(step.get('with', {}).get('save-if'), "${{ github.ref == 'refs/heads/main' }}", path.name)
                    if action == 'gradle/actions/setup-gradle@v5' and path.name != 'release.yml':
                        self.assertEqual(step.get('with', {}).get('cache-read-only'), "${{ github.ref != 'refs/heads/main' }}", path.name)

    def test_release_job_does_not_restore_build_caches(self):
        path = Path(__file__).resolve().parents[2] / '.github/workflows/release.yml'
        data = module.yaml.load(path.read_text(), Loader=module.yaml.BaseLoader)
        steps = data['jobs']['release']['steps']
        self.assertFalse(any(step.get('uses', '').startswith('Swatinem/rust-cache@') for step in steps))
        gradle = next(step for step in steps if step.get('uses') == 'gradle/actions/setup-gradle@v5')
        self.assertEqual(gradle.get('with', {}).get('cache-disabled'), 'true')

    def test_duplicate_push_and_bad_yaml_rejected(self):
        with tempfile.TemporaryDirectory() as tmp:
            path = Path(tmp) / 'ci.yml'
            path.write_text('on:\n  push:\n    branches: ["**"]\n')
            with self.assertRaises(ValueError):
                module.validate(path)
            path.write_text('on: [unterminated\n')
            with self.assertRaises(module.yaml.YAMLError):
                module.validate(path)

    def test_developer_dispatch_workflows_are_scoped_and_read_only(self):
        root = Path(__file__).resolve().parents[2] / '.github/workflows'
        for name in ('dev-rust.yml', 'dev-oracle.yml', 'dev-android.yml'):
            data = module.yaml.load((root / name).read_text(), Loader=module.yaml.BaseLoader)
            self.assertEqual(list(data['on']), ['workflow_dispatch'], name)
            self.assertEqual(data['permissions'], {'contents': 'read'}, name)
            self.assertEqual(data['concurrency']['cancel-in-progress'], 'true', name)
            for job in data['jobs'].values():
                self.assertIn('timeout-minutes', job, name)
                self.assertTrue(any('GITHUB_STEP_SUMMARY' in step.get('run', '')
                                    for step in job['steps']), name)
        rust = module.yaml.load((root / 'dev-rust.yml').read_text(), Loader=module.yaml.BaseLoader)
        cache = next(step for step in rust['jobs']['dev-rust']['steps']
                     if step.get('uses', '').startswith('Swatinem/rust-cache@'))
        self.assertEqual(cache['with']['save-if'], "${{ github.ref == 'refs/heads/main' }}")
        oracle = module.yaml.load((root / 'dev-oracle.yml').read_text(), Loader=module.yaml.BaseLoader)
        self.assertIn('select_oracle_fixtures.py', str(oracle['jobs']['dev-oracle']['steps']))
        self.assertIn('qa/oracle-harness/Cargo.toml', str(oracle['jobs']['dev-oracle']['steps']))
        android = module.yaml.load((root / 'dev-android.yml').read_text(), Loader=module.yaml.BaseLoader)
        self.assertIn("github.ref == 'refs/heads/main'", android['jobs']['dev-android']['steps'][-1]['if'])
        self.assertIn('testDebugUnitTest', str(android['jobs']['dev-android']['steps']))

    def test_arena_ownership_receives_pr_labels(self):
        path = Path(__file__).resolve().parents[2] / '.github/workflows/ci-guard.yml'
        data = module.yaml.load(path.read_text(), Loader=module.yaml.BaseLoader)
        step = next(step for step in data['jobs']['ownership']['steps']
                    if step.get('name') == 'Check ownership using base policy')
        self.assertIn('github.event.pull_request.labels', step['env']['PR_LABELS'])
        self.assertIn('scripts/check_ownership.py', step['run'])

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
        native_audit = next(i for i, step in enumerate(steps) if step.get('name') == 'Audit locked native workspace license declarations')
        self.assertLess(native_audit, build)
        self.assertIn('audit_cargo_licenses.sh', steps[native_audit]['run'])
        self.assertIn("steps.native.outputs.enabled == 'true'", steps[native_audit]['if'])
        self.assertNotEqual(steps[native_audit].get('continue-on-error'), 'true')
        self.assertNotIn('env', steps[native_audit])
        draft = next(i for i, step in enumerate(steps) if step.get('name') == 'Generate incomplete third-party license review draft')
        attach = next(i for i, step in enumerate(steps) if step.get('name') == 'Attach incomplete license review draft to candidate')
        self.assertLess(native_audit, draft)
        self.assertLess(draft, build)
        self.assertGreater(attach, build)
        self.assertIn('THIRD_PARTY_LICENSES.DRAFT.md', steps[attach]['run'])
        self.assertNotIn('env', steps[draft])
        finalize = next(i for i, step in enumerate(steps) if step.get('name') == 'Bind candidate evidence checksums to APK inventory')
        upload = next(i for i, step in enumerate(steps) if step.get('name') == 'Upload verified candidate and notes')
        self.assertLess(attach, finalize)
        native_evidence = next(i for i, step in enumerate(steps) if step.get('name') == 'Collect candidate native byte evidence')
        self.assertLess(attach, native_evidence)
        self.assertLess(native_evidence, finalize)
        self.assertIn('reconcile_native_evidence.py', steps[native_evidence]['run'])
        self.assertIn("steps.native.outputs.enabled == 'true'", steps[native_evidence]['if'])
        self.assertIn('--require-native-evidence', steps[finalize]['run'])
        self.assertLess(finalize, upload)
        self.assertIn('--require-draft', steps[finalize]['run'])
        self.assertIn('sha256sum --check', steps[finalize]['run'])

    def test_rust_diagnostics_preserve_failure_and_run_independently(self):
        path = Path(__file__).resolve().parents[2] / '.github/workflows/ci-rust.yml'
        data = module.yaml.load(path.read_text(), Loader=module.yaml.BaseLoader)
        self.assertEqual(data['on']['push']['paths'], data['on']['pull_request']['paths'])
        self.assertIn('scripts/summarize_rust_check.py', data['on']['push']['paths'])
        steps = {step.get('name'): step for step in data['jobs']['rust']['steps']}
        for name, command in [('Run clippy', 'cargo clippy --workspace --all-targets'),
                              ('Test workspace', 'cargo test --workspace')]:
            step = steps[name]
            self.assertIn(command, step['run'])
            self.assertIn('summarize_rust_check.py', step['run'])
            self.assertIn('status=$?', step['run'])
            self.assertIn('exit "$status"', step['run'])
            self.assertNotEqual(step.get('continue-on-error'), 'true')
            self.assertIn('!cancelled()', step['if'])

    def test_cross_agent_uses_immutable_pr_base_and_never_publishes_to_base(self):
        path = Path(__file__).resolve().parents[2] / '.github/workflows/ci-cross-agent.yml'
        data = module.yaml.load(path.read_text(), Loader=module.yaml.BaseLoader)
        for name in ('app-integration', 'core-integration', 'core-contract'):
            target = data['jobs'][name]['env']['TARGET_SHA']
            self.assertIn('github.event.pull_request.base.sha', target)
            self.assertIn('inputs.commit_sha', target)
        for job in data['jobs'].values():
            self.assertNotEqual(job.get('permissions', {}).get('checks'), 'write')

    def test_cross_agent_validates_target_before_candidate_checkout(self):
        path = Path(__file__).resolve().parents[2] / '.github/workflows/ci-cross-agent.yml'
        data = module.yaml.load(path.read_text(), Loader=module.yaml.BaseLoader)
        preflight = data['jobs']['validate-target']
        self.assertIn('gh api', preflight['steps'][0]['run'])
        self.assertIn('repos/$GITHUB_REPOSITORY/commits/$TARGET_SHA', preflight['steps'][0]['run'])
        self.assertIn('GH_TOKEN', preflight['steps'][0]['env'])
        self.assertFalse(any(step.get('uses', '').startswith('actions/checkout')
                             for step in preflight['steps']))
        for name in ('app-integration', 'app-instrumentation', 'app-package-audit',
                     'app-release-flow', 'core-integration', 'core-contract',
                     'core-oracle-ols'):
            job = data['jobs'][name]
            self.assertIn('validate-target', job.get('needs', []))
            self.assertIn('needs.validate-target.result', job.get('if', ''))
            for step in job['steps']:
                self.assertNotIn('GH_TOKEN', step.get('env', {}))

    def test_app_candidate_native_smoke_is_explicit_and_verified(self):
        path = Path(__file__).resolve().parents[2] / '.github/workflows/ci-cross-agent.yml'
        data = module.yaml.load(path.read_text(), Loader=module.yaml.BaseLoader)
        option = data['on']['workflow_dispatch']['inputs']['native_smoke']
        self.assertEqual(option['type'], 'boolean')
        self.assertEqual(option['default'], 'false')
        self.assertIn('inputs.native_smoke', data['concurrency']['group'])
        job = data['jobs']['app-instrumentation']
        self.assertIn('inputs.instrumentation', job['if'])
        steps = {step.get('name'): step for step in job['steps']}
        self.assertIn('refusing to overwrite', steps['Install independent native smoke when requested']['run'])
        self.assertIn('check_native_e2e_apk.py', steps['Verify candidate APK contains emulator engine']['run'])
        self.assertIn('run_candidate_instrumentation.sh', steps['Run instrumentation on x86_64 emulator']['with']['script'])
        runner = (path.parents[2] / 'scripts/run_candidate_instrumentation.sh').read_text()
        self.assertIn('id.statforge.platforme2e.NativeEngineSmokeTest', runner)
        self.assertIn('verify_native_e2e.py', steps['Require native smoke result when requested']['run'])
        self.assertIn('inputs.native_smoke', steps['Require native smoke result when requested']['if'])
        self.assertNotIn('always()', steps['Require native smoke result when requested']['if'])

    def test_candidate_uses_independent_sort_and_script_contracts(self):
        path = Path(__file__).resolve().parents[2] / '.github/workflows/ci-cross-agent.yml'
        data = module.yaml.load(path.read_text(), Loader=module.yaml.BaseLoader)
        steps = {step.get('name'): step for step in data['jobs']['core-contract']['steps']}
        sort = steps['Check candidate host dataset sorting and history']['run']
        self.assertIn('candidate/qa/engine-probe/Cargo.toml -- dataset-sort-smoke', sort)
        self.assertIn('control/qa/contract-tests/check_dataset_sort.py', sort)
        script = steps['Check candidate host script poll and batch semantics']['run']
        for text in ('script-smoke', 'script-semantics', 'check_script_poll.py',
                     'check_script_semantics.py', 'control/qa/contract-tests/$checker', 'exit 1'):
            self.assertIn(text, script)
        for step in (steps['Check candidate host dataset sorting and history'],
                     steps['Check candidate host script poll and batch semantics']):
            self.assertNotEqual(step.get('continue-on-error'), 'true')
            self.assertNotIn('always()', step.get('if', ''))

    def test_combined_split_weight_uses_independent_checker(self):
        root = Path(__file__).resolve().parents[2] / '.github/workflows'
        for filename, job in (('ci-contract.yml', 'schema'), ('ci-cross-agent.yml', 'core-contract')):
            data = module.yaml.load((root / filename).read_text(), Loader=module.yaml.BaseLoader)
            steps = {step.get('name'): step for step in data['jobs'][job]['steps']}
            run = steps['Check combined split and frequency weight host behavior']['run']
            self.assertIn('dataset-split-weight-smoke', run)
            self.assertIn('check_dataset_split_weight.py', run)
            self.assertIn('exit 1', run)
            self.assertNotIn('check_dataset_split.py', run)
            self.assertNotIn('check_dataset_weight.py', run)

    def test_export_probe_uses_isolated_directory_and_checker(self):
        root = Path(__file__).resolve().parents[2] / '.github/workflows'
        for filename, job in (('ci-contract.yml', 'schema'), ('ci-cross-agent.yml', 'core-contract')):
            data = module.yaml.load((root / filename).read_text(), Loader=module.yaml.BaseLoader)
            steps = {step.get('name'): step for step in data['jobs'][job]['steps']}
            step = steps['Check bounded host CSV and TSV export']
            for token in ('mktemp -d', 'trap ', 'dataset-export-smoke', 'check_dataset_export.py', 'exit 1'):
                self.assertIn(token, step['run'])
            self.assertNotEqual(step.get('continue-on-error'), 'true')

    def test_profile_export_probe_uses_independent_checker(self):
        root = Path(__file__).resolve().parents[2] / '.github/workflows'
        for filename, job in (('ci-contract.yml', 'schema'), ('ci-cross-agent.yml', 'core-contract')):
            data = module.yaml.load((root / filename).read_text(), Loader=module.yaml.BaseLoader)
            steps = {step.get('name'): step for step in data['jobs'][job]['steps']}
            step_name = ('Check real column profiles and table exports'
                         if filename == 'ci-contract.yml'
                         else 'Check candidate host column profiles and table exports')
            run = steps[step_name]['run']
            self.assertIn('profile-export-smoke', run)
            self.assertIn('check_profile_export.py', run)
            self.assertIn('exit 1', run)
            self.assertNotEqual(steps[step_name].get('continue-on-error'), 'true')
            if filename == 'ci-cross-agent.yml':
                self.assertIn('candidate/qa/engine-probe/Cargo.toml', run)
                self.assertIn('control/qa/contract-tests/check_profile_export.py', run)

    def test_compute_probe_uses_independent_checker(self):
        root = Path(__file__).resolve().parents[2] / '.github/workflows'
        for filename, job in (('ci-contract.yml', 'schema'), ('ci-cross-agent.yml', 'core-contract')):
            data = module.yaml.load((root / filename).read_text(), Loader=module.yaml.BaseLoader)
            steps = {step.get('name'): step for step in data['jobs'][job]['steps']}
            step = steps['Check bounded host compute expressions and history']
            self.assertIn('dataset-compute-smoke', step['run'])
            self.assertIn('check_dataset_compute.py', step['run'])
            self.assertIn('exit 1', step['run'])
            self.assertNotEqual(step.get('continue-on-error'), 'true')

    def test_compound_filter_probe_uses_independent_checker(self):
        root = Path(__file__).resolve().parents[2] / '.github/workflows'
        for filename, job in (('ci-contract.yml', 'schema'), ('ci-cross-agent.yml', 'core-contract')):
            data = module.yaml.load((root / filename).read_text(), Loader=module.yaml.BaseLoader)
            steps = {step.get('name'): step for step in data['jobs'][job]['steps']}
            step = steps['Check bounded compound case selection']
            self.assertIn('filter-group-smoke', step['run'])
            self.assertIn('qa/contract-tests/check_filter_group.py', step['run'])
            if filename == 'ci-cross-agent.yml':
                self.assertIn('control/qa/contract-tests/check_filter_group.py', step['run'])
            self.assertIn('exit 1', step['run'])
            self.assertNotEqual(step.get('continue-on-error'), 'true')

    def test_multi_sort_probe_uses_independent_checker(self):
        root = Path(__file__).resolve().parents[2] / '.github/workflows'
        for filename, job in (('ci-contract.yml', 'schema'), ('ci-cross-agent.yml', 'core-contract')):
            data = module.yaml.load((root / filename).read_text(), Loader=module.yaml.BaseLoader)
            steps = {step.get('name'): step for step in data['jobs'][job]['steps']}
            step = steps['Check bounded multi-key sort and aligned state']
            self.assertIn('dataset-multi-sort-smoke', step['run'])
            self.assertIn('qa/contract-tests/check_multi_sort.py', step['run'])
            if filename == 'ci-cross-agent.yml':
                self.assertIn('control/qa/contract-tests/check_multi_sort.py', step['run'])
            self.assertIn('exit 1', step['run'])
            self.assertNotEqual(step.get('continue-on-error'), 'true')

    def test_weight_probe_uses_weight_checker(self):
        root = Path(__file__).resolve().parents[2] / '.github/workflows'
        for filename, job in (('ci-contract.yml','schema'), ('ci-cross-agent.yml','core-contract')):
            data = module.yaml.load((root / filename).read_text(), Loader=module.yaml.BaseLoader)
            steps = {s.get('name'):s for s in data['jobs'][job]['steps']}
            run = steps['Check frequency weight host behavior or planned nonmutation']['run']
            self.assertIn('dataset-weight-smoke', run)
            self.assertIn('check_dataset_weight.py', run)
            self.assertNotIn('check_dataset_split.py', run)

    def test_software_emulation_is_explicit_and_fails_closed(self):
        path = Path(__file__).resolve().parents[2] / '.github/workflows/ci-cross-agent.yml'
        data = module.yaml.load(path.read_text(), Loader=module.yaml.BaseLoader)
        option = data['on']['workflow_dispatch']['inputs']['software_emulation']
        self.assertEqual(option['type'], 'boolean')
        self.assertEqual(option['default'], 'false')
        steps = {step.get('name'): step for step in data['jobs']['app-instrumentation']['steps']}
        selection = steps['Configure emulator acceleration']
        self.assertIn('inputs.software_emulation', selection['env']['ALLOW_SOFTWARE'])
        self.assertIn('select_emulator_acceleration.sh', selection['run'])
        self.assertIn('exit 1', selection['run'])
        self.assertIn('inputs.software_emulation', data['concurrency']['group'])
        mode = steps['Record actual emulator acceleration mode']
        self.assertIn('steps.acceleration.outputs.mode', mode['env']['EMULATOR_MODE'])
        self.assertIn('Unknown emulator mode', mode['run'])

    def test_cross_agent_oracle_has_independent_optional_polynomial_diagnostic(self):
        path = Path(__file__).resolve().parents[2] / '.github/workflows/ci-cross-agent.yml'
        data = module.yaml.load(path.read_text(), Loader=module.yaml.BaseLoader)
        inputs = data['on']['workflow_dispatch']['inputs']
        self.assertEqual(inputs['nist_polynomial']['default'], 'false')
        self.assertEqual(inputs['nist_polynomial']['type'], 'boolean')
        job = data['jobs']['core-oracle-ols']
        self.assertIn("inputs.target == 'core'", job['if'])
        steps = {step.get('name'): step for step in job['steps']}
        for name in ('Compare multivariable OLS job against R fixtures',
                     'Compare OLS facade to selected NIST values',
                     'Compare Longley OLS facade to NIST',
                     'Diagnose polynomial OLS against NIST when requested'):
            self.assertIn('steps.oracle-probe.outcome', steps[name]['if'])
            self.assertIn('!cancelled()', steps[name]['if'])
            self.assertIn('exit 1', steps[name]['run'])
        for name in ('Compare summary job against R fixtures',
                     'Check direct CORE summary boundary behavior',
                     'Check direct CORE OLS boundary behavior',
                     'Require coverage for every implemented CORE method'):
            self.assertIn("steps.oracle-probe.outcome == 'success'", steps[name]['if'])
            self.assertIn('!cancelled()', steps[name]['if'])
        build = steps['Build real-engine oracle probe']['run']
        self.assertIn('summarize_rust_check.py', build)
        self.assertIn('Oracle comparisons NOT RUN', build)
        self.assertIn('exit 1', build)
        self.assertIn('inputs.nist_polynomial', steps['Diagnose polynomial OLS against NIST when requested']['if'])
        self.assertIn('candidate/rust-core/stat-ffi/Cargo.toml', steps['Build real-engine oracle probe']['run'])
        self.assertIn('control/qa/engine-probe', steps['Build real-engine oracle probe']['run'])
        for build in (steps['Build real-engine oracle probe'],
                      {step.get('name'): step for step in data['jobs']['core-contract']['steps']}['Probe and validate actual catalog']):
            self.assertIn('rm -rf candidate/qa/engine-probe', build['run'])
            self.assertLess(build['run'].index('rm -rf candidate/qa/engine-probe'), build['run'].index('cp -R control/qa/engine-probe'))

    def test_perf_manual_baseline_is_immutable_and_event_isolated(self):
        path = Path(__file__).resolve().parents[2] / '.github/workflows/ci-performance.yml'
        data = module.yaml.load(path.read_text(), Loader=module.yaml.BaseLoader)
        option = data['on']['workflow_dispatch']['inputs']['baseline_sha']
        self.assertEqual(option['type'], 'string')
        self.assertEqual(option['required'], 'false')
        self.assertIn('github.event_name', data['concurrency']['group'])
        job = data['jobs']['performance']
        self.assertIn('inputs.baseline_sha', job['env']['BASE_SHA'])
        steps = {step.get('name'): step for step in job['steps']}
        self.assertIn('^[0-9a-f]{40}$', steps['Validate and identify performance revisions']['run'])
        self.assertIn('all-zero baseline is not a commit', steps['Validate and identify performance revisions']['run'])
        self.assertIn('regression comparison NOT RUN', steps['Validate and identify performance revisions']['run'])
        self.assertIn('exit 1', steps['Validate and identify performance revisions']['run'])
        self.assertEqual(steps['Checkout comparison baseline']['with']['ref'], '${{ env.BASE_SHA }}')
        self.assertEqual(steps['Checkout comparison baseline']['with']['persist-credentials'], 'false')
        self.assertIn('--baseline', steps['Measure and compare median on the same runner']['run'])
        self.assertIn("github.event_name == 'push'", data['jobs']['report-regression']['if'])

    def test_contract_catalog_failure_exposes_actionable_schema_diagnostics(self):
        path = Path(__file__).resolve().parents[2] / '.github/workflows/ci-contract.yml'
        data = module.yaml.load(path.read_text(), Loader=module.yaml.BaseLoader)
        step = next(step for step in data['jobs']['schema']['steps']
                    if step.get('name') == 'Validate real engine catalog')
        self.assertIn('qa/contract-tests/check_catalog.py', step['run'])
        self.assertIn('::error title=Real catalog contract validation::', step['run'])
        self.assertIn('catalog-check.log', step['run'])

    def test_oracle_full_mode_is_push_schedule_and_dispatch_only(self):
        path = Path(__file__).resolve().parents[2] / '.github/workflows/ci-oracle.yml'
        data = module.yaml.load(path.read_text(), Loader=module.yaml.BaseLoader)
        self.assertIn('workflow_dispatch', data['on'])
        self.assertIn('github.event_name', data['concurrency']['group'])
        self.assertIn('push', data['on'])
        self.assertIn('schedule', data['on'])
        self.assertNotIn('pull_request', data['on'])
        for job in ('generate', 'summary-engine'):
            condition = data['jobs'][job]['if']
            for event in ('push', 'schedule', 'workflow_dispatch'):
                self.assertIn(f"github.event_name == '{event}'", condition)

    def test_quick_pr_oracle_is_explicitly_bounded(self):
        root = Path(__file__).resolve().parents[2] / '.github/workflows'
        full = module.yaml.load((root / 'ci-oracle.yml').read_text(), Loader=module.yaml.BaseLoader)
        quick = module.yaml.load((root / 'ci-oracle-pr.yml').read_text(), Loader=module.yaml.BaseLoader)
        self.assertNotIn('pull_request', full['on'])
        self.assertIn('schedule', full['on'])
        self.assertEqual(set(quick['on']), {'pull_request'})
        paths = quick['on']['pull_request']['paths']
        for required in ('tools/oracle_r/**', 'qa/oracle/**', 'qa/oracle-harness/**',
                         'qa/engine-probe/**', 'rust-core/**', '.github/workflows/ci-oracle-pr.yml'):
            self.assertIn(required, paths)
        commands = '\n'.join(step.get('run', '') for step in quick['jobs']['quick-pr-subset']['steps'])
        for required in ('--cases ols_01.json', '--cases summary_01.json', '--cases explore_01.json',
                         'check_explore.py', 'test_explore.py', 'test_explore_edges.py',
                         '--pr-subset', 'check_coverage.py',
                         'python3 qa/oracle/test_fixtures.py tools/oracle_r/fixtures', 'NOT RUN'):
            self.assertIn(required, commands)
        self.assertNotIn("unittest discover -s qa/oracle -p 'test_fixtures.py'", commands)
        for forbidden in ('generate_multivariate.R', 'check_multi_ols.py', 'check_nist_facade.py',
                          'report-numeric-regression'):
            self.assertNotIn(forbidden, commands)
        self.assertNotIn('report-numeric-regression', quick['jobs'])

    def test_docs_only_changes_use_lightweight_workflow_not_heavy_jobs(self):
        root = Path(__file__).resolve().parents[2] / '.github/workflows'
        for filename, code_path in (('ci-bridge.yml', 'rust-core/**'), ('release.yml', 'scripts/release_apk.sh')):
            data = module.yaml.load((root / filename).read_text(), Loader=module.yaml.BaseLoader)
            for event in ('push', 'pull_request'):
                paths = data['on'][event]['paths']
                self.assertNotIn('docs/licenses/**', paths)
                self.assertIn(code_path, paths)
            text = (root / filename).read_text()
            for required in ('audit_gradle_licenses.sh', 'audit_cargo_licenses.sh', 'render_license_draft.py',
                             'docs/licenses/jna-5.18.1-LICENSE.txt'):
                self.assertIn(required, text)
        docs = module.yaml.load((root / 'ci-license-docs.yml').read_text(), Loader=module.yaml.BaseLoader)
        self.assertEqual(set(docs['jobs']), {'documents'})
        for event in ('push', 'pull_request'):
            self.assertIn('docs/licenses/**', docs['on'][event]['paths'])
        text = (root / 'ci-license-docs.yml').read_text()
        self.assertIn('qa/cargo-license-gate', text)
        self.assertIn('license-expression==30.4.4', text)
        self.assertIn('NOT RUN', text)
        for forbidden in ('setup-java', 'rust-toolchain', 'gradle/actions', 'release_apk.sh', 'cargo build', 'Rscript'):
            self.assertNotIn(forbidden, text)
        self.assertIn('workflow_dispatch', module.yaml.load((root / 'ci-bridge.yml').read_text(),
                                                            Loader=module.yaml.BaseLoader)['on'])

    def test_oracle_issue_writer_only_runs_on_failed_main_push(self):
        path = Path(__file__).resolve().parents[2] / '.github/workflows/ci-oracle.yml'
        data = module.yaml.load(path.read_text(), Loader=module.yaml.BaseLoader)
        writer = data['jobs']['report-numeric-regression']
        self.assertIn("github.event_name == 'push'", writer['if'])
        self.assertIn("needs.summary-engine.result == 'failure'", writer['if'])
        self.assertEqual(writer['permissions']['issues'], 'write')
        self.assertEqual(writer['needs'], ['summary-engine'])
        self.assertNotIn('issues', data['permissions'])
        self.assertEqual(writer['steps'][0]['with']['persist-credentials'], 'false')

    def test_bridge_rechecks_native_audit_dependencies(self):
        path = Path(__file__).resolve().parents[2] / '.github/workflows/ci-bridge.yml'
        data = module.yaml.load(path.read_text(), Loader=module.yaml.BaseLoader)
        self.assertEqual(data['on']['push']['paths'], data['on']['pull_request']['paths'])
        for required in ('scripts/check_apk_abi.py', 'scripts/verify_elf_alignment.*',
                         'scripts/summarize_build_error.py', 'qa/release/test_apk_abi.py'):
            self.assertIn(required, data['on']['pull_request']['paths'])

    def test_bridge_builds_fallback_in_isolated_no_rust_checkout(self):
        path = Path(__file__).resolve().parents[2] / '.github/workflows/ci-bridge.yml'
        data = module.yaml.load(path.read_text(), Loader=module.yaml.BaseLoader)
        steps = data['jobs']['native-prerequisites']['steps']
        named = {step.get('name'): (index, step) for index, step in enumerate(steps)}
        fallback_index, fallback = named['Build Android fallback without Rust workspace']
        toolchain_index = next(index for index, step in enumerate(steps)
                               if step.get('uses', '').startswith('dtolnay/rust-toolchain@'))
        self.assertLess(fallback_index, toolchain_index)
        self.assertIn('git archive --format=tar HEAD android-app', fallback['run'])
        self.assertIn('if [[ -e "$fallback/rust-core" ]]', fallback['run'])
        self.assertIn(':engine-bridge:testDebugUnitTest :app:assembleDebug', fallback['run'])
        self.assertIn('no rust-core', fallback['run'])

    def test_native_build_toolchain_is_conditionally_installed(self):
        root = Path(__file__).resolve().parents[2] / '.github/workflows'
        checks = [('ci-android.yml', 'android', 'Test, lint and build debug', 'aarch64-linux-android,x86_64-linux-android'),
                  ('release.yml', 'release', 'Build and verify arm64 candidate', 'aarch64-linux-android'),
                  ('ci-e2e.yml', 'compile-test', 'Compile independent test without claiming device execution', 'aarch64-linux-android,x86_64-linux-android'),
                  ('ci-cross-agent.yml', 'app-integration', 'Run APP tests, lint and debug build', 'aarch64-linux-android'),
                  ('ci-cross-agent.yml', 'app-instrumentation', 'Assemble instrumentation APK (default emulator-compatible ABIs)', 'aarch64-linux-android,x86_64-linux-android'),
                  ('ci-cross-agent.yml', 'app-release-flow', 'Build and audit debug-signed candidate (no signing secrets)', 'aarch64-linux-android')]
        for file, job, build_name, targets in checks:
            steps = module.yaml.load((root / file).read_text(), Loader=module.yaml.BaseLoader)['jobs'][job]['steps']
            build = next(i for i, step in enumerate(steps) if step.get('name') == build_name)
            setup = [step for step in steps[:build] if step.get('uses', '').startswith('dtolnay/rust-toolchain@')]
            self.assertEqual(len(setup), 1, (file, job))
            self.assertEqual(setup[0]['with']['targets'], targets)
            self.assertIn("steps.native.outputs.enabled == 'true'", setup[0]['if'])
            self.assertTrue(any('cargo install cargo-ndk --version 4.1.2 --locked' in step.get('run', '') for step in steps[:build]))

    def test_native_e2e_is_not_a_fake_or_a_pr_emulator(self):
        root = Path(__file__).resolve().parents[2]
        data = module.yaml.load((root / '.github/workflows/ci-e2e.yml').read_text(), Loader=module.yaml.BaseLoader)
        self.assertIn('schedule', data['on'])
        self.assertIn('pull_request', data['on'])
        self.assertEqual(data['on']['push']['paths'], data['on']['pull_request']['paths'])
        for required in ('rust-core/**', 'qa/bridge-bindgen/**', 'scripts/check_bridge_readiness.py', 'scripts/check_bridge_version.py', 'scripts/summarize_build_error.py'):
            self.assertIn(required, data['on']['pull_request']['paths'])
        self.assertEqual(data['jobs']['native-engine']['if'], "github.event_name != 'pull_request'")
        self.assertEqual(data['jobs']['compile-test']['if'], "github.event_name == 'pull_request'")
        option = data['on']['workflow_dispatch']['inputs']['software_emulation']
        self.assertEqual(option['type'], 'boolean')
        self.assertEqual(option['default'], 'false')
        self.assertIn('github.event_name', data['concurrency']['group'])
        self.assertIn('inputs.software_emulation', data['concurrency']['group'])
        named = {step.get('name'): step for step in data['jobs']['native-engine']['steps']}
        select = named['Configure KVM or explicitly requested diagnostic software emulation']
        self.assertIn("github.event_name == 'workflow_dispatch'", select['env']['ALLOW_SOFTWARE'])
        self.assertIn('select_emulator_acceleration.sh', select['run'])
        self.assertIn('exit 1', select['run'])
        self.assertIn('steps.acceleration.outputs.options', named['Run real native bridge test on Android emulator']['with']['emulator-options'])
        self.assertIn('verify_native_e2e.py', named['Require real passing smoke-test result']['run'])
        self.assertIn('steps.acceleration.outputs.mode', named['Record actual emulator acceleration mode']['env']['EMULATOR_MODE'])
        steps = data['jobs']['native-engine']['steps']
        self.assertTrue(any('engine-bridge' in step.get('run', '') for step in steps))
        self.assertTrue(any('KVM' in step.get('name', '') for step in steps))
        self.assertTrue(any('android-emulator-runner@v2' in step.get('uses', '') for step in steps))
        source = (root / 'qa/e2e/NativeEngineSmokeTest.kt').read_text()
        for required in ('EngineGatewayLoader.load()', 'loadSampleDataset(', 'runMethod(', 'job.poll()'):
            self.assertIn(required, source)
        self.assertNotIn('FakeEngineGateway', source)
