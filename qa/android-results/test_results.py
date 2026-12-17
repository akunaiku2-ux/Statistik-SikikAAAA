import importlib.util
import subprocess
import tempfile
import unittest
from pathlib import Path
spec = importlib.util.spec_from_file_location('results', Path(__file__).resolve().parents[2] / 'scripts/summarize_android_results.py')
mod = importlib.util.module_from_spec(spec)
spec.loader.exec_module(mod)

class ResultsTest(unittest.TestCase):
    def test_reports_without_inventing_execution(self):
        with tempfile.TemporaryDirectory() as tmp:
            self.assertEqual(mod.summarize(tmp), [])
            p = Path(tmp) / 'result.xml'
            p.write_text('<testsuite><testcase classname="example.Test" name="works"/><testcase classname="example.Test" name="fails"><failure message="bad"/></testcase><testcase name="skip"><skipped/></testcase></testsuite>')
            result = mod.summarize(tmp)
            self.assertEqual([v['state'] for v in result], ['passed', 'failure', 'skipped'])
            self.assertEqual(result[1]['message'], 'bad')
            p.write_text('<testsuite><testcase name="notrun" status="notrun"/><testcase name="suppressed" result="suppressed"/><testcase name="ok" status="run"/></testsuite>')
            self.assertEqual([v['state'] for v in mod.summarize(tmp)], ['skipped', 'skipped', 'passed'])
            p.write_text('<testsuite><testcase name="failed-attribute" result="failed"/><testcase name="running" status="running"/><testcase name="conflict"><skipped/><failure message="bad"/></testcase><testcase name="ok" status="run" result="completed"/></testsuite>')
            self.assertEqual([v['state'] for v in mod.summarize(tmp)], ['failure', 'error', 'failure', 'passed'])
            p.write_text('not xml')
            with self.assertRaises(ValueError): mod.summarize(tmp)
    def test_cli_requires_actual_pass_when_started(self):
        script = Path(__file__).resolve().parents[2] / 'scripts/summarize_android_results.py'
        with tempfile.TemporaryDirectory() as tmp:
            def run(*extra):
                return subprocess.run(['python3', str(script), tmp, *extra], text=True, capture_output=True)
            self.assertEqual(run().returncode, 0)  # Preserve earlier infrastructure failure.
            self.assertNotEqual(run('--started').returncode, 0)
            p = Path(tmp) / 'result.xml'
            p.write_text('<testsuite><testcase name="notrun"><skipped/></testcase></testsuite>')
            self.assertNotEqual(run('--started').returncode, 0)
            p.write_text('<testsuite><testcase name="one"/><testcase name="two"><failure/></testcase></testsuite>')
            result = run('--started')
            self.assertNotEqual(result.returncode, 0)
            self.assertIn('passed=1, failure=1, error=0, skipped=0', result.stdout)
            p.write_text('<testsuite><testcase name="one"/></testsuite>')
            self.assertEqual(run('--started').returncode, 0)

if __name__ == '__main__': unittest.main()
