#!/usr/bin/env python3
"""Check a hand-computed AND/OR selection, history, and raw rows on host."""
import json
import sys
from pathlib import Path

from jsonschema import Draft202012Validator
from check_engine_smoke import SCHEMAS, REGISTRY
from check_dataset_weight import number, rows


def validate(value):
    errors = []
    try:
        if 'panicked at' in json.dumps(value, allow_nan=False).casefold():
            raise ValueError('panic in response')
        for name in ('initial', 'and_info', 'or_info', 'after_invalid', 'undone', 'redone'):
            errors.extend(f'{name}: {e.message[:200]}' for e in Draft202012Validator(SCHEMAS['dataset-info'], registry=REGISTRY).iter_errors(value[name]))
        for name in ('before', 'invalid_rows', 'after'):
            errors.extend(f'{name}: {e.message[:200]}' for e in Draft202012Validator(SCHEMAS['rows-window'], registry=REGISTRY).iter_errors(value[name]))
        errors.extend(e.message[:200] for e in Draft202012Validator(SCHEMAS['error'], registry=REGISTRY).iter_errors(value['invalid']))
        if errors:
            return errors
        for name, revision, active in (('initial', 0, False), ('and_info', 1, True), ('or_info', 2, True), ('undone', 3, True), ('redone', 4, True)):
            info = value[name]
            if (info['dataset_id'], info['n_rows'], info['n_cols'], info['revision'], info['filter_active']) != ('fixture', 6, 2, revision, active):
                errors.append(f'{name}: wrong metadata')
        if value['invalid']['code'] != 'E_INVALID_REQUEST' or value['or_info'] != value['after_invalid']:
            errors.append('invalid one-predicate group was not atomically rejected')
        before, after = value['before'], value['after']
        if before['revision'] != 0 or after['revision'] != 4 or {k:v for k,v in before.items() if k != 'revision'} != {k:v for k,v in after.items() if k != 'revision'}:
            errors.append('raw rows changed or revision is incorrect')
        invalid_rows = value['invalid_rows']
        if invalid_rows['revision'] != 2 or {k:v for k,v in before.items() if k != 'revision'} != {k:v for k,v in invalid_rows.items() if k != 'revision'}:
            errors.append('invalid group changed raw rows')
        expected_cols = [('x', [1, 2, 3, 4, 5, None]), ('group', ['A', 'B', 'A', 'B', None, 'A'])]
        if len(before['columns']) != 2 or before['row_count'] != 6:
            raise ValueError('incorrect raw rows shape')
        for i, (name, values) in enumerate(expected_cols):
            col = before['columns'][i]
            if (col['index'], col['name'], col['values'], col['user_missing_flags']) != (i, name, values, [False]*6):
                errors.append(f'raw {name} mismatch')
        # AND x>=2 and group=A selects x=[3]. OR x>=4 or group=A
        # selects [1,3,4,5,None], so n=4, missing=1, mean=3.25.
        for name, n, missing, mean in (('and_poll', 1, 0, 3), ('or_poll', 4, 1, 3.25), ('invalid_poll', 4, 1, 3.25), ('undone_poll', 1, 0, 3), ('redone_poll', 4, 1, 3.25)):
            poll = value[name]
            if poll['state'] != 'succeeded' or poll['result']['method_id'] != 'general.descriptives.summary':
                raise ValueError(f'{name}: summary did not succeed')
            errors.extend(f'{name}: {e.message[:200]}' for e in Draft202012Validator(SCHEMAS['result'], registry=REGISTRY).iter_errors(poll['result']))
            tables = [block for block in poll['result']['blocks'] if block.get('id') == 'descriptives.summary']
            if len(tables) != 1:
                raise ValueError(f'{name}: expected one summary table')
            row = rows(tables[0], 'variable')['x']
            for key, reference in (('n', n), ('missing', missing), ('mean', mean)):
                if not number(row[key], reference):
                    errors.append(f'{name}: {key} mismatch')
    except (AttributeError, KeyError, TypeError, ValueError, IndexError, OverflowError) as exc:
        errors.append(f'invalid filter group response: {exc}')
    return errors


def main():
    try:
        value = json.loads(Path(sys.argv[1]).read_text(encoding='utf-8'), parse_constant=lambda x: (_ for _ in ()).throw(ValueError(x)))
        errors = validate(value)
    except (OSError, ValueError, IndexError) as exc:
        errors = [str(exc)]
    if errors:
        print('\n'.join(errors), file=sys.stderr)
        return 1
    print('::notice::Host compound filter: bounded AND/OR, invalid input, raw rows and history passed; not JNI.')
    return 0


if __name__ == '__main__':
    sys.exit(main())
