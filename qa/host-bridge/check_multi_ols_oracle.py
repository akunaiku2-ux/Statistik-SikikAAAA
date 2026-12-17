#!/usr/bin/env python3
"""Compare captured real host Kotlin/JNA OLS jobs to base-R multi fixtures."""
import json
import sys
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parents[1] / 'engine-probe'))
from check_multi_ols import compare


def validate(directory, polls):
    files = sorted(Path(directory).glob('multi_*.json'))
    if len(files) != 12 or not isinstance(polls, dict) or set(polls) != {p.name for p in files}:
        raise ValueError('expected exactly 12 multivariable fixtures and matching bridge polls')
    results = {}
    for path in files:
        fixture = json.loads(path.read_text(encoding='utf-8'), parse_constant=lambda x: (_ for _ in ()).throw(ValueError(x)))
        results[path.name] = compare(fixture, polls[path.name])
    return results


def main():
    try:
        polls = json.loads(Path(sys.argv[2]).read_text(encoding='utf-8'), parse_constant=lambda x: (_ for _ in ()).throw(ValueError(x)))
        results = validate(sys.argv[1], polls)
        failed = {name: result for name, result in results.items() if result['status'] != 'pass'}
        if failed:
            raise ValueError(json.dumps(failed, ensure_ascii=True, allow_nan=False))
    except (IndexError, OSError, ValueError, TypeError, KeyError) as exc:
        print(f'Host Kotlin/JNA multivariable OLS oracle failed: {exc}', file=sys.stderr)
        return 1
    print(f'{len(results)}/12 multivariable R OLS cases passed through host Kotlin/JNA; not Android device JNI.')
    return 0


if __name__ == '__main__':
    sys.exit(main())
