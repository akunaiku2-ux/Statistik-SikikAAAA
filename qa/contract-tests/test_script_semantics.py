import copy
import unittest
import check_script_semantics as checker


def fixture():
    def error(code):
        return {'code': code, 'message_id': 'error', 'message_en': 'error',
                'suggested_actions': [], 'details': {}, 'technical': ''}
    commands = [{'command_index': i, 'source_line': line, 'method_id': method, 'options_effective': {}}
                for i, line, method in checker.COMMANDS]
    blocks = [{'type': 'table', 'id': f'script_command_{i}_table', 'title': 'table',
               'columns': [], 'rows': [], 'notes': [], 'command_index': i, 'source_line': line,
               'method_id': method} for i, line, method in checker.COMMANDS]
    blocks[0].update({'id': 'script_command_1_descriptives.summary',
                      'columns': [{'key': k, 'label': k, 'align': 'left', 'format': 'text', 'decimals': 0} for k in ('variable', 'n', 'mean')],
                      'rows': [['x', 4, 2.5]]})
    blocks[1].update({'id': 'script_command_2_ols.coefficients',
                      'columns': [{'key': k, 'label': k, 'align': 'left', 'format': 'text', 'decimals': 0} for k in ('term', 'estimate')],
                      'rows': [['(Intercept)', 1.0], ['x', 1.9]]})
    result = {'contract': '1.0', 'method_id': 'script.run.stata', 'profile': 'neutral', 'seed': 0,
              'engine_version': 'test', 'options_effective': {'commands': commands},
              'warnings': [], 'blocks': blocks, 'references': []}
    rows = {'dataset_id': 'fixture', 'revision': 0, 'offset': 0, 'row_count': 4,
            'columns': [{'index': i, 'name': n, 'values': v, 'user_missing_flags': [False] * 4}
                        for i, (n, v) in enumerate([('x', [1, 2, 3, 4]), ('y', [3, 5, 6, 9])])]}
    return {'before': rows, 'after_success': copy.deepcopy(rows), 'after_failure': copy.deepcopy(rows),
            'success': {'state': 'succeeded', 'progress': 100, 'stage': 'complete', 'result': result},
            'failure': {'state': 'failed', 'progress': 100, 'stage': 'failed', 'error': error('E_ERROR')},
            'parse_error': error('E_INVALID_REQUEST')}


class ScriptSemanticsTest(unittest.TestCase):
    def test_valid(self):
        self.assertEqual(checker.validate(fixture()), [])

    def test_numeric_mutation_and_missing_table_are_rejected(self):
        for index, row, col, value in [(0, 0, 2, 2.6), (1, 1, 1, 2.0), (1, 0, 1, True)]:
            item = fixture()
            item['success']['result']['blocks'][index]['rows'][row][col] = value
            self.assertTrue(checker.validate(item))
        item = fixture()
        item['success']['result']['blocks'][0]['id'] = 'script_command_1_wrong'
        self.assertTrue(any('exactly one' in error for error in checker.validate(item)))

    def test_duplicate_rows_and_columns_are_rejected(self):
        item = fixture()
        block = item['success']['result']['blocks'][1]
        block['rows'].append(block['rows'][0][:])
        self.assertTrue(any('duplicate' in error for error in checker.validate(item)))
        item = fixture()
        item['success']['result']['blocks'][0]['columns'][2]['key'] = 'n'
        self.assertTrue(any('duplicate' in error for error in checker.validate(item)))

    def test_read_only_includes_revision(self):
        value = fixture()
        value['after_failure']['revision'] += 1
        self.assertTrue(any('revision' in error for error in checker.validate(value)))

    def test_no_partial_result(self):
        value = fixture()
        value['failure']['result'] = value['success']['result']
        self.assertTrue(any('partial' in error for error in checker.validate(value)))

    def test_provenance_and_order(self):
        value = fixture()
        value['success']['result']['blocks'].reverse()
        self.assertTrue(any('order' in error for error in checker.validate(value)))
        value = fixture()
        value['success']['result']['options_effective']['commands'][1]['source_line'] = 2
        self.assertTrue(any('metadata' in error for error in checker.validate(value)))

    def test_missing_command_block(self):
        value = fixture()
        value['success']['result']['blocks'].pop()
        self.assertTrue(any('both commands' in error for error in checker.validate(value)))

    def test_wrong_parse_error_and_malformed_input(self):
        value = fixture()
        value['parse_error']['code'] = 'E_OTHER'
        self.assertTrue(any('synchronously' in error for error in checker.validate(value)))
        self.assertTrue(checker.validate([]))
        self.assertTrue(checker.validate({}))


if __name__ == '__main__':
    unittest.main()
