# One-way MANOVA: Pillai-Bartlett test

## Scope

The engine method `general.anova.manova` compares group mean vectors for 2–64 numeric scale responses and one nominal/ordinal factor. It reports the Pillai-Bartlett trace, Rao's approximate F transformation, effective sample size, and listwise-deletion warnings. It is a one-factor multivariate general linear model; it does not claim factorial MANOVA, covariate-adjusted MANCOVA, Box's M, canonical discriminant follow-ups, or robust covariance tests.

For complete cases, let \(\bar y_g\) and \(\bar y\) denote group and grand mean vectors. The hypothesis and error sums-of-squares-and-cross-products matrices are

\[
H=\sum_g n_g(\bar y_g-\bar y)(\bar y_g-\bar y)^T,
\qquad E=\sum_g\sum_{i\in g}(y_i-\bar y_g)(y_i-\bar y_g)^T.
\]

For nonzero roots \(\lambda_j\) of \(E^{-1}H\), the reported statistic is

\[
V=\operatorname{tr}\{H(E+H)^{-1}\}
 = \sum_j\frac{\lambda_j}{1+\lambda_j}.
\]

With response dimension \(p\), hypothesis degrees of freedom \(h=G-1\), error degrees of freedom \(v_E=N-G\), \(s=\min(p,h)\), \(m=(|p-h|-1)/2\), and \(n=(v_E-p-1)/2\), the Rao transformation used here is

\[
df_1=s(2m+s+1),\quad df_2=s(2n+s+1),\quad
F=\frac{df_2}{df_1}\frac{V}{s-V}.
\]

The upper-tail probability is evaluated as the regularized incomplete beta function at \(x=df_2/(df_2+df_1F)\), with parameters \((df_2/2,df_1/2)\). Eigenvalues are obtained from the symmetric generalized problem using a Cholesky whitening transform; the implementation does not form \(E^{-1}\) and rejects a singular residual SSCP matrix instead of silently regularizing it. Integer frequency weights use replicated-case SSCP contributions and effective N.

## Assumptions and boundary behavior

- Independent observations and multivariate normal errors with common within-group covariance matrices provide the classical finite-sample model.
- Pillai's trace is selected as the sole default omnibus statistic because comparative robustness studies support it as a broadly conservative option under covariance heterogeneity and nonnormality; that does not make it robust to arbitrary violations.
- Missing values fail by default; `na_action=omit` applies complete-case deletion.
- At least two observed groups and positive-definite residual SSCP are required. Exact or numerically singular response combinations, insufficient residual degrees of freedom, overflow, and undefined F approximations fail explicitly.
- Outcome transformations or dimension reduction may be needed for highly correlated responses. No univariate follow-up p-values are emitted, avoiding an implicit multiple-testing policy.

## Search log (2026-12-18)

1. Query: `MANOVA Wilks 1932 Pillai 1955 journal DOI exact test criteria Rao approximation`. Opened Project Euclid's Annals of Mathematical Statistics record and publisher references; verified Pillai's citation/DOI 10.1214/aoms/1177728599 and the characteristic-root basis of the criteria. Verified Wilks' Biometrika citation/DOI 10.1093/biomet/24.3-4.471.
2. Query: `MANOVA robustness Pillai trace Wilks lambda sample size heteroscedasticity review journal DOI`. Opened the JASA publisher record for Olson (1974); verified DOI 10.1080/01621459.1974.10480224 and the simulation conclusion that Pillai-Bartlett trace is comparatively robust to nonnormality and heterogeneous covariance matrices.
3. Query: `R stats documentation manova summary.manova Pillai Wilks Hotelling Rao degrees of freedom`. Opened the R stats manual page for `summary.manova`; verified its default Pillai statistic, the four traditional test choices, approximate-F reporting, and the tolerance warning for rank-deficient residual responses. The implementation uses the documented one-way Pillai transformation, not package source code.

## References

- Wilks, S. S. (1932). Certain generalizations in the analysis of variance. *Biometrika*, 24(3–4), 471–494. <https://doi.org/10.1093/biomet/24.3-4.471>
- Pillai, K. C. S. (1955). Some new test criteria in multivariate analysis. *The Annals of Mathematical Statistics*, 26(1), 117–121. <https://doi.org/10.1214/aoms/1177728599>
- Olson, C. L. (1974). Comparative robustness of six tests in multivariate analysis of variance. *Journal of the American Statistical Association*, 69(348), 894–908. <https://doi.org/10.1080/01621459.1974.10480224>
- R Core Team. `summary.manova` documentation, R `stats` package. <https://stat.ethz.ch/R-manual/R-devel/library/stats/html/summary.manova.html>

## Scopus coverage verification (2026-12-18)

- The official Scopus Preview source record for the *Journal of the American Statistical Association* (Source ID 12094; ISSN 0162-1459, E-ISSN 1537-274X) lists coverage from 1922 through 2026. The publisher record confirms Olson's cited MANOVA robustness article (DOI 10.1080/01621459.1974.10480224) appeared in volume 69 (1974), which is within the Scopus source coverage. This verifies journal-level coverage for the cited publication year, not a separate article-level Scopus EID.
- The classic Pillai and Wilks references remain cited for their statistical foundations, but are not used as the Scopus-indexed reference in this evidence: the journals' historical source coverage requires checking the individual publication years and should not be inferred from their current status.

Evidence links: [Scopus Source 12094](https://www.scopus.com/sourceid/12094) and [Taylor & Francis publisher article record](https://www.tandfonline.com/doi/abs/10.1080/01621459.1974.10480224). The official source record was viewed directly; this check is at journal/source coverage level, not article-record level.
