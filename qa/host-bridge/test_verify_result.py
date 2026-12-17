import tempfile
import unittest
from pathlib import Path
import verify_result


class VerifyHostResultTest(unittest.TestCase):
    def test_requires_one_pass(self):
        with tempfile.TemporaryDirectory() as tmp:
            directory = Path(tmp)
            with self.assertRaises(ValueError): verify_result.verify(directory)
            path = directory / 'TEST-host.xml'
            case = '<testcase classname="id.statforge.hostbridge.HostBridgeTest" name="realHostGatewayRunsSummaryAndForwardsNativeErrors">{}</testcase>'
            path.write_text('<testsuite>' + case.format('') + '</testsuite>')
            self.assertEqual(verify_result.verify(directory), 1)
            for child in ('<skipped/>', '<failure/>', '<error/>'):
                path.write_text('<testsuite>' + case.format(child) + '</testsuite>')
                with self.assertRaises(ValueError): verify_result.verify(directory)
            path.write_text('<testsuite>' + case.format('') * 2 + '</testsuite>')
            with self.assertRaises(ValueError): verify_result.verify(directory)


if __name__ == '__main__': unittest.main()
