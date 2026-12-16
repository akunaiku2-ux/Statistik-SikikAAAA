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
        self.assertFalse(valid('result', {**result, 'blocks': [{'type': 'unknown', 'id': 'x'}]}))


if __name__ == '__main__':
    unittest.main()
