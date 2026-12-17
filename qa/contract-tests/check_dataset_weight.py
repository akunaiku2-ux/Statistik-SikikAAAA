#!/usr/bin/env python3
"""Check a frequency-weight host fixture against hand-derived replicated data."""
import json
import math
import sys
from pathlib import Path
from jsonschema import Draft202012Validator
from check_engine_smoke import SCHEMAS, REGISTRY


def rows(block, key):
    columns = [col['key'] for col in block['columns']]
    if len(columns) != len(set(columns)) or key not in columns:
        raise ValueError('invalid table columns')
    result = {}
    for row in block['rows']:
        if not isinstance(row, list) or len(row) != len(columns):
            raise ValueError('invalid row width')
        row = dict(zip(columns, row))
        identity = row[key]
        if not isinstance(identity, str) or identity in result:
            raise ValueError('invalid or duplicate row identity')
        result[identity] = row
    return result


def number(actual, expected):
    return (not isinstance(actual, bool) and isinstance(actual, (int, float))
            and math.isfinite(actual) and abs(actual - expected) <= 1e-10)


def validate(value):
    errors = []
    try:
        if 'panicked at' in json.dumps(value, ensure_ascii=False, allow_nan=False).casefold():
            raise ValueError('panic text leaked in response')
        status = value['status']
        if status not in ('not_implemented', 'executed'):
            raise ValueError('unknown weight status')
        names = ('initial', 'current') if status == 'not_implemented' else ('initial', 'applied', 'after_invalid', 'undone', 'redone', 'filtered_info')
        for name in names:
            errors.extend(f'{name}: {e.message[:200]}' for e in Draft202012Validator(SCHEMAS['dataset-info'], registry=REGISTRY).iter_errors(value[name]))
        for name in ('before', 'after'):
            errors.extend(f'{name}: {e.message[:200]}' for e in Draft202012Validator(SCHEMAS['rows-window'], registry=REGISTRY).iter_errors(value[name]))
        error_name = 'error' if status == 'not_implemented' else 'invalid'
        errors.extend(f'{error_name}: {e.message[:200]}' for e in Draft202012Validator(SCHEMAS['error'], registry=REGISTRY).iter_errors(value[error_name]))
        if errors:
            return errors
        before, after = value['before'], value['after']
        expected_columns = [(0, 'x', [0,1,2,3,4,5]), (1, 'y', [1,4,10,20,None,42]),
                            (2, 'freq', [1,2,1,0,1,None])]
        if before['row_count'] != 6 or len(before['columns']) != 3:
            errors.append('fixture row window shape mismatch')
        else:
            for column, (index, name, values) in zip(before['columns'], expected_columns):
                if column['index'] != index or column['name'] != name or column['values'] != values or column['user_missing_flags'] != [False]*6:
                    errors.append(f'fixture column {name} mismatch')
        if before['revision'] != 0 or after['revision'] != (0 if status == 'not_implemented' else 3):
            errors.append('row window revision mismatch')
        if {k:v for k,v in before.items() if k != 'revision'} != {k:v for k,v in after.items() if k != 'revision'}:
            errors.append('raw rows changed')
        if status == 'not_implemented':
            if value['error']['code'] != 'E_METHOD_NOT_IMPLEMENTED' or value['initial'] != value['current'] or before != after:
                errors.append('planned path did not reject atomically')
            return errors
        for name, revision, weight in (('initial',0,None), ('applied',1,2), ('undone',2,None), ('redone',3,2)):
            if value[name]['revision'] != revision or value[name]['weight_col'] != weight or isinstance(value[name]['weight_col'], bool):
                errors.append(f'{name}: wrong revision or weight index')
        if value['invalid']['code'] != 'E_INVALID_REQUEST' or value['applied'] != value['after_invalid']:
            errors.append('fractional active weight not rejected atomically')
        filtered_info = value['filtered_info']
        if filtered_info['revision'] != 4 or filtered_info['weight_col'] != 2 or filtered_info['filter_active'] is not True:
            errors.append('filtered weight metadata mismatch')
        filtered_rows = value['filtered_rows']
        errors.extend(f'filtered_rows: {e.message[:200]}' for e in Draft202012Validator(SCHEMAS['rows-window'], registry=REGISTRY).iter_errors(filtered_rows))
        if filtered_rows.get('revision') != 4 or {k:v for k,v in before.items() if k != 'revision'} != {k:v for k,v in filtered_rows.items() if k != 'revision'}:
            errors.append('filter changed raw row window')
        for name, method in (('summary','general.descriptives.summary'), ('filtered','general.descriptives.summary'), ('ols','general.reg.ols')):
            poll = value[name]
            if poll['state'] != 'succeeded' or poll['result']['method_id'] != method:
                raise ValueError(f'{name} did not succeed')
            errors.extend(f'{name}: {e.message[:200]}' for e in Draft202012Validator(SCHEMAS['result'], registry=REGISTRY).iter_errors(poll['result']))
        summary_blocks = [b for b in value['summary']['result']['blocks'] if b.get('id') == 'descriptives.summary']
        if len(summary_blocks) != 1:
            raise ValueError('missing unique summary table')
        summary = rows(summary_blocks[0], 'variable')['y']
        # Conceptual positive-frequency observations: 1, 4, 4, 10. Two raw
        # cases are missing (one y, one weight); zero frequency is not missing.
        expected = {'n':4, 'missing':2, 'mean':4.75, 'sample_std_dev':math.sqrt(14.25),
                    'standard_error_mean':math.sqrt(14.25)/2, 'min':1, 'q1':3.25,
                    'median':4, 'q3':5.5, 'max':10, 'iqr':2.25}
        for key, reference in expected.items():
            if not number(summary[key], reference):
                errors.append(f'summary {key}: expected {reference}, got {summary[key]}')
        filtered_blocks = [b for b in value['filtered']['result']['blocks'] if b.get('id') == 'descriptives.summary']
        if len(filtered_blocks) != 1:
            raise ValueError('missing unique filtered summary table')
        filtered = rows(filtered_blocks[0], 'variable')['y']
        # Filter x > 0 leaves replicated y=[4,4,10], plus two missing raw cases.
        filtered_expected = {'n':3, 'missing':2, 'mean':6, 'sample_std_dev':math.sqrt(12),
                             'standard_error_mean':2, 'min':4, 'q1':4, 'median':4,
                             'q3':7, 'max':10, 'iqr':3}
        for key, reference in filtered_expected.items():
            if not number(filtered[key], reference):
                errors.append(f'filtered summary {key}: expected {reference}, got {filtered[key]}')
        tables = [b for b in value['ols']['result']['blocks'] if b.get('type') == 'table']
        by_id = {b['id']:b for b in tables}
        if len(by_id) != len(tables):
            raise ValueError('duplicate OLS tables')
        coefficients = rows(by_id['ols.coefficients'], 'term')
        fit = rows(by_id['ols.fit'], 'statistic')
        # Explicit replicated OLS: x=[0,1,1,2], y=[1,4,4,10].
        for label, field, expected_value in (('(Intercept)','estimate',.25), ('x','estimate',4.5),
                ('(Intercept)','standard_error',math.sqrt(.84375)), ('x','standard_error',.75)):
            if not number(coefficients[label][field], expected_value):
                errors.append(f'OLS {label} {field}: mismatch')
        for label, reference in (('Residual degrees of freedom',2), ('R squared', 1 - 2.25/42.75)):
            if not number(fit[label]['value'], reference):
                errors.append(f'OLS {label}: mismatch')
    except (AttributeError, KeyError, TypeError, ValueError, IndexError, OverflowError) as exc:
        errors.append(f'invalid weight response: {exc}')
    return errors


def main():
    try:
        value = json.loads(Path(sys.argv[1]).read_text(encoding='utf-8'), parse_constant=lambda x: (_ for _ in ()).throw(ValueError(x)))
        errors = validate(value)
    except (OSError, ValueError, IndexError) as exc:
        print(f'Weight check failed: {exc}', file=sys.stderr)
        return 1
    if errors:
        print('\n'.join(errors), file=sys.stderr)
        return 1
    print('::notice::Host frequency weight: ' + ('not implemented (nonmutation verified)' if value['status'] == 'not_implemented' else 'summary and OLS against replicated fixture passed') + '; not JNI.')
    return 0


if __name__ == '__main__':
    sys.exit(main())
