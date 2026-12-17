#!/usr/bin/env python3
"""Check one real two-command script batch, fail-fast and read-only semantics."""
import json
import sys
from pathlib import Path
from jsonschema import Draft202012Validator
from check_script_poll import SCHEMAS, REGISTRY

CASES = {'before': 'rows-window', 'after_success': 'rows-window', 'after_failure': 'rows-window',
         'success': 'job-poll', 'failure': 'job-poll', 'parse_error': 'error'}
COMMANDS = [(1, 1, 'general.descriptives.summary'), (2, 3, 'general.reg.ols')]


def validate(values):
    if not isinstance(values, dict):
        return ['response must be an object']
    errors = []
    for name, schema in CASES.items():
        if name not in values:
            errors.append(f'{name}: response missing')
            continue
        for error in Draft202012Validator(SCHEMAS[schema], registry=REGISTRY).iter_errors(values[name]):
            errors.append(f'{name} at {".".join(map(str, error.absolute_path)) or "<root>"}: {error.message[:300]}')
    if errors:
        return errors
    try:
        before = values['before']
        if before['dataset_id'] != 'fixture' or before['offset'] != 0 or before['row_count'] != 4:
            errors.append('unexpected dataset window')
        if [col['values'] for col in before['columns']] != [[1, 2, 3, 4], [3, 5, 6, 9]]:
            errors.append('unexpected registered dataset values')
        if before != values['after_success'] or before != values['after_failure']:
            errors.append('script changed rows window or dataset revision')
        success = values['success']
        if success['state'] != 'succeeded' or not isinstance(success.get('result'), dict):
            errors.append('batch did not succeed with one result')
        else:
            result = success['result']
            if result['method_id'] != 'script.run.stata' or result['profile'] != 'neutral' or result['seed'] != 0:
                errors.append('batch result identity mismatch')
            commands = result['options_effective'].get('commands')
            if not isinstance(commands, list) or len(commands) != 2:
                errors.append('expected two command metadata entries')
            else:
                for item, (index, line, method) in zip(commands, COMMANDS):
                    if not isinstance(item, dict) or (item.get('command_index'), item.get('source_line'), item.get('method_id')) != (index, line, method):
                        errors.append(f'command {index} metadata mismatch')
            seen, ids, previous = set(), set(), 0
            for category in ('blocks', 'warnings', 'references'):
                previous = 0
                for item in result[category]:
                    index = item.get('command_index')
                    if type(index) is not int or index not in (1, 2):
                        errors.append(f'{category}: invalid command index')
                        continue
                    expected = COMMANDS[index - 1]
                    if index < previous or item.get('source_line') != expected[1] or item.get('method_id') != expected[2]:
                        errors.append(f'{category}: invalid provenance or order')
                    previous = index
                    if category == 'blocks':
                        block_id = item.get('id')
                        if not isinstance(block_id, str) or not block_id.startswith(f'script_command_{index}_') or block_id in ids:
                            errors.append('block ID is missing, duplicated or lacks command prefix')
                        else:
                            ids.add(block_id)
                        seen.add(index)
            if seen != {1, 2}:
                errors.append('expected output blocks from both commands')
        failure = values['failure']
        if failure['state'] != 'failed' or not isinstance(failure.get('error'), dict) or 'result' in failure:
            errors.append('runtime failure must not publish a partial result')
        if values['parse_error']['code'] != 'E_INVALID_REQUEST':
            errors.append('unsupported syntax did not return E_INVALID_REQUEST synchronously')
    except (KeyError, TypeError, IndexError, AttributeError) as exc:
        errors.append(f'invalid response structure: {exc}')
    return errors


def main():
    try:
        value = json.loads(Path(sys.argv[1]).read_text(), parse_constant=lambda x: (_ for _ in ()).throw(ValueError(f'invalid JSON: {x}')))
        errors = validate(value)
    except (OSError, ValueError, IndexError, TypeError) as exc:
        print(f'Script semantics check error: {exc}', file=sys.stderr)
        return 1
    if errors:
        print('\n'.join(errors), file=sys.stderr)
        return 1
    print('Real script batch: schema, provenance/order, fail-fast and read-only row window passed.')
    return 0


if __name__ == '__main__':
    sys.exit(main())
