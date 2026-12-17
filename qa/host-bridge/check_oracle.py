#!/usr/bin/env python3
"""Compare polls captured through host Kotlin/JNA gateway with independent R fixtures."""
import json
import sys
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parents[1] / 'engine-probe'))
from check_summary import compare


def validate(directory, polls):
    files = sorted(Path(directory).glob('summary_*.json'))
    if len(files) != 12 or not isinstance(polls, dict) or set(polls) != {f.name for f in files}:
        raise ValueError('expected exactly 12 fixtures and matching real bridge polls')
    results = {}
    for path in files:
        fixture = json.loads(path.read_text(encoding='utf-8'), parse_constant=lambda x: (_ for _ in ()).throw(ValueError(x)))
        results[path.name] = compare(fixture, polls[path.name])
    return results


def main():
    try:
        polls = json.loads(Path(sys.argv[2]).read_text(encoding='utf-8'), parse_constant=lambda x: (_ for _ in ()).throw(ValueError(x)))
        results = validate(sys.argv[1], polls)
        failed = {name: value for name, value in results.items() if value['status'] != 'pass'}
        if failed:
            raise ValueError(json.dumps(failed, ensure_ascii=True))
    except (IndexError, OSError, ValueError, TypeError, KeyError) as exc:
        print(f'Host Kotlin/JNA summary oracle failed: {exc}', file=sys.stderr)
        return 1
    print(f'{len(results)}/12 R summary cases passed through host Kotlin/JNA; not Android device JNI.')
    return 0


if __name__ == '__main__':
    sys.exit(main())
