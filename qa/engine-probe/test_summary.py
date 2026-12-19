import copy
import importlib.util
import json
import unittest
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
spec = importlib.util.spec_from_file_location('check_summary', ROOT / 'qa/engine-probe/check_summary.py')
checker = importlib.util.module_from_spec(spec)
spec.loader.exec_module(checker)


def fixture_and_poll():
    fixture = json.loads((ROOT / 'tools/oracle_r/fixtures/general.descriptives.summary/summary_02.json').read_text())
    keys = ['variable', *checker.KEYS]
    table = {'type': 'table', 'id': 'descriptives.summary', 'columns': [{'key': k} for k in keys],
             'rows': [['z', *[fixture['expected'][k] for k in checker.KEYS]]]}
    return fixture, {'state': 'succeeded', 'result': {'method_id': fixture['method_id'], 'blocks': [table]}}


class SummaryComparatorTest(unittest.TestCase):
    def test_valid_and_tolerance(self):
        fixture, poll = fixture_and_poll()
        self.assertEqual(checker.compare(fixture, poll)['status'], 'pass')
        poll['result']['blocks'][0]['rows'][0][3] += 1e-5
        self.assertEqual(checker.compare(fixture, poll)['status'], 'fail')

    def test_missing_duplicate_columns_and_wrong_variable(self):
        fixture, poll = fixture_and_poll()
        for mutation in ('missing', 'duplicate', 'variable', 'row'):
            changed = copy.deepcopy(poll)
            table = changed['result']['blocks'][0]
            if mutation == 'missing': table['columns'].pop()
            if mutation == 'duplicate': table['columns'][1] = table['columns'][0]
            if mutation == 'variable': table['rows'][0][0] = 'other'
            if mutation == 'row': table['rows'].append(table['rows'][0])
            with self.subTest(mutation=mutation):
                self.assertEqual(checker.compare(fixture, changed)['status'], 'fail')

    def test_invalid_values_and_fixture(self):
        fixture, poll = fixture_and_poll()
        for bad in (None, float('nan'), float('inf'), True, 10**1000):
            changed = copy.deepcopy(poll)
            changed['result']['blocks'][0]['rows'][0][3] = bad
            with self.subTest(bad=str(bad)[:12]):
                self.assertEqual(checker.compare(fixture, changed)['status'], 'fail')
        fixture['expected']['missing'] = 99
        self.assertEqual(checker.compare(fixture, poll)['status'], 'fail')

    def test_extended_reference_marker_requires_all_shape_moments(self):
        fixture, poll = fixture_and_poll()
        self.assertEqual(checker.compare(fixture, poll, require_extended=True)['status'], 'pass')
        changed = copy.deepcopy(poll)
        changed['result']['blocks'][0]['rows'][0][12] += 1e-5
        self.assertEqual(checker.compare(fixture, changed, require_extended=True)['status'], 'fail')
        changed = copy.deepcopy(poll)
        changed['result']['blocks'][0]['columns'].pop()
        changed['result']['blocks'][0]['rows'][0].pop()
        self.assertEqual(checker.compare(fixture, changed, require_extended=True)['status'], 'fail')

    def test_catalog_marker_is_fail_closed_and_detects_capability(self):
        import tempfile
        from pathlib import Path
        with tempfile.TemporaryDirectory() as tmp:
            path = Path(tmp) / 'catalog.json'
            path.write_text(json.dumps({'methods': [{'id': 'general.descriptives.summary', 'references': []}]}))
            self.assertFalse(checker.extended_reference_enabled(json.loads(path.read_text())))
            path.write_text(json.dumps({'methods': [{'id': 'general.descriptives.summary', 'references': [{'id': checker.EXTENDED_REFERENCE_ID}]}]}))
            self.assertTrue(checker.extended_reference_enabled(json.loads(path.read_text())))
            path.write_text('{"methods": []}')
            with self.assertRaises(ValueError):
                checker.extended_reference_enabled(json.loads(path.read_text()))

    def test_bad_job_and_duplicate_table(self):
        fixture, poll = fixture_and_poll()
        self.assertEqual(checker.compare(fixture, {'state': 'failed'})['status'], 'fail')
        poll['result']['blocks'].append(copy.deepcopy(poll['result']['blocks'][0]))
        self.assertEqual(checker.compare(fixture, poll)['status'], 'fail')


if __name__ == '__main__': unittest.main()
