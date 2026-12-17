import tempfile
import unittest
from pathlib import Path
import verify_result


class VerifyHostResultTest(unittest.TestCase):
    def test_requires_both_once_and_passed(self):
        with tempfile.TemporaryDirectory() as tmp:
            directory = Path(tmp)
            with self.assertRaises(ValueError): verify_result.verify(directory)
            path = directory / 'TEST-host.xml'
            def case(name, child=''):
                return f'<testcase classname="id.statforge.hostbridge.HostBridgeTest" name="{name}">{child}</testcase>'
            one = case('realHostGatewayRunsSummaryAndForwardsNativeErrors')
            other = 'realHostGatewayRunsSummaryOracleFixtures'
            path.write_text('<testsuite>' + one + '</testsuite>')
            with self.assertRaises(ValueError): verify_result.verify(directory)
            third = case('realHostGatewayRunsOlsOracleFixtures')
            fourth = case('realHostGatewayRunsMultivariateOlsFixtures')
            path.write_text('<testsuite>' + one + case(other) + third + '</testsuite>')
            with self.assertRaises(ValueError): verify_result.verify(directory)
            path.write_text('<testsuite>' + one + case(other) + third + fourth + '</testsuite>')
            self.assertEqual(verify_result.verify(directory), 4)
            for child in ('<skipped/>', '<failure/>', '<error/>'):
                path.write_text('<testsuite>' + one + case(other, child) + third + fourth + '</testsuite>')
                with self.assertRaises(ValueError): verify_result.verify(directory)
            path.write_text('<testsuite>' + one + one + case(other) + third + fourth + '</testsuite>')
            with self.assertRaises(ValueError): verify_result.verify(directory)
            for attribute in ('status="notrun"', 'result="suppressed"', 'status="failed"', 'result="unknown"'):
                bad = one.replace('<testcase ', f'<testcase {attribute} ', 1)
                path.write_text('<testsuite>' + bad + case(other) + third + fourth + '</testsuite>')
                with self.subTest(attribute=attribute), self.assertRaises(ValueError): verify_result.verify(directory)
            for attribute in ('failures="1"', 'errors="1"', 'skipped="1"', 'tests="0"', 'disabled="bad"'):
                path.write_text(f'<testsuite {attribute}>' + one + case(other) + third + fourth + '</testsuite>')
                with self.subTest(attribute=attribute), self.assertRaises(ValueError): verify_result.verify(directory)


if __name__ == '__main__': unittest.main()
