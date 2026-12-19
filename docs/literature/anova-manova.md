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

- Wilks, S. S. (1932). Certain generalizations in the analysis of variance. *Biometrika*, 24(3–4), 471–494. <DOI: 10.1093/biomet/24.3-4.471>
- Pillai, K. C. S. (1955). Some new test criteria in multivariate analysis. *The Annals of Mathematical Statistics*, 26(1), 117–121. <DOI: 10.1214/aoms/1177728599>
- Olson, C. L. (1974). Comparative robustness of six tests in multivariate analysis of variance. *Journal of the American Statistical Association*, 69(348), 894–908. <DOI: 10.1080/01621459.1974.10480224>
- R Core Team. `summary.manova` documentation, R `stats` package. <R `stats::summary.manova` documentation (ETH Zurich mirror)>

## Scopus coverage verification (2026-12-18)

- The official Scopus Preview source record for the *Journal of the American Statistical Association* (Source ID 12094; ISSN 0162-1459, E-ISSN 1537-274X) lists coverage from 1922 through 2026. The publisher record confirms Olson's cited MANOVA robustness article (DOI 10.1080/01621459.1974.10480224) appeared in volume 69 (1974), which is within the Scopus source coverage. This verifies journal-level coverage for the cited publication year, not a separate article-level Scopus EID.
- The official Scopus Preview profile for *Biometrika* (Source ID 15049) did not list 1932 in its source-coverage years; accordingly, the Wilks (1932) reference is not treated as covered by that source-year evidence.
- Pillai (1955) appeared in *The Annals of Mathematical Statistics* (ISSN 0003-4851). The official Scopus Sources search by that ISSN returned zero source rows in the query checked; this source-list result does not establish whether an individual historical document record exists. Neither legacy paper is counted as a Scopus-indexed method reference on the evidence available.

Official Scopus Preview source profile (copyable URL): JASA Source 12094 `https://www.scopus.com/sourceid/12094`. Publisher article record was checked by DOI 10.1080/01621459.1974.10480224. The source record was viewed directly; this check is at journal/source coverage level, not article-record level.

## Article-record lookup attempt (2026-12-19)

A Scopus Preview document search was attempted separately for each reference DOI: `10.1093/biomet/24.3-4.471`, `10.1214/aoms/1177728599`, and `10.1080/01621459.1974.10480224`. All three Scopus Preview DOI searches redirected to the Elsevier sign-in page before showing document results or an EID. The source finder query `https://www.scopus.com/sources?issn=00034851` returned zero results for the Annals of Mathematical Statistics ISSN. A subsequent DOI-exact lookup in OUCI surfaced matching article metadata and OUCI’s article-level Scopus-indexing field for all three; this secondary aggregator result is recorded below and does not replace a first-party Scopus record.

| DOI | Citation identity | Official Scopus source/year observation | OUCI article-level field | Direct Scopus Preview lookup |
|---|---|---|---|---|
| `10.1093/biomet/24.3-4.471` | Wilks (1932), *Biometrika* | Source 15049 coverage listing does not include 1932 | OUCI reports “Indexed in Scopus: Yes” (record URL: `https://ouci.dntb.gov.ua/en/works/4YYg5584/`); title, author, DOI, journal, and year match | Redirected to sign-in; no result/EID |
| `10.1214/aoms/1177728599` | Pillai (1955), *The Annals of Mathematical Statistics* | Source finder query for ISSN 0003-4851 returned zero source rows | OUCI reports “Indexed in Scopus: No” (record URL: `https://ouci.dntb.gov.ua/en/works/9jDjZeN4/`); title, author, DOI, journal, and year match | Redirected to sign-in; no result/EID |
| `10.1080/01621459.1974.10480224` | Olson (1974), *Journal of the American Statistical Association* | Source 12094 coverage 1922–2026 includes 1974 | OUCI reports “Indexed in Scopus: Yes” (record URL: `https://ouci.dntb.gov.ua/en/works/4zNJ0XV4/`); title, author, DOI, journal, and year match | Redirected to sign-in; no result/EID |

Interpretation: OUCI presents DOI-matched article records and reports “Yes” for Wilks and Olson and “No” for Pillai. This is article-level secondary evidence, but OUCI is not Scopus and no first-party Scopus document page/EID was accessible for confirmation. Record the secondary status as **2 reported yes, 1 reported no; first-party EID verified: 0/3**. Neither the source-year gap/zero-row query nor the login redirect proves an individual document absent; likewise source coverage alone does not prove that an article has a record.

OUCI record URLs are shown as copyable code because the hosted repository link checker received HTTP 403 responses for all six OUCI pages; the records were fetched and reviewed manually. This access behavior does not change the recorded metadata or its secondary-source status.
