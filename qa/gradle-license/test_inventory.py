import copy
import importlib.util
import sys
import unittest
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
sys.path.insert(0, str(ROOT / 'scripts'))
spec = importlib.util.spec_from_file_location('gradle_inventory', ROOT / 'scripts/render_gradle_inventory.py')
module = importlib.util.module_from_spec(spec)
spec.loader.exec_module(module)


def report():
    return {'scope': 'Resolved Gradle releaseRuntimeClasspath; POM declarations only',
            'complete_distribution_audit': False, 'findings': [], 'components': [
                {'component': 'z:b:2', 'parent_depth': 1, 'licenses': [{'spdx': 'MIT'}]},
                {'component': 'a:b:1', 'parent_depth': 0, 'licenses': [{'spdx': 'Apache-2.0'}]}]}


class InventoryTest(unittest.TestCase):
    def test_sorted_with_explicit_limitations(self):
        result = module.render(report())
        self.assertIn('Not a complete distribution audit or license-text bundle', result)
        self.assertLess(result.index('`a:b:1`'), result.index('`z:b:2`'))
        self.assertIn('MIT', result)

    def test_only_verified_jna_selection_is_rendered(self):
        value = report()
        value['components'][0] = {'component': 'net.java.dev.jna:jna:5.18.1', 'parent_depth': 0,
                                  'licenses': [{'name': 'Apache License, Version 2.0', 'spdx': 'Apache-2.0'},
                                               {'name': 'LGPL-2.1-or-later', 'spdx': None}],
                                  'selected_license': 'Apache-2.0'}
        self.assertIn('Apache-2.0 selected', module.render(value))
        value['components'][0]['component'] = 'net.java.dev.jna:jna:5.18.0'
        with self.assertRaises(ValueError): module.render(value)

    def test_fail_closed(self):
        for mutation in ('findings', 'scope', 'complete', 'empty', 'duplicate', 'unknown', 'injection', 'depth'):
            value = copy.deepcopy(report())
            if mutation == 'findings': value['findings'] = [{'reason': 'bad'}]
            if mutation == 'scope': value['scope'] = 'all APKs'
            if mutation == 'complete': value['complete_distribution_audit'] = True
            if mutation == 'empty': value['components'] = []
            if mutation == 'duplicate': value['components'].append(value['components'][0])
            if mutation == 'unknown': value['components'][0]['licenses'][0]['spdx'] = 'GPL-3.0-only'
            if mutation == 'injection': value['components'][0]['component'] = 'a:b:1|\n# hello'
            if mutation == 'depth': value['components'][0]['parent_depth'] = True
            with self.subTest(mutation=mutation), self.assertRaises(ValueError):
                module.render(value)


if __name__ == '__main__': unittest.main()
