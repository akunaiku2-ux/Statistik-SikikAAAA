import copy
import json
import subprocess
import sys
import tempfile
from pathlib import Path
import unittest
from decimal import Decimal
import check_nist_facade as nist


class NistFacadeTest(unittest.TestCase):
    def setUp(self):
        self.cert = {'B0': (Decimal('1'), Decimal('0.5')), 'B1': (Decimal('2'), Decimal('0.1'))}
        self.poll = {'state': 'succeeded', 'result': {'method_id': 'general.reg.ols', 'blocks': [
            {'type': 'table', 'id': 'ols.coefficients', 'columns': [{'key': 'term'}, {'key': 'estimate'}, {'key': 'standard_error'}],
             'rows': [['(Intercept)', 1, 0.5], ['x', 2, 0.1]]}]}}

    def test_correct_and_wrong_values(self):
        self.assertEqual(nist.compare('Norris', self.cert, self.poll)['status'], 'pass')
        self.poll['result']['blocks'][0]['rows'][1][2] = 0.11
        self.assertEqual(nist.compare('Norris', self.cert, self.poll)['status'], 'fail')

    def test_invalid_output_fails(self):
        for value in (None, True, float('nan'), float('inf')):
            poll = copy.deepcopy(self.poll)
            poll['result']['blocks'][0]['rows'][1][1] = value
            self.assertEqual(nist.compare('Norris', self.cert, poll)['status'], 'fail')
        self.poll['result']['blocks'][0]['rows'].append(['x', 2, 0.1])
        self.assertEqual(nist.compare('Norris', self.cert, self.poll)['status'], 'fail')
        self.assertEqual(nist.compare('Norris', self.cert, {'state': 'failed'})['status'], 'fail')

    def test_cli_reads_committed_fixtures_and_writes_report(self):
        with tempfile.TemporaryDirectory() as tmp:
            root = Path(tmp)
            executable = root / 'fake-probe'
            executable.write_text("""#!/usr/bin/env python3
import json, sys
fixture = json.load(open(sys.argv[2]))
request = json.load(sys.stdin)
if len(fixture['dataset']['columns']['x']) == 36 and request['options']['include_intercept']:
    rows = [['(Intercept)', -0.262323073774029, 0.232818234301152], ['x', 1.00211681802045, 0.000429796848199937]]
elif len(fixture['dataset']['columns']['x']) == 11 and not request['options']['include_intercept']:
    rows = [['x', 2.07438016528926, 0.0165289256198347]]
else:
    sys.exit(2)
print(json.dumps({'state':'succeeded', 'result': {'method_id':'general.reg.ols', 'blocks':[{'type':'table', 'id':'ols.coefficients', 'columns':[{'key':'term'}, {'key':'estimate'}, {'key':'standard_error'}], 'rows':rows}]}}))
""")
            executable.chmod(0o755)
            output = root / 'report.json'
            process = subprocess.run([sys.executable, str(Path(nist.__file__)), str(executable), '--output', str(output)],
                                     capture_output=True, text=True, check=False)
            self.assertEqual(process.returncode, 0, process.stderr)
            report = json.loads(output.read_text())
            self.assertEqual({key: value['status'] for key, value in report.items()}, {'Norris': 'pass', 'NoInt1': 'pass'})
            executable.write_text('#!/usr/bin/env python3\nraise SystemExit(1)\n')
            process = subprocess.run([sys.executable, str(Path(nist.__file__)), str(executable), '--output', str(output)],
                                     capture_output=True, text=True, check=False)
            self.assertNotEqual(process.returncode, 0)
            self.assertEqual(json.loads(output.read_text())['Norris']['status'], 'fail')

    def test_no_intercept_design(self):
        self.poll['result']['blocks'][0]['rows'].pop(0)
        self.assertEqual(nist.compare('NoInt1', {'B1': self.cert['B1']}, self.poll)['status'], 'pass')
        self.assertEqual(nist.compare('Norris', self.cert, self.poll)['status'], 'fail')


if __name__ == '__main__':
    unittest.main()
