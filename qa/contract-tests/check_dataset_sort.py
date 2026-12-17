#!/usr/bin/env python3
"""Check host facade stable sort, missing flags, error non-mutation and history."""
import json
import sys
from pathlib import Path

from jsonschema import Draft202012Validator
from check_engine_smoke import SCHEMAS, REGISTRY

WINDOWS = {
    'before': (1, [2, None, 99, 1, 2], [10, 11, 12, 13, 14], [False, False, True, False, False]),
    'after_invalid': (1, [2, None, 99, 1, 2], [10, 11, 12, 13, 14], [False, False, True, False, False]),
    'sorted': (2, [2, 2, 1, None, 99], [10, 14, 13, 11, 12], [False, False, False, False, True]),
    'undone': (3, [2, None, 99, 1, 2], [10, 11, 12, 13, 14], [False, False, True, False, False]),
    'redone': (4, [2, 2, 1, None, 99], [10, 14, 13, 11, 12], [False, False, False, False, True]),
    'ascending': (5, [1, 2, 2, None, 99], [13, 10, 14, 11, 12], [False, False, False, False, True]),
}
INFO = {'initialized': (1, True, False), 'sorted_info': (2, True, False),
        'undo_info': (3, True, True), 'redo_info': (4, True, False), 'ascending_info': (5, True, False)}


def validate(value):
    if not isinstance(value, dict):
        return ['response must be an object']
    errors = []
    for key, schema in [(name, 'rows-window') for name in WINDOWS] + [(name, 'dataset-info') for name in INFO] + [('invalid', 'error')]:
        if key not in value:
            errors.append(f'{key}: missing')
            continue
        errors.extend(f'{key}: {e.message[:250]}' for e in Draft202012Validator(SCHEMAS[schema], registry=REGISTRY).iter_errors(value[key]))
    if errors:
        return errors
    try:
        if 'panicked at' in json.dumps(value, ensure_ascii=False, allow_nan=False).casefold():
            errors.append('panic text in response')
        if value['invalid']['code'] != 'E_INVALID_REQUEST':
            errors.append('invalid direction must return E_INVALID_REQUEST')
        for name, (revision, can_undo, can_redo) in INFO.items():
            info = value[name]
            if (info['dataset_id'], info['n_rows'], info['n_cols'], info['revision'], info['can_undo'], info['can_redo']) != ('fixture', 5, 2, revision, can_undo, can_redo):
                errors.append(f'{name}: info or history state mismatch')
            if len(info['columns']) != 2 or info['columns'][0]['user_missing'] != [99] or info['columns'][0]['n_missing'] != 2:
                errors.append(f'{name}: missing metadata mismatch')
        for name, (revision, x, markers, flags) in WINDOWS.items():
            window = value[name]
            if (window['dataset_id'], window['revision'], window['offset'], window['row_count']) != ('fixture', revision, 0, 5):
                errors.append(f'{name}: window metadata mismatch')
            columns = window['columns']
            if len(columns) != 2 or [c['name'] for c in columns] != ['x', 'marker'] or [c['index'] for c in columns] != [0, 1]:
                errors.append(f'{name}: unexpected columns')
                continue
            actual_values = columns[0]['values'] + columns[1]['values']
            if any(isinstance(v, bool) or (v is not None and not isinstance(v, (int, float))) for v in actual_values):
                errors.append(f'{name}: invalid value type')
            if columns[0]['values'] != x or columns[1]['values'] != markers:
                errors.append(f'{name}: sort stability or row alignment mismatch')
            if columns[0]['user_missing_flags'] != flags or columns[1]['user_missing_flags'] != [False] * 5:
                errors.append(f'{name}: missing flags mismatch')
        if value['before'] != value['after_invalid']:
            errors.append('invalid sort changed rows or revision')
    except (KeyError, TypeError, ValueError, IndexError, AttributeError) as exc:
        errors.append(f'invalid response: {exc}')
    return errors


def main():
    try:
        value = json.loads(Path(sys.argv[1]).read_text(encoding='utf-8'), parse_constant=lambda x: (_ for _ in ()).throw(ValueError(f'invalid number: {x}')))
        errors = validate(value)
    except (OSError, ValueError, IndexError, TypeError) as exc:
        print(f'Sort contract check failed: {exc}', file=sys.stderr)
        return 1
    if errors:
        print('\n'.join(errors), file=sys.stderr)
        return 1
    print('Host dataset sort: stable ties, missing-last, aligned columns, errors and undo/redo passed; not JNI.')
    return 0


if __name__ == '__main__':
    sys.exit(main())
