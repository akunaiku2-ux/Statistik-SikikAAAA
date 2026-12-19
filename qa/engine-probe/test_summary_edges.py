import copy
import importlib.util
import unittest
from pathlib import Path

spec = importlib.util.spec_from_file_location('summary_edges', Path(__file__).with_name('check_summary_edges.py'))
module = importlib.util.module_from_spec(spec)
spec.loader.exec_module(module)


def success(case):
    keys = ['variable', *case['expected']]
    return {'state': 'succeeded', 'result': {'method_id': module.REQUEST['method_id'], 'blocks': [
        {'type': 'table', 'id': 'descriptives.summary', 'columns': [{'key': key} for key in keys],
         'rows': [['z', *case['expected'].values()]]}]}}


class SummaryEdgesTest(unittest.TestCase):
    def test_valid_cases(self):
        for name in ('one-observation', 'constant'):
            case = module.CASES[name]
            self.assertEqual(module.validate(case, success(case)), [])
        self.assertEqual(module.validate(module.CASES['all-missing'], {'state': 'failed', 'error': {'code': 'E_NOT_ENOUGH_OBS'}}), [])

    def test_extended_moment_and_ci_boundaries(self):
        for name in ('one-observation', 'constant'):
            case = module.CASES[name]
            self.assertEqual(module.validate(case, success(case), require_extended=True), [])
            changed = copy.deepcopy(success(case))
            changed['result']['blocks'][0]['columns'].pop()
            changed['result']['blocks'][0]['rows'][0].pop()
            self.assertTrue(module.validate(case, changed, require_extended=True))

    def test_wrong_null_or_count_rejected(self):
        case = module.CASES['one-observation']
        for index, value in ((1, True), (2, 1), (4, 0)):
            poll = success(case)
            poll['result']['blocks'][0]['rows'][0][index] = value
            self.assertTrue(module.validate(case, poll))

    def test_failed_result_must_not_leak_and_error_must_match(self):
        case = module.CASES['all-missing']
        valid = {'state': 'failed', 'error': {'code': 'E_NOT_ENOUGH_OBS'}}
        for change in ({'result': {}}, {'state': 'succeeded'}, {'error': {'code': 'E_INTERNAL'}}):
            poll = copy.deepcopy(valid)
            poll.update(change)
            self.assertTrue(module.validate(case, poll))

    def test_invalid_numbers_and_panic_text_fail(self):
        case = module.CASES['constant']
        for value in (float('nan'), float('inf'), 'x'):
            poll = success(case)
            poll['result']['blocks'][0]['rows'][0][3] = value
            self.assertTrue(module.validate(case, poll))
        poll = success(case)
        poll['leaked'] = 'panicked at secret'
        self.assertTrue(module.validate(case, poll))


if __name__ == '__main__': unittest.main()
