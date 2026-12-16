import unittest
from check_planned import validate


def record(identity):
    code = 'E_METHOD_NOT_IMPLEMENTED'
    return {'id': identity,
            'validation': {'ok': False, 'issues': [{'severity': 'error', 'slot': None, 'column': None,
                'code': code, 'message_id': 'not available', 'message_en': 'not available', 'fix': None}]},
            'poll': {'state': 'failed', 'progress': 100, 'stage': 'failed',
                'error': {'code': code, 'message_id': 'not available', 'message_en': 'not available',
                          'suggested_actions': [], 'details': {}, 'technical': ''}}}


class PlannedTest(unittest.TestCase):
    def setUp(self):
        self.catalog = {'methods': [{'id': 'planned.a', 'status': 'planned'},
                                    {'id': 'planned.b', 'status': 'planned'},
                                    {'id': 'implemented.c', 'status': 'implemented'}]}
        self.records = [record('planned.a'), record('planned.b')]

    def test_all_planned_ids_are_checked(self):
        self.assertEqual(validate(self.catalog, self.records), [])
        self.assertTrue(any('coverage mismatch' in value for value in validate(self.catalog, self.records[:1])))
        self.assertTrue(any('duplicate' in value for value in validate(self.catalog, self.records + [record('planned.a')])))

    def test_bad_poll_or_validation_cannot_pass(self):
        self.records[0]['poll']['error']['code'] = 'E_UNKNOWN_METHOD'
        self.records[1]['validation']['issues'] = None
        errors = validate(self.catalog, self.records)
        self.assertTrue(any('job must fail' in value for value in errors))
        self.assertTrue(any('validation must report' in value for value in errors))

    def test_nonfinite_progress_is_rejected(self):
        self.records[0]['poll']['progress'] = float('nan')
        self.assertTrue(any('non-finite' in error for error in validate(self.catalog, self.records)))

    def test_empty_planned_catalog_is_honest(self):
        self.assertEqual(validate({'methods': [{'id': 'x', 'status': 'implemented'}]}, []), [])

if __name__ == '__main__': unittest.main()
