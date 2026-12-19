# Mantel–Haenszel method notes

## Scope implemented

`general.crosstabs.mantel_haenszel` currently accepts two binary categorical variables and one categorical stratum variable, computes the classical CMH one-degree-of-freedom test and Mantel–Haenszel common odds ratio for 2×2×K data, and optionally applies the conventional 0.5 continuity correction. Missing rows are omitted by default or rejected with `na_action=fail`. Frequency weights are consumed as replicated counts. Exact conditional inference, a common-odds-ratio confidence interval, and a homogeneity-of-odds-ratios test are not implemented.

For stratum k, use counts aₖ, bₖ, cₖ, dₖ in row-major order and nₖ their sum. The score is

`S = Σₖ (aₖ − (aₖ+bₖ)(aₖ+cₖ)/nₖ)`

and its null variance is

`V = Σₖ (aₖ+bₖ)(cₖ+dₖ)(aₖ+cₖ)(bₖ+dₖ) / (nₖ²(nₖ−1))`.

The reported statistic is `S²/V`, or `max(|S|−0.5, 0)²/V` when continuity correction is enabled, evaluated against χ²₁. The common odds ratio is `Σₖ(aₖdₖ/nₖ) / Σₖ(bₖcₖ/nₖ)` when its denominator is positive.

## References

- Mantel, N., & Haenszel, W. (1959). Statistical aspects of the analysis of data from retrospective studies of disease. *Journal of the National Cancer Institute, 22*(4), 719–748. https://doi.org/10.1093/jnci/22.4.719. The publisher abstract describes stratified association analysis and chi-square extensions for subclassified data.
- R Core Team. `stats::mantelhaen.test`, R stats 3.6.2 documentation. https://www.rdocumentation.org/packages/stats/versions/3.6.2/topics/mantelhaen.test. Used as an implementation convention cross-check for 2×2×K input, the CMH statistic, optional continuity correction, and MH common-OR estimator. Its optional exact conditional test and confidence interval are explicitly beyond the current engine scope.

## Numerical check authored

An engine unit test transcribes the five-stratum penicillin/rabbit table included in R's documentation. The expected continuity-corrected result is χ²=3.9285714286, df=1, p≈0.0474722551, and MH OR=7. The uncorrected statistic is χ²=5.6571428571, p≈0.0173844204. These are oracle targets in source, not a claim that Rust compilation/tests have run in this workspace.
