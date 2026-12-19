#!/usr/bin/env python3
"""Compare direct engine frequency and crosstab results with explicit R fixtures."""
import argparse
import json
import math
import re
import subprocess
import sys
from pathlib import Path

FREQUENCIES = 'general.descriptives.frequencies'
ASSOCIATION = 'general.crosstabs.association'


def finite(value):
    return isinstance(value, (int, float)) and not isinstance(value, bool) and math.isfinite(value)


def _table(result, table_id):
    if not isinstance(result, dict) or not isinstance(result.get('blocks'), list):
        raise ValueError('result blocks must be an array')
    matches = [block for block in result['blocks']
               if isinstance(block, dict) and block.get('type') == 'table' and block.get('id') == table_id]
    if len(matches) != 1:
        raise ValueError(f'expected exactly one {table_id} table')
    table = matches[0]
    columns = table.get('columns')
    rows = table.get('rows')
    if not isinstance(columns, list) or not isinstance(rows, list):
        raise ValueError(f'{table_id} table columns and rows must be arrays')
    keys = [column.get('key') if isinstance(column, dict) else None for column in columns]
    if any(not isinstance(key, str) or not key for key in keys) or len(set(keys)) != len(keys):
        raise ValueError(f'{table_id} table has invalid or duplicate column keys')
    if any(not isinstance(row, list) or len(row) != len(keys) for row in rows):
        raise ValueError(f'{table_id} table has malformed rows')
    return keys, rows


def _within(actual, expected, tolerance):
    return finite(actual) and finite(expected) and finite(tolerance.get('abs')) and finite(tolerance.get('rel')) \
        and tolerance['abs'] >= 0 and tolerance['rel'] >= 0 \
        and abs(actual - expected) <= tolerance['abs'] + tolerance['rel'] * abs(expected)


def compare_frequencies(fixture, poll):
    if fixture.get('method_id') != FREQUENCIES or fixture.get('request', {}).get('method_id') != FREQUENCIES:
        raise ValueError('fixture method mismatch')
    roles = fixture['request'].get('roles')
    if not isinstance(roles, dict) or len(roles.get('variables', [])) != 1:
        raise ValueError('frequency fixture must request exactly one variable')
    variable = roles['variables'][0]
    data = fixture.get('dataset', {}).get('columns', {}).get(variable)
    if not isinstance(data, list) or not data or any(not isinstance(value, str) for value in data):
        raise ValueError('frequency fixture must contain nonempty string categories')
    categories = sorted(set(data))
    expected = fixture.get('expected')
    expected_keys = {f'frequency_{i}' for i in range(1, len(categories) + 1)}
    if not isinstance(expected, dict) or set(expected) != expected_keys:
        raise ValueError('frequency fixture expected fields do not match categories')
    input_counts = [data.count(category) for category in categories]
    if any(not finite(expected[f'frequency_{index}'])
           or not _within(expected[f'frequency_{index}'], count, {'abs': 0.0, 'rel': 0.0})
           for index, count in enumerate(input_counts, start=1)):
        raise ValueError('frequency fixture reference counts do not match input data')
    tolerance = fixture.get('tolerance')
    if not isinstance(tolerance, dict):
        raise ValueError('frequency fixture tolerance is missing')
    if not isinstance(poll, dict) or poll.get('state') != 'succeeded':
        raise ValueError('frequency job did not succeed')
    result = poll.get('result')
    if not isinstance(result, dict) or result.get('method_id') != FREQUENCIES:
        raise ValueError('frequency result method mismatch')
    keys, rows = _table(result, 'descriptives.frequencies.1')
    if 'value' not in keys or 'frequency' not in keys:
        raise ValueError('frequency table is missing value/frequency columns')
    value_ix, count_ix = keys.index('value'), keys.index('frequency')
    actual_categories = [row[value_ix] for row in rows]
    actual_counts = [row[count_ix] for row in rows]
    if actual_categories != categories:
        raise ValueError('frequency categories differ from fixture input')
    if len(actual_counts) != len(expected) or any(
        not _within(actual, expected[f'frequency_{index}'], tolerance)
        for index, actual in enumerate(actual_counts, start=1)
    ):
        raise ValueError('frequency counts differ from independent fixture values')
    return {'status': 'pass', 'categories': len(categories), 'counts': actual_counts}


def compare_association(fixture, poll):
    if fixture.get('method_id') != ASSOCIATION or fixture.get('request', {}).get('method_id') != ASSOCIATION:
        raise ValueError('fixture method mismatch')
    roles = fixture['request'].get('roles')
    if not isinstance(roles, dict) or set(roles) != {'rows', 'columns'} \
            or any(not isinstance(roles[key], list) or len(roles[key]) != 1 for key in ('rows', 'columns')):
        raise ValueError('association fixture must request one row and one column variable')
    expected = fixture.get('expected')
    expected_keys = {'pearson_statistic', 'pearson_df', 'pearson_p_value'}
    if not isinstance(expected, dict) or set(expected) != expected_keys:
        raise ValueError('association fixture expected fields mismatch')
    if not all(finite(expected[key]) for key in expected_keys):
        raise ValueError('association fixture has non-finite expected values')
    tolerance = fixture.get('tolerance')
    if not isinstance(tolerance, dict):
        raise ValueError('association fixture tolerance is missing')
    if not isinstance(poll, dict) or poll.get('state') != 'succeeded':
        raise ValueError('association job did not succeed')
    result = poll.get('result')
    if not isinstance(result, dict) or result.get('method_id') != ASSOCIATION:
        raise ValueError('association result method mismatch')
    keys, rows = _table(result, 'crosstabs.association')
    required = {'statistic', 'value', 'df', 'p_value'}
    if not required.issubset(keys):
        raise ValueError('association statistics table is missing required columns')
    cells = [dict(zip(keys, row)) for row in rows if row[keys.index('statistic')] == 'Pearson chi-square']
    if len(cells) != 1:
        raise ValueError('expected exactly one Pearson chi-square statistic')
    pearson = cells[0]
    actual = {'pearson_statistic': pearson['value'], 'pearson_df': pearson['df'],
              'pearson_p_value': pearson['p_value']}
    if not all(_within(actual[key], expected[key], tolerance) for key in expected_keys):
        raise ValueError(f'Pearson association values differ from fixture: {actual}')
    return {'status': 'pass', 'values': actual}


def compare(fixture, poll, method):
    try:
        if method == FREQUENCIES:
            return compare_frequencies(fixture, poll)
        if method == ASSOCIATION:
            return compare_association(fixture, poll)
        raise ValueError(f'unsupported method: {method}')
    except (AttributeError, KeyError, TypeError, ValueError, IndexError, OverflowError) as exc:
        return {'status': 'fail', 'reason': str(exc)}


def select_cases(directory, method, requested):
    prefix = 'frequency' if method == FREQUENCIES else 'association' if method == ASSOCIATION else None
    if prefix is None:
        raise ValueError(f'unsupported method: {method}')
    if requested is None:
        return sorted(directory.glob(f'{prefix}_*.json'))
    if not requested or len(requested) != len(set(requested)):
        raise ValueError('explicit fixture cases must be nonempty and unique')
    cases = []
    for name in requested:
        if Path(name).name != name or not re.fullmatch(rf'{prefix}_[0-9]+\.json', name):
            raise ValueError(f'invalid explicit fixture name: {name}')
        path = directory / name
        if not path.is_file():
            raise ValueError(f'explicit fixture is missing: {name}')
        cases.append(path)
    return cases


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('probe', type=Path)
    parser.add_argument('fixtures', type=Path)
    parser.add_argument('--method', required=True, choices=(FREQUENCIES, ASSOCIATION))
    parser.add_argument('--output', type=Path, required=True)
    parser.add_argument('--catalog', type=Path,
                        help='Skip numerical comparison when this method is explicitly planned')
    parser.add_argument('--cases', nargs='+', metavar='FIXTURE_NAME')
    args = parser.parse_args()
    try:
        cases = select_cases(args.fixtures, args.method, args.cases)
        if args.catalog is not None:
            catalog = json.loads(args.catalog.read_text(), parse_constant=lambda value: (_ for _ in ()).throw(ValueError(f'invalid JSON: {value}')))
            methods = catalog.get('methods') if isinstance(catalog, dict) else None
            matches = [item for item in methods if isinstance(item, dict) and item.get('id') == args.method] if isinstance(methods, list) else []
            if len(matches) != 1 or matches[0].get('status') not in ('implemented', 'planned'):
                raise ValueError('method must occur exactly once with a valid status in the engine catalog')
            if matches[0]['status'] == 'planned':
                args.output.write_text(json.dumps({'scope': 'numerical comparison not run', 'status': 'not_implemented'}, indent=2) + '\n', encoding='utf-8')
                print(f'{args.method}: NOT RUN because the catalog marks it planned')
                return 0
    except (OSError, ValueError) as exc:
        print(f'Fixture/catalog selection failed: {exc}', file=sys.stderr)
        return 1
    if not cases:
        print('No fixture cases found', file=sys.stderr)
        return 1
    reports = {}
    for case in cases:
        try:
            fixture = json.loads(case.read_text(), parse_constant=lambda value: (_ for _ in ()).throw(ValueError(f'invalid JSON: {value}')))
            process = subprocess.run([str(args.probe.resolve()), 'run-fixture', str(case.resolve())],
                                     input=json.dumps(fixture['request'], allow_nan=False), text=True,
                                     capture_output=True, timeout=20, check=False)
            if process.returncode:
                reports[case.name] = {'status': 'fail', 'reason': process.stderr[-2000:]}
            else:
                poll = json.loads(process.stdout, parse_constant=lambda value: (_ for _ in ()).throw(ValueError(f'invalid JSON: {value}')))
                reports[case.name] = compare(fixture, poll, args.method)
        except (subprocess.TimeoutExpired, KeyError, TypeError, ValueError, OSError) as exc:
            reports[case.name] = {'status': 'fail', 'reason': str(exc)}
    args.output.write_text(json.dumps(reports, indent=2, allow_nan=False) + '\n', encoding='utf-8')
    failed = sum(result.get('status') != 'pass' for result in reports.values())
    print(f'{args.method}: {len(reports) - failed}/{len(reports)} fixtures passed; report: {args.output}')
    for name, report in reports.items():
        if report.get('status') != 'pass':
            print(f'{name}: {json.dumps(report, allow_nan=False)}')
    return int(failed != 0)


if __name__ == '__main__':
    sys.exit(main())
