import copy
import tempfile
import unittest
import zipfile
from pathlib import Path

import check_project_archive as checker
from make_sforge_variants import create_variants


def fixture():
    binding = {'status': 'matched', 'dataset_id': 'fixture', 'revision': 0, 'row_count': 4, 'column_count': 2}
    opened = {'status': 'opened', 'format': 'sforge', 'format_version': '1.0',
              'project': {'project_id': 'platform-probe'}, 'dataset_binding': binding}
    return {'before': {'revision': 0}, 'after': {'revision': 0}, 'before_rows': [1, 2], 'after_rows': [1, 2], 'saved': {'status': 'saved', 'dataset_binding': copy.deepcopy(binding)},
            'original': opened, 'regular': copy.deepcopy(opened),
            'symlink': {'code': 'E_FILE_FORMAT_UNSUPPORTED'}, 'traversal': {'code': 'E_FILE_FORMAT_UNSUPPORTED'}}


class ProjectArchiveTest(unittest.TestCase):
    def test_checker_and_mutations(self):
        self.assertEqual(checker.validate(fixture()), [])
        for key in ('metadata', 'rows', 'content', 'binding', 'symlink', 'traversal'):
            value = fixture()
            if key == 'metadata': value['after']['revision'] = 1
            if key == 'rows': value['after_rows'][0] = 3
            if key == 'content': value['regular']['project']['project_id'] = 'wrong'
            if key == 'binding': value['original']['dataset_binding']['row_count'] = 5
            if key in ('symlink', 'traversal'): value[key]['code'] = 'E_INTERNAL'
            with self.subTest(key=key): self.assertTrue(checker.validate(value))
        self.assertTrue(checker.validate({}))

    def test_independent_zip_variants(self):
        with tempfile.TemporaryDirectory() as work:
            root = Path(work)
            with zipfile.ZipFile(root / 'original.sforge', 'w') as archive:
                archive.writestr('project.json', b'{"fixture":true}')
            create_variants(root)
            for name, member, kind in [('regular', 'project.json', 0o100000),
                                       ('symlink', 'project.json', 0o120000),
                                       ('traversal', '../project.json', 0o100000)]:
                with zipfile.ZipFile(root / (name + '.sforge')) as archive:
                    self.assertEqual(archive.namelist(), [member])
                    info = archive.infolist()[0]
                    self.assertEqual(info.create_system, 3)
                    self.assertEqual((info.external_attr >> 16) & 0o170000, kind)
                    self.assertEqual(info.compress_type, zipfile.ZIP_STORED)
                    self.assertEqual(archive.read(info), b'{"fixture":true}')


if __name__ == '__main__':
    unittest.main()
