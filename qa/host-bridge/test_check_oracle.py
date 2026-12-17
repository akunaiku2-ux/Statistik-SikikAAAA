import copy
import json
import unittest
from pathlib import Path
import check_oracle

FIXTURES = Path(__file__).resolve().parents[2] / 'tools/oracle_r/fixtures/general.descriptives.summary'


class BridgeOracleTest(unittest.TestCase):
    def test_fails_missing_and_wrong_values(self):
        files = sorted(FIXTURES.glob('summary_*.json'))
        from check_summary import KEYS
        polls = {}
        for path in files:
            fixture = json.loads(path.read_text())
            columns = ['variable', *KEYS]
            polls[path.name] = {'state': 'succeeded', 'result': {'method_id': 'general.descriptives.summary', 'blocks': [
                {'type': 'table', 'id': 'descriptives.summary', 'columns': [{'key': k} for k in columns],
                 'rows': [['z', *[fixture['expected'][key] for key in KEYS]]]}]}}
        self.assertTrue(all(x['status'] == 'pass' for x in check_oracle.validate(FIXTURES, polls).values()))
        changed = copy.deepcopy(polls)
        changed[files[0].name]['result']['blocks'][0]['rows'][0][3] += 1
        self.assertEqual(check_oracle.validate(FIXTURES, changed)[files[0].name]['status'], 'fail')
        polls.pop(files[0].name)
        with self.assertRaises(ValueError): check_oracle.validate(FIXTURES, polls)


if __name__ == '__main__': unittest.main()
