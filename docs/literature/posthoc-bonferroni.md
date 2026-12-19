# Bonferroni-adjusted pairwise means

## Method scope and assumptions

The implementation enumerates all `m = k(k-1)/2` unique pairs among `k` independent groups (up to 50 observed groups per engine request). Each pair is tested with a two-sided pooled-variance Student t statistic. Consequently it assumes independent observations, a common within-group variance, and approximate within-group normality for small samples. Bonferroni controls familywise error under arbitrary dependence among tests, but it does not correct a misspecified pairwise standard error or unequal variances. Missing values are omitted by default or can be rejected with `na_action=fail`; all pairs use the complete valid outcome/group cases.

## Formula validation

For pair `i,j`, `difference = mean_i-mean_j`, `SE_ij = sqrt(MSE*(1/n_i+1/n_j))`, `t_ij = difference/SE_ij`, and `df=N-k`. The raw p-value is the two-sided t tail; its adjusted value is `min(1, m*p_raw)`. The simultaneous two-sided interval uses `t_(1-alpha/(2m),df)` as its critical value: `difference ± t_critical*SE_ij`. This is equivalent to testing each comparison at `alpha/m`; the union bound guarantees familywise error no greater than alpha without requiring independence among the comparisons.

## Literature

- Dunn, O. J. (1961). Multiple comparisons among means. *Journal of the American Statistical Association*, 56(293), 52–64. [DOI](DOI: 10.1080/01621459.1961.10482090) — simultaneous intervals for a prespecified family of contrasts using the Bonferroni inequality and marginal Student t distributions.
- Holm, S. (1979). A simple sequentially rejective multiple test procedure. *Scandinavian Journal of Statistics*, 6(2), 65–70. [JSTOR](https://www.jstor.org/stable/4615733) — contrasts a step-down alternative; not implemented in this method.

The implementation applies Dunn's familywise bound to all pairwise pooled t tests. Its pooled variance and degrees of freedom come from the one-way independent-groups model, not from the multiplicity correction itself.
