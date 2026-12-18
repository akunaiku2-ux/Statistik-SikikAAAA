#!/usr/bin/env python3
"""Check a bounded host compute fixture against independent explicit values."""
import json
import math
import sys
from pathlib import Path

from jsonschema import Draft202012Validator
from check_engine_smoke import SCHEMAS, REGISTRY

INFO = {'initial': (0, 1), 'zscore': (1, 2), 'square': (2, 3),
        'power': (3, 4), 'after_invalid_info': (3, 4),
        'undone_info': (4, 3), 'redone_info': (5, 4),
        'lagged_info': (6, 5), 'after_invalid_lag_info': (6, 5),
        'max_lag_info': (7, 6), 'after_too_large_info': (7, 6)}
WINDOWS = {'before': (0, 1), 'computed': (3, 4), 'after_invalid': (3, 4),
           'undone': (4, 3), 'redone': (5, 4),
           'lagged': (6, 5), 'after_invalid_lag': (6, 5),
           'max_lag': (7, 6), 'after_too_large': (7, 6)}
EXPECTED = [('x', [-2, 0, 2, None]), ('z', [-1, 0, 1, None]),
            ('square', [4, 0, 4, None]), ('power', [512, 512, 512, 512]),
            ('lag2', [None, None, -2, 0]), ('lag_max', [None]*4)]


def validate(value):
    errors = []
    try:
        if 'panicked at' in json.dumps(value, ensure_ascii=False, allow_nan=False).casefold():
            raise ValueError('panic text in response')
        for name in INFO:
            errors.extend(f'{name}: {e.message[:200]}' for e in Draft202012Validator(SCHEMAS['dataset-info'], registry=REGISTRY).iter_errors(value[name]))
        for name in WINDOWS:
            errors.extend(f'{name}: {e.message[:200]}' for e in Draft202012Validator(SCHEMAS['rows-window'], registry=REGISTRY).iter_errors(value[name]))
        for name in ('invalid', 'invalid_lag', 'too_large'):
            errors.extend(f'{name}: {e.message[:200]}' for e in Draft202012Validator(SCHEMAS['error'], registry=REGISTRY).iter_errors(value[name]))
        if errors:
            return errors
        for name, (revision, ncols) in INFO.items():
            info = value[name]
            if (info['dataset_id'], info['n_rows'], info['n_cols'], info['revision']) != ('fixture', 4, ncols, revision):
                errors.append(f'{name}: metadata mismatch')
            if [(c['index'], c['name']) for c in info['columns']] != list(enumerate(n for n, _ in EXPECTED[:ncols])):
                errors.append(f'{name}: columns mismatch')
        if value['invalid']['code'] != 'E_INVALID_REQUEST' or value['power'] != value['after_invalid_info']:
            errors.append('malformed expression was not rejected atomically')
        for name, (revision, ncols) in WINDOWS.items():
            window = value[name]
            if (window['dataset_id'], window['revision'], window['offset'], window['row_count']) != ('fixture', revision, 0, 4):
                errors.append(f'{name}: window metadata mismatch')
            columns = window['columns']
            if len(columns) != ncols:
                raise ValueError(f'{name}: wrong number of columns')
            for index, (col, (expected_name, expected_values)) in enumerate(zip(columns, EXPECTED[:ncols])):
                if (col['index'], col['name']) != (index, expected_name) or col['user_missing_flags'] != [False]*4:
                    errors.append(f'{name}: column {index} identity or missing flags mismatch')
                actual = col['values']
                if len(actual) != 4:
                    raise ValueError(f'{name}: invalid row count')
                for row, (observed, reference) in enumerate(zip(actual, expected_values)):
                    if reference is None:
                        valid = observed is None
                    else:
                        valid = (not isinstance(observed, bool) and isinstance(observed, (int, float))
                                 and math.isfinite(observed) and abs(observed-reference) <= 1e-10)
                    if not valid:
                        errors.append(f'{name}: {expected_name} row {row} mismatch')
        if value['computed'] != value['after_invalid']:
            errors.append('malformed expression changed rows')
        if (value['invalid_lag']['code'] != 'E_INVALID_REQUEST' or
                value['lagged_info'] != value['after_invalid_lag_info'] or
                value['lagged'] != value['after_invalid_lag']):
            errors.append('zero offset did not reject atomically')
        if (value['too_large']['code'] != 'E_INVALID_REQUEST' or
                value['max_lag_info'] != value['after_too_large_info'] or
                value['max_lag'] != value['after_too_large']):
            errors.append('over-limit offset did not reject atomically')
    except (AttributeError, KeyError, TypeError, ValueError, IndexError, OverflowError) as exc:
        errors.append(f'invalid compute response: {exc}')
    return errors


def main():
    try:
        value = json.loads(Path(sys.argv[1]).read_text(encoding='utf-8'), parse_constant=lambda x: (_ for _ in ()).throw(ValueError(x)))
        errors = validate(value)
    except (OSError, ValueError, IndexError, TypeError) as exc:
        print(f'Compute check failed: {exc}', file=sys.stderr)
        return 1
    if errors:
        print('\n'.join(errors), file=sys.stderr)
        return 1
    print('::notice::Host compute: bounded zscore, square, power, lag offsets/boundary and undo/redo passed; not JNI.')
    return 0


if __name__ == '__main__':
    sys.exit(main())
