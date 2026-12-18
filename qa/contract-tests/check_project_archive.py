#!/usr/bin/env python3
"""Check bounded host project ZIP smoke; this is not a Parquet project test."""
import json
import sys
from pathlib import Path


def validate(value):
    try:
        if "panicked at" in json.dumps(value, allow_nan=False).casefold():
            raise ValueError("panic in response")
        if value['before'] != value['after'] or value['before_rows'] != value['after_rows']:
            raise ValueError('project operations changed dataset metadata')
        if value['saved']['status'] != 'saved':
            raise ValueError('save did not report success')
        opened = value['original']
        if (opened['status'], opened['format'], opened['format_version']) != ('opened', 'sforge', '1.0'):
            raise ValueError('unexpected archive result')
        if opened['project']['project_id'] != 'platform-probe':
            raise ValueError('project identity mismatch')
        binding = opened['dataset_binding']
        if (binding['status'], binding['dataset_id'], binding['revision'], binding['row_count'], binding['column_count']) != ('matched', 'fixture', 0, 4, 2):
            raise ValueError('dataset binding mismatch')
        if value['saved']['dataset_binding'] != binding or value['regular'] != opened:
            raise ValueError('Python ZIP archive changed the project or binding')
        for name in ('symlink', 'traversal'):
            if value[name]['code'] != 'E_FILE_FORMAT_UNSUPPORTED':
                raise ValueError(f'{name}: unexpected rejection code')
        return []
    except (TypeError, KeyError, ValueError) as error:
        return [str(error)]


def main():
    try:
        errors = validate(json.loads(Path(sys.argv[1]).read_text(encoding='utf-8'),
                                     parse_constant=lambda x: (_ for _ in ()).throw(ValueError(x))))
    except (IndexError, OSError, ValueError) as error:
        errors = [str(error)]
    if errors:
        print('\n'.join(errors), file=sys.stderr)
        return 1
    print('::notice::Bounded host sforge ZIP: Python regular file accepted; symlink/traversal rejected; not Parquet or JNI.')
    return 0


if __name__ == '__main__':
    sys.exit(main())
