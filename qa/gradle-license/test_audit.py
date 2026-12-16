import importlib.util
import unittest
from pathlib import Path

spec = importlib.util.spec_from_file_location('gradle_licenses', Path(__file__).resolve().parents[2] / 'scripts/check_gradle_licenses.py')
audit = importlib.util.module_from_spec(spec)
spec.loader.exec_module(audit)


def pom(*names):
    return '<project xmlns="http://maven.apache.org/POM/4.0.0"><licenses>' + ''.join('<license><name>' + name + '</name></license>' for name in names) + '</licenses></project>'


def metadata(*poms):
    return {'configuration': 'releaseRuntimeClasspath', 'components': [
        {'group': 'example', 'name': f'dep-{i}', 'version': '1.0', 'pom': value} for i, value in enumerate(poms)]}


class GradleLicenseTest(unittest.TestCase):
    def test_allowed(self):
        report, findings = audit.audit(metadata(pom('The Apache Software License, Version 2.0'), pom('MIT License', 'BSD 3-Clause License')))
        self.assertFalse(findings)
        self.assertEqual(report[0]['licenses'][0]['spdx'], 'Apache-2.0')

    def test_forbidden_or_unknown_fail_closed(self):
        for name in ('GPL-3.0-only', 'LGPL-2.1', 'GNU Affero General Public License', 'MIT or GPL', 'unknown'):
            with self.subTest(name=name):
                _, findings = audit.audit(metadata(pom(name)))
                self.assertEqual(len(findings), 1)
        self.assertTrue(audit.audit(metadata(pom('MIT', 'GPL-3.0-only')))[1])

    def test_jna_exact_version_has_evidenced_apache_choice_only(self):
        data = metadata(pom('Apache License, Version 2.0', 'LGPL-2.1-or-later'))
        data['components'][0].update(group='net.java.dev.jna', name='jna', version='5.18.1')
        report, findings = audit.audit(data)
        self.assertFalse(findings)
        self.assertEqual(report[0]['selected_license'], 'Apache-2.0')
        for version, names in [('5.18.0', ('Apache License, Version 2.0', 'LGPL-2.1-or-later')),
                               ('5.18.1', ('LGPL-2.1-or-later',)),
                               ('5.18.1', ('Apache License, Version 2.0', 'LGPL-2.1-or-later', 'GPL-3.0-only'))]:
            data['components'][0].update(version=version, pom=pom(*names))
            self.assertTrue(audit.audit(data)[1])

    def test_missing_invalid_or_inherited_metadata(self):
        for value in (None, '', '<project/>', '<project><licenses/></project>', '<project>', '<!DOCTYPE project [<!ENTITY x "y">]><project/>'):
            with self.subTest(value=value):
                self.assertTrue(audit.audit(metadata(value))[1])
        # A dependency's dependency-management license must not be mistaken for its own.
        self.assertTrue(audit.audit(metadata('<project><dependencyManagement>' + pom('MIT') + '</dependencyManagement></project>'))[1])

    def test_explicit_parent_inheritance_and_fail_closed(self):
        child = '<project><parent><groupId>example</groupId><artifactId>parent</artifactId><version>2</version></parent></project>'
        parent = {'group': 'example', 'name': 'parent', 'version': '2', 'pom': pom('Apache License, Version 2.0')}
        data = metadata(child)
        data['components'][0]['parents'] = [parent]
        report, findings = audit.audit(data)
        self.assertFalse(findings)
        self.assertEqual(report[0]['parent_depth'], 1)
        parent['name'] = 'wrong'
        self.assertTrue(audit.audit(data)[1])
        parent['name'] = 'parent'
        parent['pom'] = pom('GPL-3.0-only')
        self.assertTrue(audit.audit(data)[1])
        parent['pom'] = child  # self-reference must not loop or grant a license
        self.assertTrue(audit.audit(data)[1])
        data['components'][0]['parents'] = []
        self.assertTrue(audit.audit(data)[1])
        data['components'][0]['pom'] = child.replace('<version>2</version>', '<version>${revision}</version>')
        self.assertTrue(audit.audit(data)[1])

    def test_parent_chain_and_empty_direct_license(self):
        def link(group, name, version):
            return f'<project><parent><groupId>{group}</groupId><artifactId>{name}</artifactId><version>{version}</version></parent></project>'
        data = metadata(link('g', 'p1', '1'))
        data['components'][0]['parents'] = [
            {'group': 'g', 'name': 'p1', 'version': '1', 'pom': link('g', 'p2', '2')},
            {'group': 'g', 'name': 'p2', 'version': '2', 'pom': pom('MIT')}]
        report, findings = audit.audit(data)
        self.assertFalse(findings)
        self.assertEqual(report[0]['parent_depth'], 2)
        data['components'][0]['pom'] = link('g', 'p1', '1').replace('</project>', '<licenses/></project>')
        self.assertTrue(audit.audit(data)[1])

    def test_direct_license_never_overridden_by_parent(self):
        data = metadata(pom('GPL-3.0-only'))
        data['components'][0]['parents'] = [{'group': 'example', 'name': 'parent', 'version': '2', 'pom': pom('MIT')}]
        self.assertTrue(audit.audit(data)[1])

    def test_bad_graph_rejected(self):
        for data in ({}, {'configuration': 'releaseRuntimeClasspath', 'components': []},
                     {'configuration': 'debugRuntimeClasspath', 'components': metadata(pom('MIT'))['components']}):
            with self.assertRaises(ValueError): audit.audit(data)
        duplicate = metadata(pom('MIT'))
        duplicate['components'].append(duplicate['components'][0])
        with self.assertRaises(ValueError): audit.audit(duplicate)
        duplicate['components'][1] = {'group': 'a\n::error::', 'name': 'x', 'version': '1', 'pom': pom('MIT')}
        with self.assertRaises(ValueError): audit.audit(duplicate)


class GradleLicenseShellTest(unittest.TestCase):
    def test_shell_flow_propagates_failed_policy(self):
        import json
        import shutil
        import subprocess
        import tempfile
        repository = Path(__file__).resolve().parents[2]
        with tempfile.TemporaryDirectory() as temporary:
            root = Path(temporary)
            for directory in ('scripts', 'qa/gradle-license', 'android-app'):
                (root / directory).mkdir(parents=True, exist_ok=True)
            for name in ('audit_gradle_licenses.sh', 'check_gradle_licenses.py', 'summarize_build_error.py', 'render_gradle_inventory.py'):
                shutil.copy(repository / 'scripts' / name, root / 'scripts' / name)
            shutil.copy(repository / 'qa/gradle-license/audit.init.gradle', root / 'qa/gradle-license/audit.init.gradle')
            gradlew = root / 'android-app/gradlew'
            # Simulate Gradle export, exercising only the shell-to-auditor boundary.
            payload = json.dumps(metadata(pom('GPL-3.0-only')))
            gradlew.write_text('#!/bin/sh\ncat > "$STATFORGE_LICENSE_METADATA" <<\'END\'\n' + payload + '\nEND\n')
            output = root / 'results'
            run = subprocess.run(['bash', str(root / 'scripts/audit_gradle_licenses.sh'), str(output)], capture_output=True, text=True)
            self.assertNotEqual(run.returncode, 0)
            report = json.loads((output / 'gradle-license-report.json').read_text())
            self.assertFalse(report['complete_distribution_audit'])
            self.assertEqual(len(report['findings']), 1)
            gradlew.write_text('#!/bin/sh\nprintf "* What went wrong:\nMissing runtime dependency\n* Try:\n"\nexit 7\n')
            run = subprocess.run(['bash', str(root / 'scripts/audit_gradle_licenses.sh'), str(output)], capture_output=True, text=True)
            self.assertEqual(run.returncode, 7)
            self.assertIn('::error::GRADLE-LICENSE: Missing runtime dependency', run.stdout)
            self.assertIn('Missing runtime dependency', (output / 'gradle-license-gradle.log').read_text())
            self.assertFalse((output / 'gradle-license-report.json').exists())
            self.assertFalse((output / 'gradle-license-metadata.json').exists())
            payload = json.dumps(metadata(pom('MIT License')))
            gradlew.write_text('#!/bin/sh\ncat > "$STATFORGE_LICENSE_METADATA" <<\'END\'\n' + payload + '\nEND\n')
            run = subprocess.run(['bash', str(root / 'scripts/audit_gradle_licenses.sh'), str(output)], capture_output=True, text=True)
            self.assertEqual(run.returncode, 0, run.stdout + run.stderr)
            report = json.loads((output / 'gradle-license-report.json').read_text())
            self.assertFalse(report['findings'])
            self.assertFalse(report['complete_distribution_audit'])
            inventory = output / 'GRADLE_RUNTIME_LICENSE_INVENTORY.md'
            self.assertIn('Not a complete distribution audit', inventory.read_text())
            gradlew.write_text('#!/bin/sh\nexit 7\n')
            run = subprocess.run(['bash', str(root / 'scripts/audit_gradle_licenses.sh'), str(output)], capture_output=True, text=True)
            self.assertEqual(run.returncode, 7)
            self.assertFalse(inventory.exists())

class GradleLicenseCliTest(unittest.TestCase):
    def test_annotation_escapes_untrusted_license_text(self):
        import json
        import subprocess
        import sys
        import tempfile
        with tempfile.TemporaryDirectory() as temporary:
            directory = Path(temporary)
            source, report = directory / 'input.json', directory / 'report.json'
            source.write_text(json.dumps(metadata(pom('unknown\n::warning::injected%payload'))))
            script = Path(__file__).resolve().parents[2] / 'scripts/check_gradle_licenses.py'
            result = subprocess.run([sys.executable, str(script), str(source), '--report', str(report)], capture_output=True, text=True)
            self.assertEqual(result.returncode, 1)
            self.assertEqual(len(result.stdout.splitlines()), 1)
            self.assertIn('%25payload', result.stdout)
            self.assertFalse(json.loads(report.read_text())['complete_distribution_audit'])

if __name__ == '__main__': unittest.main()
