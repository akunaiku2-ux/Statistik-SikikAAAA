#!/usr/bin/env python3
"""Independently validate bounded host CSV/TSV export and blocked publish."""
import json
import sys
from pathlib import Path

from jsonschema import Draft202012Validator
from check_engine_smoke import SCHEMAS, REGISTRY

EXPECTED = {'csv': 'text,value\r\n"a,b",1\r\n"line\nx",2\r\n,\r\n"",4\r\n',
            'tsv': 'text\tvalue\r\na,b\t1\r\n"line\nx"\t2\r\n\t\r\n""\t4\r\n'}


def validate(value):
    errors = []
    try:
        if 'panicked at' in json.dumps(value, ensure_ascii=False, allow_nan=False).casefold():
            raise ValueError('panic text in response')
        for name in ('before', 'after'):
            errors.extend(f'{name}: {e.message[:200]}' for e in Draft202012Validator(SCHEMAS['dataset-info'], registry=REGISTRY).iter_errors(value[name]))
        errors.extend(f'blocked: {e.message[:200]}' for e in Draft202012Validator(SCHEMAS['error'], registry=REGISTRY).iter_errors(value['blocked']))
        if errors:
            return errors
        if value['before'] != value['after'] or (value['before']['dataset_id'], value['before']['n_rows'], value['before']['n_cols'], value['before']['revision']) != ('fixture', 4, 2, 0):
            errors.append('export changed dataset metadata or revision')
        if value['blocked']['code'] != 'E_FILE_IO' or value['marker'] != 'preserve':
            errors.append('blocked publish did not preserve marker or return E_FILE_IO')
        if value['entries'] != ['blocked.csv', 'export.csv', 'export.tsv']:
            errors.append('unexpected files or temporary siblings remain')
        for kind, expected in EXPECTED.items():
            saved = value[kind]
            actual = value[f'{kind}_text']
            if actual != expected:
                errors.append(f'{kind}: serialized bytes mismatch')
            if (saved['dataset_id'], saved['format'], saved['revision']) != ('fixture', kind, 0):
                errors.append(f'{kind}: response metadata mismatch')
            if not isinstance(saved['path'], str) or Path(saved['path']).name != f'export.{kind}':
                errors.append(f'{kind}: unexpected destination path')
            if type(saved['bytes_written']) is not int or saved['bytes_written'] != len(expected.encode('utf-8')):
                errors.append(f'{kind}: byte count mismatch')
    except (AttributeError, KeyError, TypeError, ValueError, IndexError, OverflowError) as exc:
        errors.append(f'invalid export response: {exc}')
    return errors


def main():
    try:
        value = json.loads(Path(sys.argv[1]).read_text(encoding='utf-8'), parse_constant=lambda x: (_ for _ in ()).throw(ValueError(x)))
        errors = validate(value)
    except (OSError, ValueError, IndexError, TypeError) as exc:
        print(f'Export check failed: {exc}', file=sys.stderr)
        return 1
    if errors:
        print('\n'.join(errors), file=sys.stderr)
        return 1
    print('::notice::Host export: bounded CSV/TSV bytes and blocked directory publish passed; not JNI or crash-atomicity proof.')
    return 0


if __name__ == '__main__':
    sys.exit(main())
