import copy
import unittest
import check_lock_consistency as checker


class LockConsistencyTest(unittest.TestCase):
    def setUp(self):
        self.package = {'name': 'example', 'version': '1.0.0', 'source': 'registry+https://registry.invalid/index', 'checksum': 'a' * 64}
        self.core = {'package': [self.package, {'name': 'local', 'version': '1.0'}]}
        self.harness = {'package': [copy.deepcopy(self.package), {'name': 'harness', 'version': '0.1'}]}

    def test_consistent_subset(self):
        self.assertEqual(checker.validate(self.core, self.harness), 1)

    def test_changed_unpinned_duplicate_and_non_registry_fail(self):
        for mode in ('version', 'checksum', 'missing_checksum', 'duplicate', 'git'):
            value = copy.deepcopy(self.harness)
            if mode == 'version': value['package'][0]['version'] = '2.0.0'
            if mode == 'checksum': value['package'][0]['checksum'] = 'b' * 64
            if mode == 'missing_checksum': del value['package'][0]['checksum']
            if mode == 'duplicate': value['package'].append(copy.deepcopy(value['package'][0]))
            if mode == 'git': value['package'][0]['source'] = 'git+https://example.invalid'
            with self.subTest(mode=mode), self.assertRaises(ValueError): checker.validate(self.core, value)


if __name__ == '__main__': unittest.main()
