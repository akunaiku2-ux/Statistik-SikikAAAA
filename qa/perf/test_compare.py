import importlib.util
import unittest
from pathlib import Path
spec = importlib.util.spec_from_file_location('perf_compare', Path(__file__).with_name('compare.py'))
perf = importlib.util.module_from_spec(spec)
spec.loader.exec_module(perf)

class PerformanceTest(unittest.TestCase):
    def setUp(self):
        self.data = {'rows': 100000, 'columns': 30, 'duration_ms': 100.0, 'cancel_ms': 2.0, 'peak_rss_kib': 20000}
    def test_baseline_threshold(self):
        self.assertFalse(perf.compare({**self.data, 'duration_ms': 125.0}, self.data))
        self.assertIn('duration_ms', perf.compare({**self.data, 'duration_ms': 125.1}, self.data))
        self.assertIn('peak_rss_kib', perf.compare({**self.data, 'peak_rss_kib': 25001}, self.data))
    def test_reject_invalid_or_slow_cancellation(self):
        for replacement in ({'duration_ms': float('nan')}, {'peak_rss_kib': 0}, {'cancel_ms': 1001}, {'rows': 1}, {'duration_ms': True}):
            with self.assertRaises(ValueError): perf.valid({**self.data, **replacement})
    def test_exact_cancellation_limit(self):
        perf.valid({**self.data, 'cancel_ms': 1000})

if __name__ == '__main__': unittest.main()
