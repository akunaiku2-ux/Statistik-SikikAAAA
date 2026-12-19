#!/usr/bin/env python3
"""Validate generated fixture structure and basic independent invariants."""
import json
import math
import sys
from pathlib import Path


def validate(root):
    files = sorted(Path(root).glob('*/*.json'))
    if len(files) != 231:
        raise ValueError(f'expected 231 fixtures, got {len(files)}')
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
            deviations = [value - mean for value in values]
            m2 = sum(value**2 for value in deviations) / n
            m3 = sum(value**3 for value in deviations) / n
            m4 = sum(value**4 for value in deviations) / n
            g1 = m3 / m2**1.5
            g2 = m4 / m2**2 - 3
            independent = {'n': n, 'missing': len(source)-n, 'mean': mean, 'sample_std_dev': sd,
                           'standard_error_mean': sd/math.sqrt(n), 'min': values[0],
                           'q1': quantile(.25), 'median': quantile(.5), 'q3': quantile(.75),
                           'max': values[-1], 'iqr': quantile(.75)-quantile(.25),
                           'skewness': g1 * math.sqrt(n*(n-1)) / (n-2),
                           'excess_kurtosis': ((n+1)*g2+6)*(n-1)/((n-2)*(n-3)),
                           'standard_error_skewness': math.sqrt(6*n*(n-1)/((n-2)*(n+1)*(n+3))),
                           'standard_error_excess_kurtosis': math.sqrt(24*n*(n-1)**2/((n-3)*(n-2)*(n+3)*(n+5)))}
            expected_fields = set(independent) | {'mean_ci_95_lower', 'mean_ci_95_upper'}
            if set(expected) != expected_fields:
                message = f'{path}: summary expected fields differ; missing={sorted(expected_fields-set(expected))}, extra={sorted(set(expected)-expected_fields)}'
                print(f'::error title=Summary fixture shape::{message}', file=sys.stderr)
                raise ValueError(message)
            for key, reference in independent.items():
                if not math.isclose(expected[key], reference, abs_tol=1e-10, rel_tol=0):
                    message = f'{path}: {key} stored={expected[key]!r}, independently recomputed={reference!r}'
                    print(f'::error title=Summary fixture numeric mismatch::{message}', file=sys.stderr)
                    raise ValueError(message)
            if not expected['mean_ci_95_lower'] <= mean <= expected['mean_ci_95_upper'] or not expected['mean_ci_95_lower'] < expected['mean_ci_95_upper']:
                message = f'{path}: 95% t interval does not contain the sample mean with positive width'
                print(f'::error title=Summary fixture CI invariant::{message}', file=sys.stderr)
                raise ValueError(message)
        elif mid == 'general.descriptives.explore':
            source = columns['z']
            values = sorted(v for v in source if v is not None)
            n = len(values)
            mean = sum(values) / n
            sd = math.sqrt(sum((v - mean)**2 for v in values) / (n-1))
            def quantile(p):
                position = (n-1)*p
                lower = math.floor(position)
                return values[lower] + (position-lower)*(values[math.ceil(position)]-values[lower])
            deviations = [v - mean for v in values]
            m2 = sum(d**2 for d in deviations) / n
            m3 = sum(d**3 for d in deviations) / n
            m4 = sum(d**4 for d in deviations) / n
            g1 = m3 / m2**1.5
            g2 = m4 / m2**2 - 3
            independent = {
                'n': n, 'missing': len(source)-n, 'mean': mean,
                'sample_std_dev': sd, 'standard_error_mean': sd/math.sqrt(n),
                'min': values[0], 'q1': quantile(.25), 'median': quantile(.5),
                'q3': quantile(.75), 'max': values[-1], 'iqr': quantile(.75)-quantile(.25),
                'skewness': g1 * math.sqrt(n*(n-1)) / (n-2),
                'kurtosis': ((n+1)*g2+6)*(n-1)/((n-2)*(n-3)),
                'skewness_standard_error': math.sqrt(6*n*(n-1)/((n-2)*(n+1)*(n+3))),
                'kurtosis_standard_error': math.sqrt(24*n*(n-1)**2/((n-3)*(n-2)*(n+3)*(n+5))),
            }
            assert set(expected) == set(independent) | {'mean_ci95_low', 'mean_ci95_high'}
            assert all(math.isclose(expected[k], v, abs_tol=1e-10, rel_tol=0)
                       for k, v in independent.items())
            assert expected['mean_ci95_low'] <= mean <= expected['mean_ci95_high']
            assert expected['mean_ci95_low'] < expected['mean_ci95_high']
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
        elif mid == 'general.anova.ancova':
            assert set(columns) == {'group', 'x', 'outcome'}
            assert len(columns['group']) == 8
            assert expected['factor_df_effect'] == 1
            assert expected['factor_df_error'] == 5
            assert math.isclose(expected['factor_sum_squares'], 18.0, abs_tol=1e-12)
            assert math.isclose(expected['factor_f_statistic'], 11.25, abs_tol=1e-12)
            assert math.isclose(expected['partial_eta_squared'], 18/26, abs_tol=1e-12)
            assert 0 <= expected['factor_p_value'] <= 1
        elif mid == 'general.anova.manova':
            assert set(columns) == {'group', 'first', 'second'}
            assert len(columns['group']) == 8
            assert expected['n'] == 8
            assert math.isclose(expected['pillai_trace'], 5/6, abs_tol=1e-12)
            assert math.isclose(expected['approx_f'], 12.5, abs_tol=1e-12)
            assert expected['df_effect'] == 2 and expected['df_error'] == 5
            assert math.isclose(expected['p_value'], (1/6)**2.5, abs_tol=1e-12)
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
        elif mid == 'general.corr.partial':
            x, y, z = (columns[k] for k in ('x', 'y', 'control'))
            def residuals(v):
                mz, mv = sum(z)/len(z), sum(v)/len(v)
                slope = sum((a-mz)*(b-mv) for a,b in zip(z,v)) / sum((a-mz)**2 for a in z)
                return [b - mv - slope*(a-mz) for a,b in zip(z,v)]
            rx, ry = residuals(x), residuals(y)
            r = sum(a*b for a,b in zip(rx,ry)) / math.sqrt(sum(a*a for a in rx)*sum(b*b for b in ry))
            df = len(x)-3
            assert math.isclose(expected['correlation'], r, abs_tol=1e-10, rel_tol=0)
            assert math.isclose(expected['statistic'], r*math.sqrt(df/(1-r*r)), abs_tol=1e-10, rel_tol=0)
            assert expected['df'] == df and 0 <= expected['p_value'] <= 1
        elif mid == 'general.reliability.cronbach_alpha':
            items = [columns[k] for k in ('item1', 'item2', 'item3')]
            def variance(v):
                mean = sum(v)/len(v)
                return sum((x-mean)**2 for x in v)/(len(v)-1)
            alpha = 1.5 * (1 - sum(variance(v) for v in items)/variance([sum(row) for row in zip(*items)]))
            assert math.isclose(expected['alpha'], alpha, abs_tol=1e-10, rel_tol=0)
            assert expected['n'] == len(items[0]) and expected['n_items'] == len(items)
        elif mid in ('general.nonpar.mann_whitney', 'general.nonpar.wilcoxon'):
            a, b = columns['a'], columns['b']
            if mid.endswith('mann_whitney'):
                combined = a+b
                ranks = [1 + sum(v < x for v in combined) + (sum(v == x for v in combined)-1)/2 for x in combined]
                statistic = sum(ranks[:len(a)]) - len(a)*(len(a)+1)/2
            else:
                differences = [x-y for x,y in zip(a,b) if x != y]
                absolute = list(map(abs, differences))
                ranks = [1 + sum(v < x for v in absolute) + (sum(v == x for v in absolute)-1)/2 for x in absolute]
                statistic = sum(rank for rank, diff in zip(ranks,differences) if diff > 0)
            assert math.isclose(expected['statistic'], statistic, abs_tol=1e-10, rel_tol=0)
            assert 0 <= expected['p_value'] <= 1
        elif mid in ('general.nonpar.kruskal_wallis', 'general.assumptions.bartlett'):
            labels, data = columns['group'], columns['value']
            groups = [[v for label, v in zip(labels, data) if label == g] for g in sorted(set(labels))]
            n, k = len(data), len(groups)
            if mid.endswith('kruskal_wallis'):
                ranks = [1 + sum(v < x for v in data) + (sum(v == x for v in data)-1)/2 for x in data]
                ties = sum(data.count(x)**3-data.count(x) for x in set(data))
                correction = 1 - ties/(n**3-n)
                statistic = (12/(n*(n+1))*sum(sum(rank for rank, label in zip(ranks,labels) if label == g)**2/len(group) for g,group in zip(sorted(set(labels)),groups)) - 3*(n+1))/correction
            else:
                variances = [sum((v-sum(group)/len(group))**2 for v in group)/(len(group)-1) for group in groups]
                pooled = sum((len(group)-1)*var for group,var in zip(groups,variances))/(n-k)
                numerator = (n-k)*math.log(pooled) - sum((len(group)-1)*math.log(var) for group,var in zip(groups,variances))
                correction = 1 + (sum(1/(len(group)-1) for group in groups) - 1/(n-k))/(3*(k-1))
                statistic = numerator/correction
            assert math.isclose(expected['statistic'], statistic, abs_tol=1e-10, rel_tol=0)
            assert expected['df'] == k-1 and 0 <= expected['p_value'] <= 1
        elif mid == 'general.dimred.pca':
            eigen = [expected[f'eigen{i}'] for i in range(1,4)]
            proportions = [expected[f'proportion{i}'] for i in range(1,4)]
            assert all(v > 0 for v in eigen) and eigen == sorted(eigen, reverse=True)
            assert math.isclose(sum(eigen), 3, abs_tol=1e-10, rel_tol=0)
            assert all(math.isclose(p, e/sum(eigen), abs_tol=1e-10, rel_tol=0) for p,e in zip(proportions,eigen))
        elif mid == 'general.descriptives.frequencies':
            frequencies = [expected[f'frequency_{i}'] for i in range(1,4)]
            assert frequencies == [4, 4, 4] and sum(frequencies) == len(columns['x'])
        elif mid in ('general.assumptions.anderson_darling', 'general.assumptions.ks_lilliefors'):
            assert expected['n'] == len(columns['x']) and expected['missing'] == 0
            assert expected['statistic'] >= 0
            if mid.endswith('ks_lilliefors'): assert expected['statistic'] <= 1
            else: assert 0 <= expected['p_value'] <= 1
        elif mid in ('general.assumptions.brown_forsythe', 'general.assumptions.levene'):
            groups, values = columns['group'], columns['x']
            assert len(groups) == len(values) == expected['n']
            assert expected['missing'] == 0
            assert expected['df1'] == len(set(groups))-1
            assert expected['df2'] == len(values)-len(set(groups))
            assert expected['statistic'] >= 0 and 0 <= expected['p_value'] <= 1
        elif mid == 'general.crosstabs.mcnemar':
            assert expected['n'] == len(columns['first'])
            assert expected['discordant'] == sum(a != b for a,b in zip(columns['first'],columns['second']))
            assert expected['df'] == 1 and expected['statistic'] >= 0 and 0 <= expected['p_value'] <= 1
        elif mid == 'general.crosstabs.cochran_q':
            assert expected['n'] == expected['complete_rows'] == len(columns['c1'])
            assert expected['conditions'] == 3 and expected['missing'] == 0
            assert expected['df'] == 2 and expected['statistic'] >= 0 and 0 <= expected['p_value'] <= 1
        elif mid == 'general.crosstabs.mantel_haenszel':
            assert expected['n'] == len(columns['rows']) and expected['strata'] == len(set(columns['strata']))
            assert expected['df'] == 1 and expected['statistic'] >= 0 and 0 <= expected['p_value'] <= 1
            assert expected['common_odds_ratio'] > 0
        elif mid == 'general.crosstabs.cohens_kappa':
            assert expected['n'] == len(columns['first'])
            assert 0 <= expected['observed_agreement'] <= 1
            assert 0 <= expected['chance_agreement'] < 1
            assert -1 <= expected['kappa'] <= 1
        elif mid == 'general.crosstabs.association':
            assert expected['pearson_statistic'] >= 0
            assert expected['pearson_df'] == 2 and 0 <= expected['pearson_p_value'] <= 1
        elif mid == 'general.anova.twoway':
            assert set(expected) == {'factor_a_f', 'factor_b_f', 'interaction_f'}
            assert all(value >= 0 for value in expected.values())
        elif mid in ('general.posthoc.tukey', 'general.posthoc.bonferroni'):
            groups, outcome = columns['group'], columns['outcome']
            labels = sorted(set(groups))
            assert labels == ['A', 'B'] and len(groups) == len(outcome) == 6
            samples = [[y for label, y in zip(groups, outcome) if label == level] for level in labels]
            means = [sum(sample) / len(sample) for sample in samples]
            df = len(outcome) - len(labels)
            mse = sum(sum((y - mean) ** 2 for y in sample) for sample, mean in zip(samples, means)) / df
            difference = means[0] - means[1]
            multiplier = 0.5 if mid == 'general.posthoc.tukey' else 1.0
            se = math.sqrt(multiplier * mse * sum(1 / len(sample) for sample in samples))
            statistic = abs(difference) / se
            assert math.isclose(expected['difference'], difference, abs_tol=1e-10, rel_tol=0)
            assert math.isclose(expected['se'], se, abs_tol=1e-10, rel_tol=0)
            assert math.isclose(expected['statistic'], statistic, abs_tol=1e-10, rel_tol=0)
            assert 0 <= expected.get('p_adjusted', 0) <= 1
            if mid == 'general.posthoc.tukey':
                assert set(expected) == {'difference', 'se', 'statistic'}
            else:
                assert set(expected) == {'difference', 'se', 'lower', 'upper', 'statistic', 'p_adjusted'}
                assert expected['lower'] <= difference <= expected['upper']
        else:
            raise ValueError(f'unexpected method {mid}')
        counts[mid] = counts.get(mid, 0) + 1
    assert all(value == 12 for method,value in counts.items() if method not in {
        'general.descriptives.frequencies', 'general.assumptions.anderson_darling',
        'general.assumptions.brown_forsythe', 'general.assumptions.ks_lilliefors',
        'general.assumptions.levene', 'general.crosstabs.association',
        'general.crosstabs.cochran_q', 'general.crosstabs.cohens_kappa',
        'general.crosstabs.mantel_haenszel', 'general.crosstabs.mcnemar',
        'general.anova.twoway', 'general.anova.ancova', 'general.anova.manova',
        'general.posthoc.tukey', 'general.posthoc.bonferroni'})
    assert all(counts.get(method) == 1 for method in {
        'general.descriptives.frequencies', 'general.assumptions.anderson_darling',
        'general.assumptions.brown_forsythe', 'general.assumptions.ks_lilliefors',
        'general.assumptions.levene', 'general.crosstabs.association',
        'general.crosstabs.cochran_q', 'general.crosstabs.cohens_kappa',
        'general.crosstabs.mantel_haenszel', 'general.crosstabs.mcnemar',
        'general.anova.twoway', 'general.anova.ancova', 'general.anova.manova',
        'general.posthoc.tukey', 'general.posthoc.bonferroni'})
    print(f'Validated {len(files)} fixtures: {counts}')


if __name__ == '__main__':
    validate(sys.argv[1])
