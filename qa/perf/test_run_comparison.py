import importlib.util
import sys
import json
import subprocess
import tempfile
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

    def test_cli_compares_medians_and_fails_regression(self):
        with tempfile.TemporaryDirectory() as temporary:
            root = Path(temporary)
            def fake(name, duration):
                path = root / name
                data = {'rows': 100000, 'columns': 30, 'duration_ms': duration, 'cancel_ms': 2, 'peak_rss_kib': 100}
                path.write_text('#!/usr/bin/env python3\nprint(' + repr(json.dumps(data)) + ')\n')
                path.chmod(0o755)
                return path
            candidate, baseline, output = fake('candidate', 140), fake('baseline', 100), root / 'report.json'
            process = subprocess.run([sys.executable, str(Path(__file__).with_name('run_comparison.py')), str(candidate), '--baseline', str(baseline), '--output', str(output)], capture_output=True, text=True)
            self.assertNotEqual(process.returncode, 0, process.stdout)
            report = json.loads(output.read_text())
            self.assertEqual(report['regression_comparison'], 'fail')
            self.assertEqual(len(report['candidate']['samples']), 3)
            self.assertIn('duration_ms', report['regressions'])
    def test_cli_no_baseline_is_explicit(self):
        with tempfile.TemporaryDirectory() as temporary:
            root = Path(temporary)
            probe, output = root / 'probe', root / 'report.json'
            data = {'rows': 100000, 'columns': 30, 'duration_ms': 100, 'cancel_ms': 2, 'peak_rss_kib': 100}
            probe.write_text('#!/usr/bin/env python3\nprint(' + repr(json.dumps(data)) + ')\n')
            probe.chmod(0o755)
            process = subprocess.run([sys.executable, str(Path(__file__).with_name('run_comparison.py')), str(probe), '--output', str(output)], capture_output=True, text=True)
            self.assertEqual(process.returncode, 0, process.stderr)
            self.assertEqual(json.loads(output.read_text())['regression_comparison'], 'not_run')
            self.assertIn('NOT RUN', process.stdout)

if __name__ == '__main__': unittest.main()
