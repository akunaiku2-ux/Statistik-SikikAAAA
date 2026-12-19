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
        for dtype in ('f64', 'i64', 'str', 'bool', 'date', 'datetime'):
            typed_column = {**column, 'dtype': dtype}
            typed_column['measure'] = 'nominal'
            self.assertTrue(valid('dataset-info', {**dataset, 'columns': [typed_column]}))
        self.assertFalse(valid('dataset-info', {**dataset, 'columns': [{**column, 'dtype': 'float'}]}))
        self.assertFalse(valid('dataset-info', {**dataset, 'columns': [{**column, 'measure': 'ratio'}]}))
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
        standard_codes = ('E_INVALID_REQUEST', 'E_UNKNOWN_METHOD', 'E_METHOD_NOT_IMPLEMENTED', 'E_DATASET_NOT_FOUND',
                          'E_FILE_FORMAT_UNSUPPORTED', 'E_FILE_IO', 'E_TYPE_MISMATCH', 'E_ZERO_VARIANCE',
                          'E_SINGULAR_MATRIX', 'E_NOT_ENOUGH_OBS', 'E_NO_CONVERGENCE', 'E_CANCELLED', 'E_INTERNAL')
        for code in standard_codes:
            self.assertTrue(valid('error', {**error, 'code': code}), code)
        self.assertFalse(valid('error', {**error, 'message_en': 3}))
        self.assertFalse(valid('error', {key: value for key, value in error.items() if key != 'technical'}))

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

    def test_all_charter_result_block_shapes_and_reference_metadata(self):
        result = {'contract': '1.0', 'method_id': 'sem.pls.pls_sem', 'profile': 'smartpls', 'seed': 4,
                  'engine_version': '1.2.3', 'options_effective': {'bootstrap': 500},
                  'warnings': [{'code': 'W_NOTE', 'message_id': 'catatan', 'message_en': 'note'}],
                  'references': [{'id': 'r1', 'citation_text': 'Example', 'doi': None, 'url': None,
                                  'why_id': 'alasan', 'why_en': 'reason', 'verified': False}],
                  'blocks': [
                      {'type': 'table', 'id': 't', 'title': 'Results',
                       'columns': [{'key': 'estimate', 'label': 'Estimate', 'align': 'right',
                                    'format': 'num', 'decimals': 3}],
                       'rows': [[1.2], [None]], 'notes': ['Null means unavailable']},
                      {'type': 'chart', 'id': 'c', 'chart_kind': 'generic', 'title': 'Chart',
                       'x_axis': {'label': 'x'}, 'y_axis': {'label': 'y'},
                       'series': [{'name': 's', 'kind': 'band', 'x': ['A', 'B'], 'y': [1.0, None],
                                   'lo': [0.8, None], 'hi': [1.2, None]}], 'annotations': []},
                      {'type': 'text', 'id': 'txt', 'markdown': 'Interpretation'},
                      {'type': 'model_result', 'id': 'm', 'node_stats': {'A': {'r2': 0.7, 'q2': None}},
                       'edge_stats': {'A->B': {'beta': 0.4, 'se': 0.1, 't': 4.0, 'p': 0.01,
                                               'ci_lo': 0.2, 'ci_hi': 0.6, 'f2': 0.12}}, 'flags': {}}]}
        self.assertTrue(valid('result', result))
        malformed = json.loads(json.dumps(result))
        malformed['blocks'][0]['columns'][0]['format'] = 'binary'
        self.assertFalse(valid('result', malformed))
        malformed = json.loads(json.dumps(result))
        malformed['blocks'][1]['series'][0]['lo'][0] = 'not-a-number'
        self.assertFalse(valid('result', malformed))
        malformed = json.loads(json.dumps(result))
        malformed['references'][0]['verified'] = 'yes'
        self.assertFalse(valid('result', malformed))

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
