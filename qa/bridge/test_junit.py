import importlib.util
import tempfile
import unittest
from pathlib import Path

spec = importlib.util.spec_from_file_location('bridge_junit', Path(__file__).resolve().parents[2] / 'scripts/verify_bridge_junit.py')
module = importlib.util.module_from_spec(spec)
spec.loader.exec_module(module)

class ReportTest(unittest.TestCase):
    def test_required_tests_cannot_be_missing_skipped_or_duplicated(self):
        with tempfile.TemporaryDirectory() as directory:
            path = Path(directory) / 'TEST-bridge.xml'
            cases = ''.join(f'<testcase classname="id.statforge.bridge.NumbersTest" name="{name}" />' for name in sorted(module.REQUIRED))
            path.write_text(f'<testsuite>{cases}</testsuite>')
            self.assertEqual(module.verify(directory), 2)
            for bad in ('<testsuite/>', f'<testsuite>{cases}{cases}</testsuite>',
                        f'<testsuite>{cases.replace(" />", "><skipped/></testcase>", 1)}</testsuite>'):
                path.write_text(bad)
                with self.assertRaises(ValueError): module.verify(directory)

if __name__ == '__main__': unittest.main()
