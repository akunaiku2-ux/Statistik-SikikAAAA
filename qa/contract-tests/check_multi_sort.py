#!/usr/bin/env python3
"""Validate a bounded host multi-key sort against hand-derived row IDs."""
import json
import sys
from pathlib import Path
from jsonschema import Draft202012Validator
from check_engine_smoke import SCHEMAS, REGISTRY
from check_dataset_weight import number, rows

GROUP = ['B','A','A','B',None,'A','A',None]
SCORE = [4,2,2,None,3,99,5,None]
ORDER = [6,1,2,5,0,3,4,7]
REVERSE_ORDER = [0,3,1,2,6,5,4,7]


def validate(value):
    errors = []
    try:
        if 'panicked at' in json.dumps(value, allow_nan=False).casefold():
            raise ValueError('panic in response')
        for name in ('initial','after_invalid_info','sorted_info','undo_info','redo_info','reverse_info'):
            errors.extend(f'{name}: {e.message[:200]}' for e in Draft202012Validator(SCHEMAS['dataset-info'], registry=REGISTRY).iter_errors(value[name]))
        for name in ('before','after_invalid','sorted','undone','redone','reverse'):
            errors.extend(f'{name}: {e.message[:200]}' for e in Draft202012Validator(SCHEMAS['rows-window'], registry=REGISTRY).iter_errors(value[name]))
        errors.extend(e.message[:200] for e in Draft202012Validator(SCHEMAS['error'], registry=REGISTRY).iter_errors(value['invalid']))
        if errors:
            return errors
        for name, revision in (('initial',3), ('after_invalid_info',3), ('sorted_info',4), ('undo_info',5), ('redo_info',6), ('reverse_info',7)):
            info = value[name]
            if (info['dataset_id'],info['n_rows'],info['n_cols'],info['revision'],info['filter_active'],info['weight_col']) != ('fixture',8,4,revision,True,3):
                errors.append(f'{name}: wrong metadata')
        if value['invalid']['code'] != 'E_INVALID_REQUEST' or value['initial'] != value['after_invalid_info'] or value['before'] != value['after_invalid']:
            errors.append('duplicate key did not reject atomically')
        for name, revision, order in (('before',3,list(range(8))), ('after_invalid',3,list(range(8))), ('sorted',4,ORDER), ('undone',5,list(range(8))), ('redone',6,ORDER), ('reverse',7,REVERSE_ORDER)):
            window = value[name]
            if (window['dataset_id'],window['revision'],window['offset'],window['row_count']) != ('fixture',revision,0,8):
                errors.append(f'{name}: wrong window metadata')
            expected = [('group',[GROUP[i] for i in order]), ('score',[SCORE[i] for i in order]), ('marker',order), ('freq',[i+1 for i in order])]
            if len(window['columns']) != 4:
                raise ValueError(f'{name}: wrong column count')
            for index, (label, values) in enumerate(expected):
                col = window['columns'][index]
                flags = [i == 5 for i in order] if label == 'score' else [False]*8
                if label != 'group' and any(v is not None and (isinstance(v, bool) or not isinstance(v, (int, float))) for v in col['values']):
                    errors.append(f'{name}: {label} has invalid numeric value')
                if (col['index'],col['name'],col['values'],col['user_missing_flags']) != (index,label,values,flags):
                    errors.append(f'{name}: {label} order/flags mismatch')
        # Filter marker>=2 selects raw IDs 2..7; frequency weights are ID+1.
        # n=3+4+5+6+7+8=33, weighted sum=166. A moved mask or
        # misaligned weight changes the summary despite unchanged raw rows.
        for name in ('before_poll','sorted_poll','undone_poll','redone_poll','reverse_poll'):
            poll = value[name]
            if poll['state'] != 'succeeded' or poll['result']['method_id'] != 'general.descriptives.summary':
                raise ValueError(f'{name}: summary did not succeed')
            errors.extend(f'{name}: {e.message[:200]}' for e in Draft202012Validator(SCHEMAS['result'], registry=REGISTRY).iter_errors(poll['result']))
            tables = [b for b in poll['result']['blocks'] if b.get('id') == 'descriptives.summary']
            if len(tables) != 1:
                raise ValueError(f'{name}: invalid summary table')
            row = rows(tables[0], 'variable')['marker']
            if not number(row['n'],33) or not number(row['mean'],166/33):
                errors.append(f'{name}: weighted selection mismatch')
    except (AttributeError, KeyError, TypeError, ValueError, IndexError, OverflowError) as exc:
        errors.append(f'invalid multi-sort response: {exc}')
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
    print('::notice::Host multi-key sort: two directions, ties, missing, mask/weight alignment and undo/redo passed; not JNI.')
    return 0


if __name__ == '__main__':
    sys.exit(main())
