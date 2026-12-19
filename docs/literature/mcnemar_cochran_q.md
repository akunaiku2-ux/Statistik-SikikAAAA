# Paired binary tests: McNemar and Cochran's Q

This note documents the separate implementations of `general.crosstabs.mcnemar` and `general.crosstabs.cochran_q`. Both methods require rows to represent independent matched subjects/blocks and columns to represent repeated binary measurements. They do not infer a matched design from identifiers; the user must provide columns already aligned by subject. Active integer case weights are interpreted as replicated matched blocks, not survey-design weights.

## McNemar (`general.crosstabs.mcnemar`)

For two measurements, use a shared two-category domain, ordered by the dataset's native stored-value ordering. Let `b` be the count changing from category 0 in the first measure to category 1 in the second, and `c` the reverse count. Concordant pairs do not contribute to the test. The asymptotic statistic is `X²=(b-c)²/(b+c)` with one degree of freedom. When the continuity option is enabled, use `X²=max(|b-c|-1,0)²/(b+c)`. The p-value is the upper tail of chi-square(1). If there are no discordant pairs, the statistic is zero and p=1.

The `exact=true` option instead conditions on `m=b+c` and returns the two-sided exact sign/binomial probability `min(1, 2*Pr[Binomial(m, .5) <= min(b,c)])`. It is limited to at most 1,000,000 discordant weighted pairs to bound work; requesting exact inference beyond this bound returns an explicit error. Under this branch the statistic cell reports the smaller directional discordant count (not a chi-square value), and the degrees-of-freedom cell is null. If `exact` is true, continuity correction has no effect. Default behavior is the R `mcnemar.test` convention: asymptotic chi-square with continuity correction; incomplete pairs default to listwise omission, with a `fail` option. When the asymptotic option is used with fewer than 25 discordant pairs, a caution warning is returned. This threshold is a conventional approximation diagnostic, not a universal theorem.

## Cochran's Q (`general.crosstabs.cochran_q`)

For `k >= 3` paired binary conditions, let `C_j` be the weighted success total for condition `j`, `T=sum_j C_j`, and `R_i` the success total for matched subject `i`. The statistic is

`Q = (k-1) * (k * sum_j(C_j^2) - T^2) / (k*T - sum_i(R_i^2))`,

with `df=k-1` and an asymptotic chi-square upper-tail p-value. The implementation accumulates the denominator as `sum_i w_i R_i(k-R_i)` and the equivalent nonnegative numerator as `sum_j (k*C_j-T)^2/k` to avoid cancellation. Complete rows only are used. The category with the larger native stored value is treated as success across all selected measures; that convention is made explicit in the result. An undefined zero denominator (no within-subject variation) is an error. A warning is emitted when the effective varying-subject count is below four or its product with `k` is below 24, reflecting the documented chi-square approximation guidance.

Cochran's Q is an omnibus test. This ID does not automatically run pairwise McNemar tests or multiplicity corrections; post-hoc analysis is outside this increment. With two conditions, Q is mathematically equivalent to uncorrected McNemar chi-square, but this implementation enforces the method's three-condition minimum.

## Search log (2026-12-18 UTC)

1. **Original McNemar method** — Search: “McNemar 1947 correlated proportions Psychometrika DOI”. Opened the Springer Nature page for McNemar, Q. (1947), *Note on the sampling error of the difference between correlated proportions or percentages*, *Psychometrika*, 12, 153–157, DOI [10.1007/BF02295996](https://doi.org/10.1007/BF02295996). The abstract confirms comparison of correlated proportions and the chi-square-equivalent formula.
2. **Contemporary software conventions** — Search: “R stats mcnemar.test continuity correction exact paired binary documentation”. Opened `stats::mcnemar.test` documentation. It confirms incomplete-pair removal, the 2×2 continuity-correction option, and 1-df chi-square inference. The implementation separately provides an exact conditional binomial option so small discordant samples need not rely on the approximation.
3. **Original Cochran Q paper** — Search: “Cochran 1950 comparison percentages matched samples Biometrika DOI”. Opened Oxford Academic's *Biometrika* article record for Cochran, W. G. (1950), *The comparison of percentages in matched samples*, 37(3/4), 256–266, DOI [10.1093/biomet/37.3-4.256](https://doi.org/10.1093/biomet/37.3-4.256). Publisher metadata verified title, author, volume, pages, and publication date.
4. **Formula, assumptions, and known-answer cross-check** — Opened NCSS Chapter 521, *Cochran's Q Test*, which states the matched binary-response design, Q formula, chi-square approximation, and sample-size guidance. Opened the DescTools `CochranQTest` reference, which gives the R example `Q=8.4706`, `df=2`, `p=0.01448`; this is used as a numeric test oracle. Neither vendor document is represented as a peer-reviewed paper.

## References

- McNemar, Q. (1947). Note on the sampling error of the difference between correlated proportions or percentages. *Psychometrika*, 12(2), 153–157. https://doi.org/10.1007/BF02295996 (publisher page opened).
- Cochran, W. G. (1950). The comparison of percentages in matched samples. *Biometrika*, 37(3/4), 256–266. https://doi.org/10.1093/biomet/37.3-4.256 (Oxford Academic record opened).
- R Core Team. `stats::mcnemar.test` documentation (R stats 3.6.2). https://www.rdocumentation.org/packages/stats/versions/3.6.2/topics/mcnemar.test (opened 2026-12-18).
- NCSS. Chapter 521: Cochran's Q Test. https://www.ncss.com/wp-content/themes/ncss/pdf/Procedures/NCSS/Cochrans_Q_Test.pdf (opened 2026-12-18; software documentation).
- Signorell, A. DescTools `CochranQTest` reference. https://andrisignorell.github.io/DescTools/reference/CochranQTest.html (opened 2026-12-18; software documentation and worked example).
