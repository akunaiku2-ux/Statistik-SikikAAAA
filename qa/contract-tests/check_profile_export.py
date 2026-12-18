#!/usr/bin/env python3
"""Independently validate real column profiles and table export responses."""
import json
import sys
from pathlib import Path

from jsonschema import Draft202012Validator
from check_engine_smoke import SCHEMAS, REGISTRY


EXPECTED_PROFILES = {
    'score': {
        'dataset_id': 'profile-v1',
        'column': 'score',
        'missing_count': 2,
        'n_unique': 2,
        'stats': {
            'n': 2,
            'missing': 2,
            'mean': 2.0,
            'sample_std_dev': 1.4142135623730951,
            'standard_error_mean': 1.0,
            'min': 1.0,
            'q1': 1.5,
            'median': 2.0,
            'q3': 2.5,
            'max': 3.0,
            'iqr': 1.0,
        },
        'sparkline_bins': [1, 0, 0, 0, 0, 0, 0, 1],
    },
    'group': {
        'dataset_id': 'profile-v1',
        'column': 'group',
        'missing_count': 2,
        'n_unique': 1,
        'stats': None,
        'sparkline_bins': [0, 0, 0, 0, 0, 0, 0, 0],
    },
}

LATEX_CONTENT = (
    '\\begin{tabular}{rl}\n'
    + '\\toprule\n'
    + 'Nilai, Δ & 東京 ' + r'\\' + '\n'
    + '\\midrule\n'
    + 'a,b & café ' + r'\\' + '\n'
    + '<script> & x"y ' + r'\\' + '\n'
    + '\\bottomrule\n'
    + '\\end{tabular}\n'
)

EXPECTED_EXPORTS = {
    'csv': {
        'format': 'csv',
        'content': '"Nilai, Δ",東京\n"a,b",café\n<script>,"x""y"\n',
    },
    'html': {
        'format': 'html',
        'content': '<table><thead><tr><th>Nilai, Δ</th><th>東京</th></tr></thead><tbody><tr><td>a,b</td><td>café</td></tr><tr><td>&lt;script&gt;</td><td>x&quot;y</td></tr></tbody></table>',
    },
    'latex_booktabs': {'format': 'latex_booktabs', 'content': LATEX_CONTENT},
}

ERROR_CODES = {
    'invalid_column': 'E_INVALID_REQUEST',
    'unsupported': 'E_FILE_FORMAT_UNSUPPORTED',
    'invalid_table': 'E_INVALID_REQUEST',
}

EXPECTED_ROWS = {
    'dataset_id': 'profile-v1',
    'revision': 2,
    'offset': 0,
    'row_count': 4,
    'columns': [
        {
            'index': 0,
            'name': 'score',
            'values': [1.0, None, 3.0, 99.0],
            'user_missing_flags': [False, False, False, True],
        },
        {
            'index': 1,
            'name': 'group',
            'values': ['red', 'blue', 'red', None],
            'user_missing_flags': [False, True, False, False],
        },
    ],
}


def same_json(actual, expected):
    """Compare JSON values without treating booleans as numbers."""
    if isinstance(expected, dict):
        return (isinstance(actual, dict) and set(actual) == set(expected)
                and all(same_json(actual[key], expected[key]) for key in expected))
    if isinstance(expected, list):
        return (isinstance(actual, list) and len(actual) == len(expected)
                and all(same_json(a, e) for a, e in zip(actual, expected)))
    if isinstance(expected, bool) or expected is None:
        return actual is expected
    if isinstance(expected, (int, float)):
        return (type(actual) in (int, float) and not isinstance(actual, bool)
                and actual == expected)
    return type(actual) is type(expected) and actual == expected


def validate(value):
    errors = []
    try:
        serialized = json.dumps(value, ensure_ascii=False, allow_nan=False)
        if 'panicked at' in serialized.casefold():
            errors.append('panic text in response')
        for name, schema in (
            ('before', 'dataset-info'),
            ('after', 'dataset-info'),
            ('before_rows', 'rows-window'),
            ('after_rows', 'rows-window'),
        ):
            if name not in value:
                errors.append(f'{name}: response missing')
                continue
            errors.extend(
                f'{name}: {error.message[:200]}'
                for error in Draft202012Validator(
                    SCHEMAS[schema], registry=REGISTRY
                ).iter_errors(value[name])
            )
        for name in ERROR_CODES:
            if name not in value:
                errors.append(f'{name}: response missing')
                continue
            errors.extend(
                f'{name}: {error.message[:200]}'
                for error in Draft202012Validator(
                    SCHEMAS['error'], registry=REGISTRY
                ).iter_errors(value[name])
            )
        for name, expected in EXPECTED_PROFILES.items():
            if not same_json(value.get(name), expected):
                errors.append(f'{name}: profile mismatch')
        for name, expected in EXPECTED_EXPORTS.items():
            if not same_json(value.get(name), expected):
                errors.append(f'{name}: export mismatch')
        for name, expected_code in ERROR_CODES.items():
            if not isinstance(value.get(name), dict) or value[name].get('code') != expected_code:
                errors.append(f'{name}: expected {expected_code}')
        if not same_json(value.get('before'), value.get('after')):
            errors.append('read-only profile/export calls changed dataset metadata')
        if not same_json(value.get('before_rows'), EXPECTED_ROWS):
            errors.append('before_rows: raw fixture mismatch')
        if not same_json(value.get('after_rows'), EXPECTED_ROWS):
            errors.append('after_rows: raw fixture mismatch')
        if not same_json(value.get('before_rows'), value.get('after_rows')):
            errors.append('read-only profile/export calls changed raw dataset rows')
        info = value.get('before')
        if isinstance(info, dict) and (
            info.get('dataset_id') != 'profile-v1'
            or info.get('n_rows') != 4
            or info.get('n_cols') != 2
        ):
            errors.append('profile fixture metadata mismatch')
    except (AttributeError, KeyError, TypeError, ValueError, IndexError, OverflowError) as exc:
        errors.append(f'invalid profile/export response: {exc}')
    return errors


def main():
    try:
        value = json.loads(
            Path(sys.argv[1]).read_text(encoding='utf-8'),
            parse_constant=lambda x: (_ for _ in ()).throw(ValueError(x)),
        )
        errors = validate(value)
    except (OSError, ValueError, IndexError, TypeError) as exc:
        print(f'Profile/export check failed: {exc}', file=sys.stderr)
        return 1
    if errors:
        print('\n'.join(errors), file=sys.stderr)
        return 1
    print('::notice::Host profile/export: numeric and categorical profiles, CSV/HTML/LaTeX bytes, error paths, and read-only metadata/raw rows passed; not JNI.')
    return 0


if __name__ == '__main__':
    sys.exit(main())
