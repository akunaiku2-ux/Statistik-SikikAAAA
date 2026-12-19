# Tukey–Kramer all-pairs procedure

## Method scope and assumptions

This implementation compares every pair of independent group means with a pooled within-group variance. It requires at least two observations in each observed group and positive residual degrees of freedom. The classical Tukey procedure relies on independent, approximately normal within-group errors with a common variance. The Tukey–Kramer extension supports unequal group sizes, not unequal population variances. It must not be presented as fixing heteroscedasticity; with substantial variance heterogeneity, use a method designed for that problem (for example, Games–Howell).

No omnibus-ANOVA significance gate is imposed: the user-selected family is all unique pairs, and the simultaneous procedure controls inference for that family directly. The engine limits the observed family to 50 groups to bound quadratic output and studentized-range computation.

## Formula validation

For groups *i* and *j*, with sample means `mean_i`, `mean_j`, sizes `n_i`, `n_j`, pooled residual mean square `MSE`, `k` observed groups, and residual degrees of freedom `df = N-k`, the Tukey–Kramer scale is

`SE_ij = sqrt((MSE/2) * (1/n_i + 1/n_j))`.

The studentized-range statistic is `q_ij = abs(mean_i-mean_j)/SE_ij`. Adjusted p-values are the upper tail of the studentized-range distribution with `k` means and `df` degrees of freedom. Simultaneous intervals are `(mean_i-mean_j) ± q_(1-alpha;k,df)*SE_ij`. With equal group sizes this reduces to Tukey HSD; with unequal sizes it is the Tukey–Kramer form. The engine evaluates the studentized-range CDF from its definition: the normal range probability is integrated over the chi-square scale, using deterministic composite Simpson quadrature and bisection for critical values.

## Literature

- Tukey, J. W. (1949). Comparing individual means in the analysis of variance. *Biometrics*, 5(2), 99–114. [DOI](https://doi.org/10.2307/3001913) — basis of studentized-range familywise comparison.
- Kramer, C. Y. (1956). Extension of multiple range tests to group means with unequal numbers of replications. *Biometrics*, 12(3), 307–310. [DOI](https://doi.org/10.2307/3001469) — unequal-replication extension.
- Hayter, A. J. (1984). A proof of the conjecture that the Tukey–Kramer multiple comparisons procedure is conservative. *The Annals of Statistics*, 12(1), 61–75. [DOI](https://doi.org/10.1214/aos/1176346392) — coverage properties of Tukey–Kramer.

Primary bibliographic records were checked through the journal/DOI records and the original articles' publication details. The formula, pooled-variance assumption, and all-pairs family above follow those sources; the approximation/integration is the engine's deterministic numerical evaluation of the studentized-range definition, not a quoted finite-sample table.
