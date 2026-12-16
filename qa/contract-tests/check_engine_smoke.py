#!/usr/bin/env python3
"""Validate real CORE JSON responses and selected non-synthetic behaviors."""
import json
import sys
from pathlib import Path
from jsonschema import Draft202012Validator
from referencing import Registry, Resource

ROOT = Path(__file__).resolve().parents[2] / 'contracts/v1'
SCHEMAS = {p.name.removesuffix('.schema.json'): json.loads(p.read_text()) for p in ROOT.glob('*.schema.json')}
REGISTRY = Registry().with_resources((v['$id'], Resource.from_contents(v)) for v in SCHEMAS.values())
CASES = {'dataset_info': 'dataset-info', 'rows': 'rows-window', 'validation': 'validate-result',
         'planned_validation': 'validate-result', 'success_poll': 'job-poll',
         'success_poll_retained': 'job-poll', 'success_poll_repeat': 'job-poll',
         'planned_poll': 'job-poll', 'missing_error': 'error'}


def retained_result(first, later):
    return (isinstance(first, dict) and isinstance(later, dict) and first.get('state') == 'succeeded'
            and later.get('state') == 'succeeded' and isinstance(first.get('result'), dict)
            and first['result'] == later.get('result'))


def validate(values):
    errors = []
    for name, schema in CASES.items():
        if name not in values:
            errors.append(f'{name}: response missing')
            continue
        for error in Draft202012Validator(SCHEMAS[schema], registry=REGISTRY).iter_errors(values[name]):
            errors.append(f'{name} at {".".join(map(str, error.absolute_path)) or "<root>"}: {error.message}')
    if errors:
        return errors
    if 'panicked at' in json.dumps(values, ensure_ascii=False).casefold():
        errors.append('engine output contains panic text')
    try:
        info, rows = values['dataset_info'], values['rows']
        if info['dataset_id'] != 'fixture' or info['n_rows'] != 4 or info['n_cols'] != 1:
            errors.append('dataset info does not describe the registered data')
        if (rows['dataset_id'], rows['offset'], rows['row_count']) != ('fixture', 1, 3):
            errors.append('rows window metadata mismatch')
        if len(rows['columns']) != 1 or rows['columns'][0]['values'] != [2.0, None, 4.0]:
            errors.append('rows window values/missing cell mismatch')
        if values['validation']['ok'] is not True:
            errors.append('valid summary request rejected')
        if values['planned_validation']['ok'] is not False or not any(i['code'] == 'E_METHOD_NOT_IMPLEMENTED' for i in values['planned_validation']['issues']):
            errors.append('planned validation does not report E_METHOD_NOT_IMPLEMENTED')
        success, planned = values['success_poll'], values['planned_poll']
        if success['state'] != 'succeeded' or success.get('result', {}).get('method_id') != 'general.descriptives.summary':
            errors.append('summary did not return a successful matching result')
        if not retained_result(success, values['success_poll_retained']):
            errors.append('completed job did not retain the same result on the next poll')
        if success.get('result') != values['success_poll_repeat'].get('result') or values['success_poll_repeat']['state'] != 'succeeded':
            errors.append('same request/seed produced different results')
        if planned['state'] != 'failed' or planned.get('error', {}).get('code') != 'E_METHOD_NOT_IMPLEMENTED':
            errors.append('planned method did not fail honestly with E_METHOD_NOT_IMPLEMENTED')
        if values['missing_error']['code'] != 'E_DATASET_NOT_FOUND':
            errors.append('missing dataset error code mismatch')
    except (KeyError, TypeError, IndexError) as exc:
        errors.append(f'invalid response structure: {exc}')
    return errors


def main():
    try:
        value = json.loads(Path(sys.argv[1]).read_text(), parse_constant=lambda x: (_ for _ in ()).throw(ValueError(f'invalid JSON: {x}')))
        errors = validate(value)
    except (OSError, ValueError, IndexError, TypeError) as exc:
        print(f'Engine smoke error: {exc}', file=sys.stderr)
        return 1
    if errors:
        print('\n'.join(errors), file=sys.stderr)
        return 1
    print('Real engine smoke: 9 response schemas and selected dataset/job behaviors passed.')
    return 0


if __name__ == '__main__':
    sys.exit(main())
