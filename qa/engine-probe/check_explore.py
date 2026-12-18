#!/usr/bin/env python3
"""Compare real exploratory job output with independent base-R fixtures."""
import argparse
import json
import math
import re
import subprocess
import sys
from pathlib import Path

KEYS = (
    'n', 'missing', 'mean', 'sample_std_dev', 'standard_error_mean',
    'min', 'q1', 'median', 'q3', 'max', 'iqr', 'skewness', 'kurtosis',
    'skewness_standard_error', 'kurtosis_standard_error',
    'mean_ci95_low', 'mean_ci95_high',
)
COLUMNS = ('variable', *KEYS)


def select_cases(fixtures, requested):
    """Select all explore fixtures or only explicitly named explore files."""
    if requested is None:
        return sorted(fixtures.glob('explore_*.json'))
    if not requested or len(requested) != len(set(requested)):
        raise ValueError('explicit explore cases must be nonempty and unique')
    cases = []
    for name in requested:
        if Path(name).name != name or not re.fullmatch(r'explore_[0-9]+\.json', name):
            raise ValueError(f'invalid explicit explore fixture name: {name}')
        case = fixtures / name
        if not case.is_file():
            raise ValueError(f'explicit explore fixture is missing: {name}')
        cases.append(case)
    return cases


def finite(value):
    if isinstance(value, bool) or not isinstance(value, (int, float)):
        return False
    try:
        return math.isfinite(value)
    except OverflowError:
        return False


def validate_histogram(result, expected_n):
    charts = [block for block in result['blocks']
              if block.get('type') == 'chart' and block.get('id') == 'descriptives.explore.histogram.0']
    if len(charts) != 1:
        raise ValueError('expected exactly one exploratory histogram')
    chart = charts[0]
    if chart.get('chart_kind') != 'generic' or not isinstance(chart.get('title'), str):
        raise ValueError('invalid histogram identity')
    if not isinstance(chart.get('x_axis'), dict) or not isinstance(chart['x_axis'].get('label'), str):
        raise ValueError('missing histogram x-axis label')
    if not isinstance(chart.get('y_axis'), dict) or not isinstance(chart['y_axis'].get('label'), str):
        raise ValueError('missing histogram y-axis label')
    series = chart.get('series')
    if not isinstance(series, list) or len(series) != 1:
        raise ValueError('expected one histogram series')
    bars = series[0]
    if bars.get('kind') != 'bars' or not isinstance(bars.get('name'), str):
        raise ValueError('histogram must be a named bar series')
    x, y = bars.get('x'), bars.get('y')
    if not isinstance(x, list) or not isinstance(y, list) or not x or len(x) != len(y):
        raise ValueError('histogram x/y arrays must have equal nonzero length')
    if any(not finite(value) for value in x) or any(not finite(value) or value < 0 for value in y):
        raise ValueError('histogram contains invalid coordinates or counts')
    if not isinstance(bars.get('lo'), list) or not isinstance(bars.get('hi'), list):
        raise ValueError('histogram series must include lo/hi arrays')
    if not isinstance(chart.get('annotations'), list):
        raise ValueError('histogram annotations must be an array')
    if not math.isclose(sum(y), expected_n, rel_tol=0, abs_tol=1e-10):
        raise ValueError('histogram counts do not sum to N')


def compare(fixture, poll):
    try:
        if fixture['method_id'] != 'general.descriptives.explore' or fixture['request']['method_id'] != fixture['method_id']:
            raise ValueError('fixture method mismatch')
        if fixture['request']['roles'] != {'variables': ['z']} or fixture['request']['options'] != {}:
            raise ValueError('fixture request differs from the supported adapter')
        data = fixture['dataset']['columns']['z']
        if not isinstance(data, list) or len(data) < 4 or any(v is not None and not finite(v) for v in data):
            raise ValueError('invalid input data')
        expected, tolerance = fixture['expected'], fixture['tolerance']
        if set(expected) != set(KEYS):
            raise ValueError('fixture expected fields mismatch')
        if any(not finite(expected[k]) for k in KEYS):
            raise ValueError('non-finite expected value')
        if any(not finite(tolerance[k]) or tolerance[k] < 0 for k in ('abs', 'rel')):
            raise ValueError('invalid tolerance')
        if expected['n'] != sum(v is not None for v in data) or expected['missing'] != sum(v is None for v in data):
            raise ValueError('fixture count does not match data')
        if not isinstance(poll, dict) or poll.get('state') != 'succeeded':
            raise ValueError('job did not succeed')
        result = poll['result']
        if result['method_id'] != fixture['method_id']:
            raise ValueError('result method mismatch')
        if result.get('options_effective', {}).get('histogram_bins') != 8:
            raise ValueError('explore must use the documented default of eight histogram bins')
        tables = [block for block in result['blocks']
                  if block.get('type') == 'table' and block.get('id') == 'descriptives.explore']
        if len(tables) != 1:
            raise ValueError('expected exactly one exploratory table')
        table = tables[0]
        columns = [col['key'] for col in table['columns']]
        if len(columns) != len(set(columns)) or set(columns) != set(COLUMNS):
            raise ValueError('missing, extra, or duplicate exploratory columns')
        rows = table['rows']
        if len(rows) != 1 or not isinstance(rows[0], list) or len(rows[0]) != len(columns):
            raise ValueError('expected exactly one complete exploratory row')
        values = dict(zip(columns, rows[0]))
        if values['variable'] != 'z':
            raise ValueError('wrong variable')
        validate_histogram(result, expected['n'])
        differences = {}
        for key in KEYS:
            actual, reference = values[key], expected[key]
            if not finite(actual):
                differences[key] = {'actual': None, 'expected': reference, 'reason': 'invalid number'}
                continue
            delta = abs(actual - reference)
            bound = tolerance['abs'] + tolerance['rel'] * abs(reference)
            if not finite(delta) or not finite(bound):
                differences[key] = {'actual': actual, 'expected': reference, 'reason': 'numeric overflow'}
            elif delta > bound:
                differences[key] = {'actual': actual, 'expected': reference, 'delta': delta, 'tolerance': bound}
        return {'status': 'fail' if differences else 'pass', 'differences': differences}
    except (AttributeError, KeyError, TypeError, ValueError, IndexError) as exc:
        return {'status': 'fail', 'reason': str(exc)}


def catalog_allows_skip(path):
    """Return True only for an honestly planned method; reject invalid catalogs."""
    catalog = json.loads(path.read_text(), parse_constant=lambda value: (_ for _ in ()).throw(ValueError(f'invalid JSON: {value}')))
    if not isinstance(catalog, dict) or not isinstance(catalog.get('methods'), list):
        raise ValueError('invalid engine catalog')
    matches = [method for method in catalog['methods']
               if isinstance(method, dict) and method.get('id') == 'general.descriptives.explore']
    if len(matches) != 1 or matches[0].get('status') not in ('planned', 'implemented'):
        raise ValueError('explore must occur exactly once with a valid catalog status')
    return matches[0]['status'] == 'planned'


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('probe', type=Path)
    parser.add_argument('fixtures', type=Path)
    parser.add_argument('--output', type=Path, required=True)
    parser.add_argument('--cases', nargs='+', metavar='FIXTURE_NAME',
                        help='Run only these explicitly named explore fixtures; default is the complete set')
    parser.add_argument('--catalog', type=Path,
                        help='Skip only when the real catalog marks explore planned; invalid catalogs fail')
    args = parser.parse_args()
    try:
        cases = select_cases(args.fixtures, args.cases)
        if args.catalog is not None and catalog_allows_skip(args.catalog):
            print('Explore is planned in the real catalog; numerical oracle NOT RUN.')
            return 0
    except (OSError, ValueError) as exc:
        print(f'Explore fixture/catalog selection failed: {exc}', file=sys.stderr)
        return 1
    if not cases:
        print('No explore fixtures found', file=sys.stderr)
        return 1
    reports = {}
    for case in cases:
        try:
            fixture = json.loads(case.read_text(), parse_constant=lambda v: (_ for _ in ()).throw(ValueError(f'invalid JSON: {v}')))
            process = subprocess.run([str(args.probe.resolve()), 'run-fixture', str(case.resolve())],
                                     input=json.dumps(fixture['request'], allow_nan=False), text=True,
                                     capture_output=True, timeout=20, check=False)
            if process.returncode:
                reports[case.name] = {'status': 'fail', 'reason': process.stderr[-2000:]}
            else:
                poll = json.loads(process.stdout, parse_constant=lambda v: (_ for _ in ()).throw(ValueError(f'invalid JSON: {v}')))
                reports[case.name] = compare(fixture, poll)
        except (subprocess.TimeoutExpired, KeyError, TypeError, ValueError, OSError) as exc:
            reports[case.name] = {'status': 'fail', 'reason': str(exc)}
    args.output.write_text(json.dumps(reports, indent=2, allow_nan=False) + '\n')
    failed = sum(item['status'] != 'pass' for item in reports.values())
    print(f'Explore/R: {len(reports)-failed}/{len(reports)} passed; report: {args.output}')
    for name, report in reports.items():
        if report['status'] != 'pass':
            print(f'{name}: {json.dumps(report, allow_nan=False)}')
    return int(failed != 0)


if __name__ == '__main__':
    sys.exit(main())
