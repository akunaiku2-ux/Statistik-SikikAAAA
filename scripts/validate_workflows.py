#!/usr/bin/env python3
"""Check YAML syntax and low-cost workflow trigger invariants."""
import sys
from pathlib import Path

import yaml


def validate(path):
    document = yaml.load(path.read_text(encoding='utf-8'), Loader=yaml.BaseLoader)
    if not isinstance(document, dict):
        raise ValueError('workflow must be a mapping')
    events = document.get('on')
    if not isinstance(events, dict):
        raise ValueError('workflow triggers must be a mapping')
    if 'pull_request_target' in events:
        raise ValueError('pull_request_target is not allowed')
    for event in ('push', 'pull_request'):
        if event in events:
            config = events[event]
            if not isinstance(config, dict) or config.get('branches') != ['main']:
                raise ValueError(f'{event} must target main only')
    concurrency = document.get('concurrency')
    if not isinstance(concurrency, dict) or not all(x in concurrency.get('group', '') for x in ('github.workflow', 'github.ref')):
        raise ValueError('concurrency group must include workflow and ref')
    if concurrency.get('cancel-in-progress') not in ('true', 'false'):
        raise ValueError('cancel-in-progress must be explicit')
    if path.name != 'release.yml' and concurrency['cancel-in-progress'] != 'true':
        raise ValueError('non-release workflows must cancel superseded runs')
    jobs = document.get('jobs')
    if not isinstance(jobs, dict) or not jobs:
        raise ValueError('workflow needs jobs')
    for name, job in jobs.items():
        if not isinstance(job, dict) or not str(job.get('timeout-minutes', '')).isdigit() or int(job['timeout-minutes']) <= 0:
            raise ValueError(f'job {name} needs a positive timeout')


def main():
    paths = sorted((Path(__file__).resolve().parents[1] / '.github/workflows').glob('*.yml'))
    if not paths:
        print('No workflows found', file=sys.stderr)
        return 1
    errors = []
    for path in paths:
        try:
            validate(path)
            print(f'OK {path.name}')
        except (yaml.YAMLError, OSError, ValueError) as exc:
            errors.append(f'{path.name}: {exc}')
    if errors:
        print('\n'.join(errors), file=sys.stderr)
        return 1
    return 0


if __name__ == '__main__':
    sys.exit(main())
