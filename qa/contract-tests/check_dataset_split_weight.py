#!/usr/bin/env python3
"""Bounded independent grouped frequency-weighted host summary check."""
import json
import math
import sys
from pathlib import Path

from jsonschema import Draft202012Validator
from check_engine_smoke import SCHEMAS, REGISTRY
from check_dataset_weight import rows, number


def validate(value):
    errors = []
    try:
        if 'panicked at' in json.dumps(value, ensure_ascii=False, allow_nan=False).casefold():
            raise ValueError('panic text in response')
        status = value['status']
        if status not in ('split_planned', 'weight_planned', 'executed'):
            raise ValueError('invalid split/weight status')
        infos = ('initial', 'current') if status == 'split_planned' else (('initial', 'split', 'current') if status == 'weight_planned' else ('initial', 'split', 'weighted'))
        for name in infos:
            errors.extend(f'{name}: {e.message[:200]}' for e in Draft202012Validator(SCHEMAS['dataset-info'], registry=REGISTRY).iter_errors(value[name]))
        for name in ('before', 'after'):
            errors.extend(f'{name}: {e.message[:200]}' for e in Draft202012Validator(SCHEMAS['rows-window'], registry=REGISTRY).iter_errors(value[name]))
        if status != 'executed':
            errors.extend(f'error: {e.message[:200]}' for e in Draft202012Validator(SCHEMAS['error'], registry=REGISTRY).iter_errors(value['error']))
        if errors:
            return errors
        before, after = value['before'], value['after']
        if before['dataset_id'] != 'fixture' or before['offset'] != 0 or before['row_count'] != 6 or before['revision'] != 0:
            errors.append('before metadata mismatch')
        expected_columns = [(0, 'region', ['A', 'A', 'B', 'B', None, None]),
                            (1, 'x', [1, 3, 10, 20, 4, 8]), (2, 'freq', [1, 2, 1, 1, 2, 1])]
        if len(before['columns']) != 3:
            raise ValueError('unexpected raw column count')
        for col, (index, name, values) in zip(before['columns'], expected_columns):
            if col['index'] != index or col['name'] != name or col['values'] != values or col['user_missing_flags'] != [False] * 6 or (name in ('x', 'freq') and any(isinstance(item, bool) or not isinstance(item, (int, float)) for item in col['values'])):
                errors.append(f'raw column {name} mismatch')
        revision = {'split_planned': 0, 'weight_planned': 1, 'executed': 2}[status]
        if after['revision'] != revision or {k:v for k,v in before.items() if k != 'revision'} != {k:v for k,v in after.items() if k != 'revision'}:
            errors.append('raw rows changed or revision mismatch')
        if (value['initial']['revision'], value['initial']['split_cols'], value['initial']['weight_col']) != (0, [], None):
            errors.append('initial split/weight metadata mismatch')
        if status != 'split_planned' and (value['split']['revision'], value['split']['split_cols'], value['split']['weight_col']) != (1, [0], None):
            errors.append('split metadata mismatch')
        if status != 'executed':
            expected_info = value['initial'] if status == 'split_planned' else value['split']
            if value['error']['code'] != 'E_METHOD_NOT_IMPLEMENTED' or value['current'] != expected_info:
                errors.append('planned operation did not reject atomically')
            return errors
        if (value['weighted']['revision'], value['weighted']['split_cols'], value['weighted']['weight_col']) != (2, [0], 2):
            errors.append('combined split/weight metadata mismatch')
        if value['poll'] != value['repeat'] or value['poll']['state'] != 'succeeded':
            raise ValueError('grouped weighted summary failed or nondeterministic')
        result = value['poll']['result']
        errors.extend(f'result: {e.message[:200]}' for e in Draft202012Validator(SCHEMAS['result'], registry=REGISTRY).iter_errors(result))
        blocks = result['blocks']
        if result['method_id'] != 'general.descriptives.summary' or len(blocks) != 3:
            raise ValueError('wrong grouped summary method or count')
        # Explicit replication: A=[1,3,3], B=[10,20], missing=[4,4,8].
        for index, (block, key, count, mean, std, minimum, median, maximum) in enumerate(zip(
                blocks, ('A', 'B', None), (3, 2, 3), (7/3, 15, 16/3),
                (math.sqrt(4/3), math.sqrt(50), math.sqrt(16/3)),
                (1, 10, 4), (3, 15, 4), (3, 20, 8)), 1):
            group = block['split_group']
            if block['id'] != f'split_group_{index}_descriptives.summary' or group['index'] != index or group['keys'] != {'region': key}:
                errors.append(f'group {index}: identity mismatch')
            values = rows(block, 'variable')
            if set(values) != {'x'}:
                raise ValueError(f'group {index}: wrong variable rows')
            for field, expected in (('n', count), ('mean', mean), ('sample_std_dev', std),
                                    ('min', minimum), ('median', median), ('max', maximum)):
                if not number(values['x'][field], expected):
                    errors.append(f'group {index}: weighted {field} mismatch')
    except (AttributeError, KeyError, TypeError, ValueError, IndexError, OverflowError) as exc:
        errors.append(f'invalid split/weight response: {exc}')
    return errors


def main():
    try:
        value = json.loads(Path(sys.argv[1]).read_text(encoding='utf-8'), parse_constant=lambda x: (_ for _ in ()).throw(ValueError(x)))
        errors = validate(value)
    except (OSError, ValueError, IndexError, TypeError) as exc:
        print(f'Split/weight check failed: {exc}', file=sys.stderr)
        return 1
    if errors:
        print('\n'.join(errors), file=sys.stderr)
        return 1
    print('::notice::Host split/weight: ' + ('bounded grouped replicated summary passed' if value['status'] == 'executed' else value['status'] + ' (nonmutation verified; no numerical pass)') + '; not JNI.')
    return 0


if __name__ == '__main__':
    sys.exit(main())
