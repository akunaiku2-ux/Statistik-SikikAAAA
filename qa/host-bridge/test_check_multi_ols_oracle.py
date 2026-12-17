import tempfile
import unittest
from pathlib import Path
from unittest.mock import patch
import check_multi_ols_oracle as check


class MultiBridgeOracleTest(unittest.TestCase):
    def test_checks_exact_cases_and_propagates_failure(self):
        with tempfile.TemporaryDirectory() as tmp:
            root = Path(tmp)
            for i in range(12):
                (root / f'multi_{i:02}.json').write_text('{}')
            names = {p.name: {'state': 'succeeded'} for p in root.glob('*.json')}
            with patch.object(check, 'compare', return_value={'status': 'pass'}):
                self.assertEqual(len(check.validate(root, names)), 12)
                with self.assertRaises(ValueError): check.validate(root, {})
            with patch.object(check, 'compare', return_value={'status': 'fail'}):
                self.assertTrue(all(x['status'] == 'fail' for x in check.validate(root, names).values()))


if __name__ == '__main__':
    unittest.main()
