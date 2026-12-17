#!/usr/bin/env python3
"""Reject a real successful script job whose poll result violates v1 schema."""
import json
import sys
from pathlib import Path
from jsonschema import Draft202012Validator
from referencing import Registry, Resource

ROOT = Path(__file__).resolve().parents[2] / 'contracts/v1'
SCHEMAS = {p.name.removesuffix('.schema.json'): json.loads(p.read_text()) for p in ROOT.glob('*.schema.json')}
REGISTRY = Registry().with_resources((v['$id'], Resource.from_contents(v)) for v in SCHEMAS.values())


def validate(poll):
    errors = []
    for error in Draft202012Validator(SCHEMAS['job-poll'], registry=REGISTRY).iter_errors(poll):
        path = '.'.join(map(str, error.absolute_path)) or '<root>'
        if error.validator == 'type':
            actual = 'array' if isinstance(error.instance, list) else type(error.instance).__name__
            errors.append(f'{path}: expected {error.validator_value}, got {actual}')
        else:
            errors.append(f'{path}: {error.message[:500]}')
    if isinstance(poll, dict) and poll.get('state') != 'succeeded':
        errors.append('supported script did not complete successfully')
    if isinstance(poll, dict) and poll.get('state') == 'succeeded' and 'result' not in poll:
        errors.append('successful script job has no result')
    return errors


def main():
    try:
        poll = json.loads(Path(sys.argv[1]).read_text(), parse_constant=lambda x: (_ for _ in ()).throw(ValueError(f'invalid JSON: {x}')))
        errors = validate(poll)
    except (OSError, ValueError, IndexError, TypeError) as exc:
        print(f'Script contract check error: {exc}', file=sys.stderr)
        return 1
    if errors:
        print('\n'.join(errors), file=sys.stderr)
        return 1
    print('Real script poll conforms to v1 job-poll/result schema.')
    return 0


if __name__ == '__main__':
    sys.exit(main())
