#!/usr/bin/env python3
"""Independently validate split metadata/history and grouped host summary."""
import json
import math
import sys
from pathlib import Path
from jsonschema import Draft202012Validator
from check_engine_smoke import SCHEMAS, REGISTRY


def validate(value):
    errors = []
    try:
        if 'panicked at' in json.dumps(value, ensure_ascii=False, allow_nan=False).casefold():
            raise ValueError('panic text leaked in response')
        status = value['status']
        if status not in ('not_implemented', 'executed'):
            raise ValueError('unknown split status')
        for name in ('initial', 'current') if status == 'not_implemented' else ('initial', 'applied', 'after_invalid', 'undone', 'redone'):
            errors.extend(f'{name}: {e.message[:200]}' for e in Draft202012Validator(SCHEMAS['dataset-info'], registry=REGISTRY).iter_errors(value[name]))
        error_name = 'error' if status == 'not_implemented' else 'invalid'
        errors.extend(f'{error_name}: {e.message[:200]}' for e in Draft202012Validator(SCHEMAS['error'], registry=REGISTRY).iter_errors(value[error_name]))
        for name in ('before', 'after'):
            errors.extend(f'{name}: {e.message[:200]}' for e in Draft202012Validator(SCHEMAS['rows-window'], registry=REGISTRY).iter_errors(value[name]))
        if errors:
            return errors
        before, after = value['before'], value['after']
        if before['revision'] != 0 or after['revision'] != (0 if status == 'not_implemented' else 3):
            errors.append('row window revision mismatch')
        # Revision is allowed to advance after successful history operations.
        if {k: v for k, v in before.items() if k != 'revision'} != {k: v for k, v in after.items() if k != 'revision'}:
            errors.append('split changed raw row contents')
        if status == 'not_implemented':
            if value['error']['code'] != 'E_METHOD_NOT_IMPLEMENTED' or value['initial'] != value['current'] or before != after:
                errors.append('planned split error or nonmutation mismatch')
            return errors
        for name, revision, split in (('initial', 0, []), ('applied', 1, [0]), ('undone', 2, []), ('redone', 3, [0])):
            info = value[name]
            if info['revision'] != revision or info['split_cols'] != split:
                errors.append(f'{name}: revision or split columns mismatch')
        if value['invalid']['code'] != 'E_INVALID_REQUEST' or value['applied'] != value['after_invalid']:
            errors.append('invalid duplicate split was not atomically rejected')
        if value['poll'] != value['repeat'] or value['poll']['state'] != 'succeeded':
            errors.append('grouped summary failed or is nondeterministic')
            return errors
        result = value['poll']['result']
        errors.extend(f'result: {e.message[:200]}' for e in Draft202012Validator(SCHEMAS['result'], registry=REGISTRY).iter_errors(result))
        blocks = result['blocks']
        if result['method_id'] != 'general.descriptives.summary' or len(blocks) != 3:
            raise ValueError('wrong grouped summary method or count')
        for index, (block, key, mean) in enumerate(zip(blocks, ('A', 'B', None), (7 / 3, 20, 6)), 1):
            group = block['split_group']
            if block['id'] != f'split_group_{index}_descriptives.summary' or group['index'] != index or group['keys'] != {'region': key}:
                errors.append(f'group {index}: wrong id or key')
            cols = [col['key'] for col in block['columns']]
            if len(cols) != len(set(cols)) or not {'variable', 'n', 'mean'} <= set(cols) or len(block['rows']) != 1 or len(block['rows'][0]) != len(cols):
                raise ValueError('invalid grouped table')
            row = dict(zip(cols, block['rows'][0]))
            actual = row['mean']
            if row['variable'] != 'x' or row['n'] != 3 or isinstance(actual, bool) or not isinstance(actual, (int, float)) or not math.isfinite(actual) or abs(actual - mean) > 1e-10:
                errors.append(f'group {index}: wrong count or mean')
    except (KeyError, TypeError, ValueError, IndexError, AttributeError, OverflowError) as exc:
        errors.append(f'invalid split response: {exc}')
    return errors


def main():
    try:
        value = json.loads(Path(sys.argv[1]).read_text(encoding='utf-8'), parse_constant=lambda x: (_ for _ in ()).throw(ValueError(x)))
        errors = validate(value)
    except (OSError, ValueError, IndexError) as exc:
        print(f'Split check failed: {exc}', file=sys.stderr)
        return 1
    if errors:
        print('\n'.join(errors), file=sys.stderr)
        return 1
    print('::notice::Host split: ' + ('not implemented (nonmutation verified)' if value['status'] == 'not_implemented' else 'grouped summary and reversible history passed') + '; not JNI.')
    return 0


if __name__ == '__main__':
    sys.exit(main())
