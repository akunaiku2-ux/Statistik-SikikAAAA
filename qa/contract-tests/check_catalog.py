#!/usr/bin/env python3
"""Check a real list_methods() response against the v1 registry and schema."""
import argparse
import json
import re
import sys
from pathlib import Path

from jsonschema import Draft202012Validator

ROOT = Path(__file__).resolve().parents[2]


def registry_ids(charter):
    section = charter.split('## A.8 ', 1)[1].split('## A.9 ', 1)[0]
    listing = section.split('```', 2)[1]
    result = set()
    context = None
    for raw in listing.splitlines():
        line = re.sub(r'\([^)]*\)', '', raw)
        for match in re.finditer(r'(?<![a-z_0-9])(?:[a-z]+\.[a-z_0-9]+\.[a-z_0-9]+|\.[a-z_0-9]+)', line):
            token = match.group()
            if token.startswith('.'):
                if context is None:
                    raise ValueError('registry abbreviation before a full method ID')
                method = context + token
            else:
                method = token
                context = '.'.join(method.split('.')[:2])
            if method in result:
                raise ValueError(f'duplicate ID in charter: {method}')
            result.add(method)
    if not result:
        raise ValueError('empty registry')
    return result


def validate(catalog, schema, required):
    errors = []
    for error in Draft202012Validator(schema).iter_errors(catalog):
        errors.append(f"schema at {'.'.join(map(str, error.absolute_path)) or '<root>'}: {error.message}")
    if errors:
        return errors
    ids = [m['id'] for m in catalog['methods']]
    if len(set(ids)) != len(ids):
        errors.append('duplicate method IDs')
    missing = sorted(required - set(ids))
    if missing:
        errors.append('missing registry IDs: ' + ', '.join(missing))
    if 'panicked at' in json.dumps(catalog, ensure_ascii=False).casefold():
        errors.append('catalog contains panic text')
    return errors


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('catalog', type=Path, help='JSON output from real list_methods()')
    args = parser.parse_args()
    try:
        raw = args.catalog.read_text(encoding='utf-8')
        catalog = json.loads(raw, parse_constant=lambda value: (_ for _ in ()).throw(ValueError(f'non-JSON constant {value}')))
        schema = json.loads((ROOT / 'contracts/v1/catalog.schema.json').read_text())
        required = registry_ids((ROOT / 'docs/CHARTER.md').read_text())
        errors = validate(catalog, schema, required)
    except (OSError, ValueError, KeyError, IndexError) as exc:
        print(f'Catalog check error: {exc}', file=sys.stderr)
        return 1
    if errors:
        print('\n'.join(errors), file=sys.stderr)
        return 1
    print(f'Catalog valid: {len(catalog["methods"])} methods, {len(required)} required registry IDs present.')
    return 0


if __name__ == '__main__':
    sys.exit(main())
