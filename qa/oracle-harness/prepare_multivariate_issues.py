#!/usr/bin/env python3
"""Validate multivariable OLS numeric discrepancies and prepare a bounded issue."""
import json
import re
import sys
from pathlib import Path

from prepare_regression_issues import MAX_REPORT, prepare


def convert(report):
    if not isinstance(report, dict) or len(report) > 20:
        raise ValueError('invalid report')
    cases = []
    for name, case in report.items():
        if name == '_fixture_set':
            continue
        if not isinstance(name, str) or not re.fullmatch(r'multi_[0-9]{2}\.json', name) or not isinstance(case, dict):
            raise ValueError('invalid case identity')
        if case.get('status') not in ('pass', 'fail') or not isinstance(case.get('differences'), dict) or not isinstance(case.get('errors'), list):
            raise ValueError('invalid case status')
        differences = []
        for key, d in case['differences'].items():
            if not isinstance(d, dict):
                raise ValueError('invalid difference')
            differences.append({'key': key, 'actual': d.get('actual'), 'expected': d.get('expected'),
                                'difference': d.get('absolute_difference'), 'tolerance': d.get('tolerance')})
        if case['status'] == 'pass' and (differences or case['errors']):
            raise ValueError('pass has errors or differences')
        cases.append({'method_id': 'general.reg.ols', 'fixture': f'general.reg.ols/{name}',
                      'status': case['status'], 'differences': differences})
    return {'schema': 'statforge.rust-oracle-report.v1', 'cases': cases}


def main():
    try:
        report_path, fixture_root, output = map(Path, sys.argv[1:4])
        sha, url = sys.argv[4:6]
        if report_path.stat().st_size > MAX_REPORT:
            raise ValueError('oversized report')
        raw = json.loads(report_path.read_text(encoding='utf-8'), parse_constant=lambda x: (_ for _ in ()).throw(ValueError(x)))
        issues = prepare(convert(raw), fixture_root, sha, url)
        if output.exists() or output.is_symlink():
            raise ValueError('output directory already exists')
        output.mkdir(parents=True)
        for method, body in issues.items():
            (output / f'{method}.md').write_text(body, encoding='utf-8')
    except (IndexError, OSError, ValueError, TypeError, KeyError, OverflowError) as exc:
        print(f'Multivariable issue preparation failed: {exc}', file=sys.stderr)
        return 1
    print(f'Prepared {len(issues)} multivariable numerical issue(s); structural errors are not numeric claims.')
    return 0


if __name__ == '__main__':
    sys.exit(main())
