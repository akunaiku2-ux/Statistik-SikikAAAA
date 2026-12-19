import json
import unittest
from pathlib import Path

from jsonschema import Draft202012Validator
from referencing import Registry, Resource

ROOT = Path(__file__).resolve().parents[2] / 'contracts/v1'
SCHEMAS = {p.name.removesuffix('.schema.json'): json.loads(p.read_text()) for p in ROOT.glob('*.schema.json')}
REGISTRY = Registry().with_resources((s['$id'], Resource.from_contents(s)) for s in SCHEMAS.values())


def valid(name, value):
    return Draft202012Validator(SCHEMAS[name], registry=REGISTRY).is_valid(value)


class SchemaTests(unittest.TestCase):
    def test_all_schemas_are_well_formed(self):
        self.assertEqual(len(SCHEMAS), 8)
        for schema in SCHEMAS.values():
            Draft202012Validator.check_schema(schema)

    def test_schema_inventory_and_ids_are_unique(self):
        expected = {'catalog', 'dataset-info', 'error', 'job-poll', 'request', 'result', 'rows-window', 'validate-result'}
        self.assertEqual(set(SCHEMAS), expected)
        ids = [schema['$id'] for schema in SCHEMAS.values()]
        self.assertEqual(len(ids), len(set(ids)))
        for name, schema in SCHEMAS.items():
            self.assertEqual(schema['$schema'], 'https://json-schema.org/draft/2020-12/schema')
            self.assertTrue(schema['$id'].endswith(f'/{name}.schema.json'))

    def test_dataset_and_rows_window_null_missing_contract(self):
        column = {'index': 0, 'name': 'score', 'label': 'Score', 'dtype': 'f64', 'measure': 'scale',
                  'value_labels': {}, 'user_missing': [-99.0], 'n_missing': 1}
        dataset = {'dataset_id': 'd', 'name': 'D', 'n_rows': 2, 'n_cols': 1, 'revision': 0,
                   'can_undo': False, 'can_redo': False, 'filter_active': False, 'weight_col': None,
                   'split_cols': [], 'columns': [column]}
        self.assertTrue(valid('dataset-info', dataset))
        self.assertFalse(valid('dataset-info', {**dataset, 'n_rows': -1}))
        window = {'dataset_id': 'd', 'revision': 0, 'offset': 0, 'row_count': 2,
                  'columns': [{'index': 0, 'name': 'score', 'values': [1.5, None],
                               'user_missing_flags': [False, False]}]}
        self.assertTrue(valid('rows-window', window))
        self.assertFalse(valid('rows-window', {**window, 'offset': -1}))
        self.assertFalse(valid('rows-window', {**window, 'columns': [{**window['columns'][0], 'user_missing_flags': [False, 0]}]}))

    def test_request_profile_and_seed_u64_boundaries(self):
        request = {'contract': '1.0', 'method_id': 'general.reg.ols', 'dataset_id': 'd', 'profile': 'neutral',
                   'roles': {}, 'options': {}, 'seed': 0}
        for profile in ('neutral', 'spss', 'stata', 'eviews', 'smartpls'):
            self.assertTrue(valid('request', {**request, 'profile': profile}))
        self.assertTrue(valid('request', {**request, 'seed': 18446744073709551615}))
        for seed in (-1, 1.5, 18446744073709551616):
            self.assertFalse(valid('request', {**request, 'seed': seed}))

    def test_validate_issues_and_additive_error_codes(self):
        issue = {'severity': 'warning', 'slot': 'predictors', 'column': 'x', 'code': 'W_FUTURE',
                 'message_id': 'peringatan', 'message_en': 'warning',
                 'fix': {'action_id': 'change_measure', 'label_id': 'Ubah', 'label_en': 'Change', 'payload': {}}}
        self.assertTrue(valid('validate-result', {'ok': True, 'issues': [issue], 'future_field': 1}))
        self.assertTrue(valid('validate-result', {'ok': True, 'issues': [{**issue, 'severity': 'error', 'fix': None}]}))
        self.assertTrue(valid('validate-result', {'ok': True, 'issues': [{**issue, 'severity': 'info', 'fix': None}]}))
        self.assertFalse(valid('validate-result', {'ok': True, 'issues': [{**issue, 'severity': 'fatal'}]}))
        error = {'code': 'E_FUTURE_ADDITIVE', 'message_id': 'galat', 'message_en': 'error',
                 'suggested_actions': [], 'details': {}, 'technical': 'internal only'}
        self.assertTrue(valid('error', error))
        self.assertFalse(valid('error', {**error, 'message_en': 3}))

    def test_model_request_matches_sem_contract_shape(self):
        request = {'contract': '1.0', 'method_id': 'sem.pls.pls_sem', 'dataset_id': 'd', 'profile': 'smartpls',
                   'roles': {}, 'options': {}, 'seed': 0,
                   'model': {'constructs': [{'id': 'A', 'name': 'A', 'mode': 'reflective', 'indicators': ['x'],
                                             'higher_order': {'lower': ['B'], 'approach': 'two_stage'}}],
                             'paths': [{'from': 'A', 'to': 'B'}],
                             'moderations': [{'moderator': 'C', 'path_from': 'A', 'path_to': 'B', 'approach': 'product'}],
                             'layout': {'A': {'x': 1.0, 'y': 2.0}}}}
        self.assertTrue(valid('request', request))
        request['model']['constructs'][0]['mode'] = 'unknown'
        self.assertFalse(valid('request', request))

    def test_request_and_forward_compatibility(self):
        request = {'contract': '1.0', 'method_id': 'x', 'dataset_id': 'd', 'profile': 'neutral', 'roles': {'y': ['x']}, 'options': {}, 'seed': 0, 'future_field': 1}
        self.assertTrue(valid('request', request))
        self.assertFalse(valid('request', {**request, 'seed': -1}))
        self.assertFalse(valid('request', {**request, 'profile': 'unknown'}))
        self.assertFalse(valid('request', {**request, 'contract': '2.0'}))

    def test_error_and_poll_ref(self):
        error = {'code': 'E_FUTURE', 'message_id': 'galat', 'message_en': 'error', 'suggested_actions': [], 'details': {}, 'technical': ''}
        self.assertTrue(valid('job-poll', {'state': 'failed', 'progress': 42, 'stage': 'fit', 'error': error}))
        self.assertFalse(valid('job-poll', {'state': 'failed', 'progress': 101, 'stage': 'fit', 'error': error}))
        self.assertFalse(valid('job-poll', {'state': 'failed', 'progress': 0, 'stage': 'fit', 'error': {}}))

    def test_result_blocks(self):
        result = {'contract': '1.0', 'method_id': 'x', 'profile': 'neutral', 'seed': 1, 'engine_version': 'dev', 'options_effective': {}, 'warnings': [], 'references': [], 'blocks': [{'type': 'text', 'id': 'summary', 'markdown': 'ok'}]}
        self.assertTrue(valid('result', result))
        self.assertTrue(valid('result', {**result, 'blocks': [{'type': 'future_plot', 'id': 'x', 'opaque': {'future': True}}]}))

    def test_request_spatial_weights_are_typed_and_forward_compatible(self):
        request = {'contract': '1.0', 'method_id': 'spatial.model', 'dataset_id': 'd', 'profile': 'neutral',
                   'roles': {}, 'options': {}, 'seed': 0,
                   'spatial': {'weights': {'type': 'knn', 'k': 4, 'future_parameter': True}}}
        self.assertTrue(valid('request', request))
        self.assertFalse(valid('request', {**request, 'spatial': {'weights': {'type': 'unknown'}}}))
        self.assertFalse(valid('request', {**request, 'spatial': {'weights': 'knn'}}))

    def test_numeric_chart_values_allow_null_but_reject_non_numeric_data(self):
        result = {'contract': '1.0', 'method_id': 'x', 'profile': 'neutral', 'seed': 1, 'engine_version': 'dev',
                  'options_effective': {}, 'warnings': [], 'references': [], 'blocks': [
                      {'type': 'chart', 'id': 'plot', 'chart_kind': 'qq', 'title': 'Q-Q',
                       'x_axis': {'label': 'x'}, 'y_axis': {'label': 'y'},
                       'series': [{'name': 's', 'kind': 'points', 'x': [1, 2], 'y': [1.0, None], 'lo': [], 'hi': []}],
                       'annotations': []}]}
        self.assertTrue(valid('result', result))
        block = result['blocks'][0]
        block['series'][0]['y'][0] = 'not-a-number'
        self.assertFalse(valid('result', result))


if __name__ == '__main__':
    unittest.main()
