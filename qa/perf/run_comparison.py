#!/usr/bin/env python3
"""Run alternating independent process measurements and compare medians."""
import argparse
import json
import statistics
import subprocess
import sys
from pathlib import Path
from compare import compare, valid


def median_measurements(samples):
    if len(samples) < 3:
        raise ValueError('at least three samples required')
    checked = [valid(sample) for sample in samples]
    return {'rows': 100_000, 'columns': 30,
            **{key: statistics.median(sample[key] for sample in checked)
               for key in ('duration_ms', 'cancel_ms', 'peak_rss_kib')}}


def measure(binary):
    process = subprocess.run([str(binary.resolve()), 'performance'], text=True,
                             stdout=subprocess.PIPE, stderr=subprocess.PIPE, timeout=180, check=False)
    if process.returncode:
        raise ValueError(f'probe failed ({process.returncode}): {process.stderr[-2000:]}')
    return valid(json.loads(process.stdout))


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('candidate', type=Path)
    parser.add_argument('--baseline', type=Path)
    parser.add_argument('--output', type=Path, required=True)
    args = parser.parse_args()
    try:
        candidate, baseline = [], []
        for index in range(3):
            # Alternate order to reduce systematic warmup/load bias.
            if args.baseline and index % 2 == 0:
                baseline.append(measure(args.baseline))
            candidate.append(measure(args.candidate))
            if args.baseline and index % 2 == 1:
                baseline.append(measure(args.baseline))
        current = median_measurements(candidate)
        report = {'candidate': {'median': current, 'samples': candidate}, 'baseline': None,
                  'regressions': {}, 'regression_comparison': 'not_run'}
        if args.baseline:
            reference = median_measurements(baseline)
            report['baseline'] = {'median': reference, 'samples': baseline}
            report['regressions'] = compare(current, reference)
            report['regression_comparison'] = 'fail' if report['regressions'] else 'pass'
        args.output.write_text(json.dumps(report, indent=2, allow_nan=False) + '\n')
        print(json.dumps({'candidate_median': current,
                          'baseline_median': report['baseline']['median'] if report['baseline'] else None,
                          'regression_comparison': report['regression_comparison'],
                          'regressions': report['regressions']}, sort_keys=True))
        if report['regression_comparison'] == 'not_run':
            print('No comparable baseline: regression comparison NOT RUN.')
        return int(report['regression_comparison'] == 'fail')
    except (OSError, ValueError, TypeError, subprocess.TimeoutExpired) as exc:
        print(f'Performance comparison failed: {exc}', file=sys.stderr)
        return 1


if __name__ == '__main__':
    sys.exit(main())
