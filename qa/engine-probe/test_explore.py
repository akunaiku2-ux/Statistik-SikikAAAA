import copy
import contextlib
import importlib.util
import io
import json
import sys
import tempfile
import unittest
from pathlib import Path
from unittest import mock

ROOT = Path(__file__).resolve().parents[2]
spec = importlib.util.spec_from_file_location('check_explore', ROOT / 'qa/engine-probe/check_explore.py')
checker = importlib.util.module_from_spec(spec)
spec.loader.exec_module(checker)


def fixture_and_poll():
    fixture = json.loads((ROOT / 'tools/oracle_r/fixtures/general.descriptives.explore/explore_02.json').read_text())
    table = {
        'type': 'table', 'id': 'descriptives.explore',
        'columns': [{'key': key} for key in checker.COLUMNS],
        'rows': [['z', *[fixture['expected'][key] for key in checker.KEYS]]],
    }
    chart = {
        'type': 'chart', 'id': 'descriptives.explore.histogram.0',
        'chart_kind': 'generic', 'title': 'Histogram: z',
        'x_axis': {'label': 'Value'}, 'y_axis': {'label': 'Frequency'},
        'series': [{'name': 'z', 'kind': 'bars', 'x': [0.0, 1.0],
                    'y': [fixture['expected']['n'] / 2, fixture['expected']['n'] / 2],
                    'lo': [], 'hi': []}],
        'annotations': [],
    }
    return fixture, {'state': 'succeeded', 'result': {
        'method_id': fixture['method_id'], 'options_effective': {'histogram_bins': 8},
        'blocks': [table, chart],
    }}


class ExploreComparatorTest(unittest.TestCase):
    def test_valid_and_tolerance(self):
        fixture, poll = fixture_and_poll()
        self.assertEqual(checker.compare(fixture, poll)['status'], 'pass')
        poll['result']['blocks'][0]['rows'][0][3] += 1e-5
        self.assertEqual(checker.compare(fixture, poll)['status'], 'fail')

    def test_missing_duplicate_columns_and_wrong_variable(self):
        fixture, poll = fixture_and_poll()
        for mutation in ('missing', 'extra', 'duplicate', 'variable', 'row'):
            changed = copy.deepcopy(poll)
            table = changed['result']['blocks'][0]
            if mutation == 'missing':
                table['columns'].pop()
            if mutation == 'extra':
                table['columns'].append({'key': 'unexpected'})
            if mutation == 'duplicate':
                table['columns'][1] = table['columns'][0]
            if mutation == 'variable':
                table['rows'][0][0] = 'other'
            if mutation == 'row':
                table['rows'].append(table['rows'][0])
            with self.subTest(mutation=mutation):
                self.assertEqual(checker.compare(fixture, changed)['status'], 'fail')

    def test_histogram_is_required_and_counts_must_match_n(self):
        fixture, poll = fixture_and_poll()
        changed = copy.deepcopy(poll)
        changed['result']['blocks'].pop()
        self.assertEqual(checker.compare(fixture, changed)['status'], 'fail')
        changed = copy.deepcopy(poll)
        changed['result']['blocks'][1]['series'][0]['y'][0] += 1
        self.assertEqual(checker.compare(fixture, changed)['status'], 'fail')

    def test_catalog_skip_is_limited_to_honest_planned_status(self):
        with tempfile.TemporaryDirectory() as tmp:
            path = Path(tmp) / 'catalog.json'
            for status, expected in (('planned', True), ('implemented', False)):
                path.write_text(json.dumps({'methods': [{'id': 'general.descriptives.explore', 'status': status}]}))
                with self.subTest(status=status):
                    self.assertEqual(checker.catalog_allows_skip(path), expected)
            path.write_text('{}')
            with self.assertRaises(ValueError):
                checker.catalog_allows_skip(path)
            path.write_text(json.dumps({'methods': [{'id': 'general.descriptives.explore', 'status': 'other'}]}))
            with self.assertRaises(ValueError):
                checker.catalog_allows_skip(path)

    def test_cli_planned_skip_does_not_run_probe_or_write_pass_report(self):
        with tempfile.TemporaryDirectory() as tmp:
            root = Path(tmp)
            fixtures = root / 'fixtures'
            fixtures.mkdir()
            source = ROOT / 'tools/oracle_r/fixtures/general.descriptives.explore/explore_01.json'
            (fixtures / source.name).write_text(source.read_text())
            catalog = root / 'catalog.json'
            catalog.write_text(json.dumps({'methods': [{'id': 'general.descriptives.explore', 'status': 'planned'}]}))
            output = root / 'report.json'
            argv = ['check_explore.py', str(root / 'missing-probe'), str(fixtures),
                    '--output', str(output), '--catalog', str(catalog)]
            with mock.patch.object(sys, 'argv', argv), contextlib.redirect_stdout(io.StringIO()):
                self.assertEqual(checker.main(), 0)
            self.assertFalse(output.exists())

    def test_cli_implemented_status_fails_closed_when_probe_is_invalid(self):
        with tempfile.TemporaryDirectory() as tmp:
            root = Path(tmp)
            fixtures = root / 'fixtures'
            fixtures.mkdir()
            source = ROOT / 'tools/oracle_r/fixtures/general.descriptives.explore/explore_01.json'
            (fixtures / source.name).write_text(source.read_text())
            catalog = root / 'catalog.json'
            catalog.write_text(json.dumps({'methods': [{'id': 'general.descriptives.explore', 'status': 'implemented'}]}))
            output = root / 'report.json'
            argv = ['check_explore.py', str(root / 'missing-probe'), str(fixtures),
                    '--output', str(output), '--catalog', str(catalog)]
            with mock.patch.object(sys, 'argv', argv), contextlib.redirect_stdout(io.StringIO()), contextlib.redirect_stderr(io.StringIO()):
                self.assertEqual(checker.main(), 1)
            report = json.loads(output.read_text())
            self.assertEqual(report[source.name]['status'], 'fail')

    def test_bad_job_duplicate_table_and_invalid_numbers_fail(self):
        fixture, poll = fixture_and_poll()
        self.assertEqual(checker.compare(fixture, {'state': 'failed'})['status'], 'fail')
        poll['result']['blocks'].append(copy.deepcopy(poll['result']['blocks'][0]))
        self.assertEqual(checker.compare(fixture, poll)['status'], 'fail')
        fixture, poll = fixture_and_poll()
        for bad in (None, float('nan'), float('inf'), True, 10**1000):
            changed = copy.deepcopy(poll)
            changed['result']['blocks'][0]['rows'][0][3] = bad
            with self.subTest(bad=str(bad)[:12]):
                self.assertEqual(checker.compare(fixture, changed)['status'], 'fail')


if __name__ == '__main__':
    unittest.main()
