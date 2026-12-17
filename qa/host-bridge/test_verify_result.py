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
            path.write_text('<testsuite>' + one + case(other) + third + '</testsuite>')
            self.assertEqual(verify_result.verify(directory), 3)
            for child in ('<skipped/>', '<failure/>', '<error/>'):
                path.write_text('<testsuite>' + one + case(other, child) + third + '</testsuite>')
                with self.assertRaises(ValueError): verify_result.verify(directory)
            path.write_text('<testsuite>' + one + one + case(other) + third + '</testsuite>')
            with self.assertRaises(ValueError): verify_result.verify(directory)


if __name__ == '__main__': unittest.main()
