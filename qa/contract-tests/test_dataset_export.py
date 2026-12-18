import copy
import unittest

import check_dataset_export as checker
from test_dataset_split import fixture as base_fixture


def fixture():
    info = copy.deepcopy(base_fixture(True)['initial'])
    info.update(name='Export probe', n_rows=4, n_cols=2)
    info['columns'][0].update(name='text', n_missing=1)
    info['columns'][1].update(name='value', n_missing=1)
    result = {'before': info, 'after': copy.deepcopy(info),
              'blocked': {'code':'E_FILE_IO', 'message_id':'io', 'message_en':'io',
                          'suggested_actions':[], 'details':{}, 'technical':''},
              'marker':'preserve', 'entries':['blocked.csv','export.csv','export.tsv']}
    for kind, content in checker.EXPECTED.items():
        result[kind] = {'dataset_id':'fixture', 'format':kind, 'path':f'/tmp/probe/export.{kind}',
                        'revision':0, 'bytes_written':len(content.encode('utf-8'))}
        result[f'{kind}_text'] = content
    return result


class ExportContractTest(unittest.TestCase):
    def test_valid(self):
        self.assertEqual(checker.validate(fixture()), [])

    def test_mutations_are_rejected(self):
        for change in ('csv', 'tsv', 'bytes', 'format', 'path', 'error', 'marker', 'temp', 'state', 'bool'):
            value = fixture()
            if change == 'csv': value['csv_text'] = value['csv_text'].replace('\r\n', '\n')
            if change == 'tsv': value['tsv_text'] = value['tsv_text'].replace('""', '')
            if change == 'bytes': value['csv']['bytes_written'] += 1
            if change == 'format': value['csv']['format'] = 'tsv'
            if change == 'path': value['csv']['path'] = '/tmp/other.csv'
            if change == 'error': value['blocked']['code'] = 'E_INTERNAL'
            if change == 'marker': value['marker'] = 'changed'
            if change == 'temp': value['entries'].append('blocked.csv.tmp-leak')
            if change == 'state': value['after']['revision'] = 1
            if change == 'bool': value['csv']['bytes_written'] = True
            with self.subTest(change=change): self.assertTrue(checker.validate(value))
        self.assertTrue(checker.validate({}))


if __name__ == '__main__':
    unittest.main()
