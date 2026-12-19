# ANCOVA: model and inference

## Scope

The engine method `general.anova.ancova` implements a one-factor, fixed-effects ANCOVA with one or more scale covariates, a common-slope mean model, listwise handling, integer frequency weights, partial F tests, coefficient tests, and adjusted group means. The API tests homogeneity of regression slopes by comparing the common-slope model with the same model augmented by every group-by-covariate interaction. It does not claim robust covariance inference or causal identification for observational groups.

For complete observations, the estimable common-slope model is

\[
Y_i = \beta_0 + \sum_{g=2}^{G}\tau_g 1(A_i=g)
      + \sum_{j=1}^{q}\gamma_j X_{ij} + \epsilon_i.
\]

The implementation fits uncentered covariate columns; this is the same fitted subspace as a centered parameterization. Therefore, treatment coefficients are contrasts at the zero point of the covariates, while the separately reported adjusted means are predictions at the analysis-sample weighted covariate means.

The joint null for the factor is \(H_0:\tau_2=\cdots=\tau_G=0\). The reported statistic is the nested-model extra-sum-of-squares test

\[
F_A = \frac{(SSE_R-SSE_F)/(G-1)}{SSE_F/(N-r_F)},
\qquad \eta_p^2 = \frac{SSE_R-SSE_F}{SSE_R},
\]

where `R` contains the covariates and intercept, `F` additionally contains treatment contrasts, and `r_F` is the full-model rank. The coefficient table uses classical homoskedastic OLS standard errors and Student-t reference distributions. Adjusted means are predictions at the weighted analysis-sample covariate means. Frequency weights are handled by square-root weighted QR and effective replicated-case degrees of freedom.

The slope-homogeneity diagnostic tests all group-by-covariate terms jointly against the common-slope model using a nested-model F test. A small p-value means that a single adjusted group effect is not an adequate summary; the engine reports the diagnostic and does not hide the assumption.

## Assumptions and boundary behavior

- Independent rows and a correctly specified linear conditional mean are required for the classical F/t inference.
- Within-group covariate relations must be adequately linear; the slope interaction test is a diagnostic for parallel slopes, not proof of model correctness.
- Classical p-values assume homoskedastic normal errors for exact finite-sample calibration. Heavy-tailed and heteroskedastic data are included in stress tests, not silently treated as exact-normal theory.
- A covariate affected by treatment, or selected after observing outcomes, can change the estimand. ANCOVA is not a substitute for randomization and does not remove unmeasured confounding.
- Singular designs, non-positive residual degrees of freedom, and zero residual variance fail explicitly. Missing rows fail by default; `na_action=omit` performs complete-case analysis.
- The group factor must have 2–64 observed levels; role names must be distinct; at most 512 expanded slope-model parameters are admitted.

## Search log (2026-12-18)

1. Query: `ANCOVA analysis of covariance Cochran 1957 Biometrics DOI assumptions homogeneity regression slopes`. Opened the original citation record and its quoted model description; verified Cochran's Biometrics citation and DOI 10.2307/2527916, common-slope linear adjustment, and the requirement that the covariate be unaffected by treatment.
2. Query: `ANCOVA recent review 2024 2025 heterogeneous slopes robust standard errors treatment effects`. Opened the 2024 BMC Medical Research Methodology comparative study (DOI 10.1186/s12874-024-02375-3); it compares ANCOVA with interaction-augmented ANHECOVA and robust sandwich variance, motivating explicit disclosure that this engine supplies classical covariance only and reports slope heterogeneity rather than claiming robust inference.
3. Query: `"Misunderstanding analysis of covariance" Miller Chapman 2001 DOI Journal of Abnormal Psychology`. Opened the APA record; verified the article, journal, pages, and DOI 10.1037/0021-843X.110.1.40. It supports the restriction that adjustment is not a remedy for nonrandomized group differences.

## References

- Cochran, W. G. (1957). Analysis of covariance: Its nature and uses. *Biometrics*, 13(3), 261–281. <DOI: 10.2307/2527916>
- Miller, G. A., & Chapman, J. P. (2001). Misunderstanding analysis of covariance. *Journal of Abnormal Psychology*, 110(1), 40–48. <DOI: 10.1037/0021-843X.110.1.40>

## Scopus coverage verification (2026-12-18)

- The official Scopus Preview source record for *BMC Medical Research Methodology* (Source ID 28110; ISSN 1471-2288) lists coverage from 2001 through 2026. The cited Gao, Liu, and Matsouaka (2024) article's publisher record confirms the journal, publication date, and DOI 10.1186/s12874-024-02375-3; 2024 falls within the Scopus source coverage. This verifies journal-level coverage for the cited publication year, not a separate article-level Scopus EID.
- The official Scopus source record for *Journal of Abnormal Psychology* (Source ID 15370; ISSN 0021-843X) lists coverage through 2021, which includes the cited Miller and Chapman (2001) publication year, and identifies coverage as discontinued. This is historical coverage, not a claim of current indexing.
- Important boundary: Scopus lists *Biometrics* coverage as 1946–1951 and 1965–2026, so the 1957 Cochran paper falls in a coverage gap; this paper is not used as the Scopus-indexed reference.

Official Scopus Preview source profiles (copyable URLs): Source 28110 `https://www.scopus.com/sourceid/28110`, Source 15370 `https://www.scopus.com/sourceid/15370`, and Biometrics Source 28861 `https://www.scopus.com/sourceid/28861`. Publisher article record: [Gao et al. (2024)](https://link.springer.com/article/10.1186/s12874-024-02375-3). Source records were viewed directly; this check is at journal/source coverage level, not article-record level.

## Article-record lookup attempt (2026-12-19)

A Scopus Preview document search was attempted separately for each reference DOI: `10.2307/2527916`, `10.1037/0021-843X.110.1.40`, and `10.1186/s12874-024-02375-3`. All three Scopus Preview DOI searches redirected to the Elsevier sign-in page before showing document results or an EID. A subsequent DOI-exact lookup in OUCI surfaced the matching article metadata and OUCI’s own Scopus-indexing field for all three; that secondary aggregator evidence is recorded below, not represented as an EID or first-party Scopus result.

| DOI | Citation identity | Official Scopus source/year observation | OUCI article-level field | Direct Scopus Preview lookup |
|---|---|---|---|---|
| `10.2307/2527916` | Cochran (1957), *Biometrics* | Source 28861 coverage has a gap at 1957 | OUCI reports “Indexed in Scopus: Yes” (record URL: `https://ouci.dntb.gov.ua/en/works/98dLyDr9/`); title, author, DOI, journal, and year match | Redirected to sign-in; no result/EID |
| `10.1037/0021-843X.110.1.40` | Miller & Chapman (2001), *Journal of Abnormal Psychology* | Source 15370 coverage through 2021 includes 2001; source is discontinued | OUCI reports “Indexed in Scopus: Yes” (record URL: `https://ouci.dntb.gov.ua/en/works/4zGA8QEl/`); title, authors, DOI, journal, and year match | Redirected to sign-in; no result/EID |
| `10.1186/s12874-024-02375-3` | Gao et al. (2024), *BMC Medical Research Methodology* | Source 28110 coverage 2001–2026 includes 2024 | OUCI reports “Indexed in Scopus: Yes” (record URL: `https://ouci.dntb.gov.ua/en/works/962vrvr9/`); title, authors, DOI, journal, and year match | Redirected to sign-in; no result/EID |

Interpretation: OUCI presents article-specific metadata with exact DOI/citation identity and reports “Yes” for all three Scopus-indexing fields. This is useful secondary evidence, including for Cochran despite the source-coverage gap, but OUCI is not Scopus and no first-party Scopus document page/EID was accessible to corroborate it. Record direct Scopus status as **secondary evidence: 3 reported yes; first-party EID verified: 0/3**. Do not treat source/year coverage alone as proof, or the login redirect as evidence of absence.

OUCI record URLs are shown as copyable code because the hosted repository link checker received HTTP 403 responses for all six OUCI pages; the records were fetched and reviewed manually. This access behavior does not change the recorded metadata or its secondary-source status.
