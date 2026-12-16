import importlib.util
import sys
import unittest
from pathlib import Path
sys.path.insert(0, str(Path(__file__).parent))
spec = importlib.util.spec_from_file_location('run_comparison', Path(__file__).with_name('run_comparison.py'))
runner = importlib.util.module_from_spec(spec)
spec.loader.exec_module(runner)

class MedianTest(unittest.TestCase):
    def test_median_not_mean(self):
        samples = [{'rows': 100000, 'columns': 30, 'duration_ms': x, 'cancel_ms': 2, 'peak_rss_kib': 100} for x in [10, 11, 100]]
        self.assertEqual(runner.median_measurements(samples)['duration_ms'], 11)
    def test_requires_three_valid_samples(self):
        with self.assertRaises(ValueError): runner.median_measurements([])
        with self.assertRaises(ValueError): runner.median_measurements([{}] * 3)

if __name__ == '__main__': unittest.main()
