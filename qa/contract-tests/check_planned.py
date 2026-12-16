#!/usr/bin/env python3
"""Check every catalog-planned method against real validation and job schemas."""
import json
import sys
from pathlib import Path
from jsonschema import Draft202012Validator
from check_engine_smoke import REGISTRY, SCHEMAS


def validate(catalog, records):
    errors = []
    if not isinstance(catalog, dict) or not isinstance(catalog.get('methods'), list) or not isinstance(records, list):
        return ['invalid catalog or planned responses']
    planned = {m['id'] for m in catalog['methods'] if isinstance(m, dict) and m.get('status') == 'planned' and isinstance(m.get('id'), str)}
    observed = set()
    for record in records:
        if not isinstance(record, dict) or not isinstance(record.get('id'), str):
            errors.append('invalid planned response record')
            continue
        identity = record['id']
        if identity in observed:
            errors.append(f'{identity}: duplicate response')
        observed.add(identity)
        for field, schema in (('validation', 'validate-result'), ('poll', 'job-poll')):
            value = record.get(field)
            for error in Draft202012Validator(SCHEMAS[schema], registry=REGISTRY).iter_errors(value):
                errors.append(f'{identity} {field}: {error.message}')
        validation, poll = record.get('validation'), record.get('poll')
        issues = validation.get('issues') if isinstance(validation, dict) else None
        if not isinstance(validation, dict) or validation.get('ok') is not False or not isinstance(issues, list) or not any(
            isinstance(issue, dict) and issue.get('code') == 'E_METHOD_NOT_IMPLEMENTED' for issue in issues
        ):
            errors.append(f'{identity}: validation must report E_METHOD_NOT_IMPLEMENTED')
        if not isinstance(poll, dict) or poll.get('state') != 'failed' or not isinstance(poll.get('error'), dict) or poll['error'].get('code') != 'E_METHOD_NOT_IMPLEMENTED':
            errors.append(f'{identity}: job must fail with E_METHOD_NOT_IMPLEMENTED')
    if observed != planned:
        errors.append(f'planned ID coverage mismatch; missing={sorted(planned-observed)}, extra={sorted(observed-planned)}')
    try:
        serialized = json.dumps(records, ensure_ascii=False, allow_nan=False)
        if 'panicked at' in serialized.casefold():
            errors.append('panic text leaked from planned method')
    except (ValueError, TypeError):
        errors.append('planned responses contain non-finite or non-JSON values')
    return errors


def main():
    try:
        catalog, records = (json.loads(Path(path).read_text(), parse_constant=lambda value: (_ for _ in ()).throw(ValueError(f'invalid JSON number: {value}'))) for path in sys.argv[1:3])
        errors = validate(catalog, records)
    except (OSError, ValueError, TypeError) as exc:
        print(f'Planned method check error: {exc}', file=sys.stderr)
        return 1
    if errors:
        print('\n'.join(errors[:20]), file=sys.stderr)
        return 1
    print(f'::notice::All {len(records)} planned methods returned E_METHOD_NOT_IMPLEMENTED.')
    return 0


if __name__ == '__main__':
    sys.exit(main())
