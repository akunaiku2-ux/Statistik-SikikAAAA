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

- Cochran, W. G. (1957). Analysis of covariance: Its nature and uses. *Biometrics*, 13(3), 261–281. https://doi.org/10.2307/2527916
- Miller, G. A., & Chapman, J. P. (2001). Misunderstanding analysis of covariance. *Journal of Abnormal Psychology*, 110(1), 40–48. https://doi.org/10.1037/0021-843X.110.1.40
The primary classical reference and the two methodological/limitations articles are peer-reviewed journal sources. Journal-specific Scopus coverage was not queried independently; `verified` on method references records citation/DOI verification, not a Scopus-indexing assertion.
