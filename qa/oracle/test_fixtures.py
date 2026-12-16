#!/usr/bin/env python3
"""Validate generated fixture structure and basic independent invariants."""
import json
import math
import sys
from pathlib import Path


def validate(root):
    files = sorted(Path(root).glob('*/*.json'))
    if len(files) != 120:
        raise ValueError(f'expected 120 fixtures, got {len(files)}')
    counts = {}
    for path in files:
        fixture = json.loads(path.read_text(), parse_constant=lambda value: (_ for _ in ()).throw(ValueError(value)))
        mid = fixture['method_id']
        assert path.parent.name == mid == fixture['request']['method_id']
        assert fixture['profile'] == fixture['request']['profile'] == 'neutral'
        assert fixture['request']['contract'] == '1.0'
        assert fixture['seed'] == fixture['request']['seed']
        assert fixture['r_session_info']
        assert fixture['tolerance'] == {'abs': 1e-10, 'rel': 0}
        columns = fixture['dataset']['columns']
        assert len({len(v) for v in columns.values()}) == 1
        assert all(isinstance(v, (float, int)) and math.isfinite(v) for v in fixture['expected'].values())
        expected = fixture['expected']
        if mid == 'general.descriptives.summary':
            source = columns['z']
            values = sorted(v for v in source if v is not None)
            n = len(values)
            mean = sum(values) / n
            sd = math.sqrt(sum((v - mean)**2 for v in values) / (n-1))
            def quantile(p):
                position = (n-1)*p
                lower = math.floor(position)
                return values[lower] + (position-lower)*(values[math.ceil(position)]-values[lower])
            independent = {'n': n, 'missing': len(source)-n, 'mean': mean, 'sample_std_dev': sd,
                           'standard_error_mean': sd/math.sqrt(n), 'min': values[0],
                           'q1': quantile(.25), 'median': quantile(.5), 'q3': quantile(.75),
                           'max': values[-1], 'iqr': quantile(.75)-quantile(.25)}
            assert expected.keys() == independent.keys()
            assert all(math.isclose(expected[k], v, abs_tol=1e-10, rel_tol=0) for k, v in independent.items())
        elif mid == 'general.reg.ols':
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
        elif mid == 'general.ttest.independent':
            a, b = columns['a'], columns['b']
            mean_a, mean_b = sum(a)/len(a), sum(b)/len(b)
            va = sum((x-mean_a)**2 for x in a) / (len(a)-1)
            vb = sum((x-mean_b)**2 for x in b) / (len(b)-1)
            se2 = va/len(a) + vb/len(b)
            df = se2**2 / ((va/len(a))**2/(len(a)-1) + (vb/len(b))**2/(len(b)-1))
            assert math.isclose(expected['statistic'], (mean_a-mean_b)/math.sqrt(se2), abs_tol=1e-10, rel_tol=1e-10)
            assert math.isclose(expected['df'], df, abs_tol=1e-10, rel_tol=1e-10)
        elif mid == 'general.ttest.paired':
            differences = [a-b for a, b in zip(columns['a'], columns['b'])]
            mean = sum(differences)/len(differences)
            variance = sum((d-mean)**2 for d in differences)/(len(differences)-1)
            assert math.isclose(expected['statistic'], mean/math.sqrt(variance/len(differences)), abs_tol=1e-10, rel_tol=1e-10)
            assert expected['df'] == len(differences)-1
        elif mid == 'general.corr.pearson':
            u, v = columns['u'], columns['v']
            mu, mv = sum(u)/len(u), sum(v)/len(v)
            cross = sum((a-mu)*(b-mv) for a,b in zip(u,v))
            r = cross / math.sqrt(sum((a-mu)**2 for a in u)*sum((b-mv)**2 for b in v))
            assert math.isclose(expected['correlation'], r, abs_tol=1e-10, rel_tol=1e-10)
            assert math.isclose(expected['statistic'], r*math.sqrt((len(u)-2)/(1-r*r)), abs_tol=1e-10, rel_tol=1e-10)
            assert expected['df'] == len(u)-2
        elif mid in ('general.corr.spearman', 'general.corr.kendall_tau_b'):
            x, y = columns['x'], columns['y']
            if mid == 'general.corr.spearman':
                def ranks(values):
                    return [1 + sum(v < value for v in values) + (sum(v == value for v in values)-1)/2 for value in values]
                rx, ry = ranks(x), ranks(y)
                mx, my = sum(rx)/len(rx), sum(ry)/len(ry)
                coefficient = sum((a-mx)*(b-my) for a,b in zip(rx,ry)) / math.sqrt(
                    sum((a-mx)**2 for a in rx) * sum((b-my)**2 for b in ry))
            else:
                concordant = discordant = tied_x = tied_y = 0
                for i in range(len(x)):
                    for j in range(i+1, len(x)):
                        dx, dy = x[i]-x[j], y[i]-y[j]
                        if dx == 0 and dy == 0:
                            continue
                        if dx == 0:
                            tied_x += 1
                        elif dy == 0:
                            tied_y += 1
                        elif dx*dy > 0:
                            concordant += 1
                        else:
                            discordant += 1
                coefficient = (concordant-discordant)/math.sqrt(
                    (concordant+discordant+tied_x)*(concordant+discordant+tied_y))
            assert math.isclose(expected['correlation'], coefficient, abs_tol=1e-10, rel_tol=1e-10)
            assert 0 <= expected['p_value'] <= 1
        elif mid == 'general.assumptions.shapiro_wilk':
            assert len(columns['x']) == 12
            assert 0 <= expected['statistic'] <= 1 and 0 <= expected['p_value'] <= 1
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
