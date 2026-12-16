#!/usr/bin/env python3
"""Validate generated fixture structure and basic independent invariants."""
import json
import math
import sys
from pathlib import Path


def validate(root):
    files = sorted(Path(root).glob('*/*.json'))
    if len(files) != 36:
        raise ValueError(f'expected 36 fixtures, got {len(files)}')
    counts = {}
    for path in files:
        fixture = json.loads(path.read_text(), parse_constant=lambda value: (_ for _ in ()).throw(ValueError(value)))
        mid = fixture['method_id']
        assert path.parent.name == mid == fixture['request']['method_id']
        assert fixture['profile'] == fixture['request']['profile'] == 'neutral'
        assert fixture['request']['contract'] == '1.0'
        assert fixture['seed'] == fixture['request']['seed']
        assert fixture['r_session_info']
        assert fixture['tolerance'] == {'abs': 1e-10, 'rel': 1e-10}
        columns = fixture['dataset']['columns']
        assert len({len(v) for v in columns.values()}) == 1
        assert all(isinstance(v, (float, int)) and math.isfinite(v) for v in fixture['expected'].values())
        expected = fixture['expected']
        if mid == 'general.reg.ols':
            x, y = columns['x'], columns['y']
            mx, my = sum(x) / len(x), sum(y) / len(y)
            slope = sum((a-mx)*(b-my) for a, b in zip(x, y)) / sum((a-mx)**2 for a in x)
            assert math.isclose(expected['slope'], slope, abs_tol=1e-10, rel_tol=1e-10)
            assert math.isclose(expected['intercept'], my - slope*mx, abs_tol=1e-10, rel_tol=1e-10)
        elif mid == 'general.ttest.one_sample':
            values = columns['z']
            mean = sum(values) / len(values)
            se = math.sqrt(sum((v-mean)**2 for v in values) / (len(values)-1) / len(values))
            assert math.isclose(expected['statistic'], (mean-5)/se, abs_tol=1e-10, rel_tol=1e-10)
        elif mid == 'general.anova.oneway':
            labels, values = columns['group'], columns['value']
            groups = {label: [v for label2, v in zip(labels, values) if label2 == label] for label in set(labels)}
            grand = sum(values) / len(values)
            between = sum(len(g) * (sum(g) / len(g) - grand) ** 2 for g in groups.values())
            within = sum(sum((v - sum(g)/len(g)) ** 2 for v in g) for g in groups.values())
            df_between, df_within = len(groups)-1, len(values)-len(groups)
            f = (between / df_between) / (within / df_within)
            assert math.isclose(expected['f_statistic'], f, abs_tol=1e-10, rel_tol=1e-10)
            assert expected['df_between'] == df_between and expected['df_within'] == df_within
            assert 0 <= expected['p_value'] <= 1
        else:
            raise ValueError(f'unexpected method {mid}')
        counts[mid] = counts.get(mid, 0) + 1
    assert set(counts.values()) == {12}
    print(f'Validated {len(files)} fixtures: {counts}')


if __name__ == '__main__':
    validate(sys.argv[1])
