# CORE planned registry method blockers (A.8 / B.11)

**Updated:** 2026-12-18 (UTC).
**Status:** blocker inventory, not method implementation. The Rust registry contains all 283 A.8 IDs (122 P1, 161 P2), with 25 engine paths marked `implemented` and 258 `planned`. The latest increment adds `general.crosstabs.cohens_kappa` after Mantel–Haenszel; GitHub Actions verification is pending. See the complete live per-ID inventory at `docs/progress/core/method-checklist.md`. The blocker mappings below retain their earlier assignment context and do not amend contract v1 or claim verified method references.

## Coverage

- Previously implemented: `general.descriptives.summary` and `general.reg.ols` (2 IDs); registry has since grown to 25 engine paths.
- 260 methods remain planned, each requiring method-specific implementation and verification; see the checklist for current method-level status.
- The blockers are grouped when IDs share a missing subsystem; this is not evidence that the algorithms are interchangeable. Each implementation still needs a method-specific request schema, numerical conventions, known-answer/oracle tests, and verified references where applicable.
- Historical static coverage check on 2026-12-16 extracted 121 source `METHOD_IDS` and verified one-to-one coverage at that time. This check is not a Rust build or runtime catalog test.

## Blocker definitions

| Blocker | Technical gap preventing `implemented` status |
|---|---|
| `G-EXPLORE` | Resolved in the current implementation: the engine emits a descriptive table, deterministic configurable equal-width histogram, bounded normal Q-Q chart, and v1 chart serialization. Exact-target Rust, contract, and explore oracle gates passed on SHA `d4fa768df5376d7c35c148833c84b77c551f1bde` (runs `50291602338`, `50291602269`, `50291602490`); do not treat this method increment as CORE DoD completion. See `docs/adr/CORE-0017-descriptive-explore.md`. |
| `G-CROSSTABS` | No categorical cross-tabulation engine, sparse-cell handling, exact association tests, or ordinal association statistics are implemented. |
| `G-NORMALITY` | Shapiro–Wilk and Lilliefors-corrected K–S statistics, finite-sample calibration, and p-value calculation are absent. |
| `G-HOMOGENEITY` | Levene/Bartlett variance-homogeneity tests and their distribution-based inference are absent. |
| `G-TTEST` | One-sample, independent-sample, and paired designs, degrees of freedom, t-distribution inference, and interval estimates are not implemented. |
| `G-ANOVA` | Factorial/interaction designs, covariate adjustment, multivariate test statistics, sums-of-squares conventions, and inference are not implemented. |
| `G-POSTHOC` | No pairwise contrast engine or tested family-wise error adjustment (Tukey, Bonferroni, or Games–Howell) is available. |
| `G-NONPARAM` | Rank-test implementations, tie corrections, exact/approximate null distributions, and associated inference are absent. |
| `G-CORRELATION` | The engine has no correlation dispatch for Pearson, Spearman, Kendall tau-b, or partial correlation, including tie/control-variable handling and inference. |
| `G-RELIABILITY` | Item-level covariance analysis and reliability estimation (including the factor-model work needed for omega) are not implemented. |
| `G-DIMRED` | PCA/EFA requires eigendecomposition/SVD, factor extraction, rotation, and diagnostic validation; those components are not present. |
| `G-CLUSTER` | Distance/linkage or iterative clustering algorithms, initialization/convergence rules, and cluster validation are absent. |
| `G-DISCRIM` | LDA needs class-conditional covariance estimation, singularity policy, decision rules, and classification validation; none is implemented. |
| `G-LOGIT` | Binary/multinomial/ordinal likelihoods, link functions, iterative optimization, separation/convergence policy, and inference are absent; OLS is not a substitute. |
| `G-GLM` | Poisson/negative-binomial GLM likelihoods, link/dispersion handling, iterative fitting, convergence checks, and diagnostics are absent. |
| `G-LMM` | No mixed-model likelihood/REML engine, random-effects covariance representation, or variance-component inference is implemented. |
| `G-SURVIVAL` | Censoring/risk-set data, Kaplan–Meier estimates, Cox partial likelihood, and survival inference are not implemented. |
| `G-ROC` | No binary-score threshold sweep, ROC curve/AUC output, or tie/degenerate-case behavior is implemented. |
| `E-UNITROOT` | Unit-root tests need lagged-regression designs, deterministic-term choices, test-specific critical values/p-values, and edge-case validation; these are absent. |
| `E-FILTER` | There is no regular time-index/seasonal decomposition layer or validated HP/STL filtering implementation. |
| `E-LAG` | Lag-order criteria and their effective-sample/parameter-count conventions are not implemented. |
| `E-UNIVARIATE` | ARIMA/SARIMAX/ARDL require time-series state/design, seasonal/differencing support, estimation/convergence, and (for bounds) calibrated inference; these are absent. |
| `E-COINTEGRATION` | Engle–Granger/Johansen cointegration tests, VECM rank selection, and test-specific critical values are not implemented. |
| `E-VAR` | VAR/SVAR/VECM estimation, stability/identification rules, impulse-response behavior, and Granger tests are not implemented. |
| `E-VOLATILITY` | GARCH-family likelihood estimation, parameter constraints, optimizer/convergence policy, and inference are absent. |
| `E-FORECAST` | Forecast generation is not implemented, so forecast-error metrics and comparative evaluation cannot yet be computed. |
| `E-DIAGNOSTIC` | Time-series residual tests and structural-break procedures (including their finite-sample/critical-value policies) have no implementation or fixture coverage. |
| `E-PANEL` | There is no panel index/data model or tested pooled/within/random-effects, IV, or GMM estimator and inference stack. |
| `E-MICRO` | Censored/selection/quantile estimators and marginal-effects calculations require model-specific likelihood/optimization and uncertainty handling not present in the engine. |
| `E-POSTEST` | Wald/linear/nonlinear post-estimation requires a model covariance/contrast API and tested parameter-expression semantics; neither is available. |
| `C-DID` | The engine lacks a treatment-time panel design, staggered-adoption estimators, event-study diagnostics, and clustered/robust causal inference. |
| `C-SDID` | Synthetic-DID unit/time weighting, pre-treatment fit checks, and valid uncertainty estimation are not implemented. |
| `C-MATCHING` | Propensity-score matching/AIPW, overlap diagnostics, nuisance models, and doubly-robust uncertainty are absent. |
| `C-RDD` | Sharp/fuzzy RDD requires local-polynomial/bandwidth selection, continuity checks, and robust-bias-corrected inference not present in the engine. |
| `C-DML` | Double/debiased ML needs cross-fitting, nuisance-model interfaces, orthogonal scores, and inference procedures; none are implemented. |
| `S-PLS` | No PLS-SEM/PLSc measurement/structural model engine, resampling, mediation/moderation, multigroup/invariance, or predictive-validation implementation exists. |
| `S-EVAL` | These diagnostics require fitted latent-variable models and validated reliability/validity/predictive-resampling outputs, which the engine does not produce. |
| `S-CBSEM` | There is no covariance-based SEM likelihood optimizer, robust MLM estimator, convergence handling, or fit-index validation. |
| `SCRIPT` | The parsers support only a read-only summary/OLS subset; they are not full Stata/SPSS/EViews interpreters and `script.run.*` remains planned until the language coverage and method dispatch are complete. |

## Planned-ID mapping (source registry order)

| Canonical A.8 method ID | Runtime status | Blocker |
|---|---|---|
| `general.descriptives.explore` | `implemented` (hosted verification pending) | — |
| `general.descriptives.frequencies` | `implemented` (new engine path; local verification pending) | — |
| `general.crosstabs.association` | `planned` | `G-CROSSTABS` |
| `general.assumptions.shapiro_wilk` | `planned` | `G-NORMALITY` |
| `general.assumptions.ks_lilliefors` | `implemented` (new engine path; local verification pending) | — |
| `general.assumptions.levene` | `planned` | `G-HOMOGENEITY` |
| `general.assumptions.bartlett` | `planned` | `G-HOMOGENEITY` |
| `general.ttest.one_sample` | `planned` | `G-TTEST` |
| `general.ttest.independent` | `planned` | `G-TTEST` |
| `general.ttest.paired` | `planned` | `G-TTEST` |
| `general.anova.oneway` | `planned` | `G-ANOVA` |
| `general.anova.twoway` | `planned` | `G-ANOVA` |
| `general.anova.ancova` | `planned` | `G-ANOVA` |
| `general.anova.manova` | `planned` | `G-ANOVA` |
| `general.posthoc.tukey` | `planned` | `G-POSTHOC` |
| `general.posthoc.bonferroni` | `planned` | `G-POSTHOC` |
| `general.posthoc.games_howell` | `planned` | `G-POSTHOC` |
| `general.nonpar.mann_whitney` | `planned` | `G-NONPARAM` |
| `general.nonpar.wilcoxon` | `planned` | `G-NONPARAM` |
| `general.nonpar.kruskal_wallis` | `planned` | `G-NONPARAM` |
| `general.nonpar.friedman` | `planned` | `G-NONPARAM` |
| `general.corr.pearson` | `planned` | `G-CORRELATION` |
| `general.corr.spearman` | `planned` | `G-CORRELATION` |
| `general.corr.kendall_tau_b` | `planned` | `G-CORRELATION` |
| `general.corr.partial` | `planned` | `G-CORRELATION` |
| `general.reliability.cronbach_alpha` | `planned` | `G-RELIABILITY` |
| `general.reliability.mcdonald_omega` | `planned` | `G-RELIABILITY` |
| `general.dimred.efa` | `planned` | `G-DIMRED` |
| `general.dimred.pca` | `planned` | `G-DIMRED` |
| `general.cluster.kmeans` | `planned` | `G-CLUSTER` |
| `general.cluster.hierarchical` | `planned` | `G-CLUSTER` |
| `general.discriminant.lda` | `planned` | `G-DISCRIM` |
| `general.reg.logit_binary` | `planned` | `G-LOGIT` |
| `general.reg.logit_multinomial` | `planned` | `G-LOGIT` |
| `general.reg.ordinal` | `planned` | `G-LOGIT` |
| `general.glm.poisson` | `planned` | `G-GLM` |
| `general.glm.negbin` | `planned` | `G-GLM` |
| `general.mixed.lmm` | `planned` | `G-LMM` |
| `general.survival.kaplan_meier` | `planned` | `G-SURVIVAL` |
| `general.survival.cox` | `planned` | `G-SURVIVAL` |
| `general.diag.roc_auc` | `planned` | `G-ROC` |
| `econ.ts.unitroot_adf` | `planned` | `E-UNITROOT` |
| `econ.ts.unitroot_pp` | `planned` | `E-UNITROOT` |
| `econ.ts.unitroot_kpss` | `planned` | `E-UNITROOT` |
| `econ.ts.unitroot_zivot_andrews` | `planned` | `E-UNITROOT` |
| `econ.ts.filter_hp` | `planned` | `E-FILTER` |
| `econ.ts.stl` | `planned` | `E-FILTER` |
| `econ.ts.lag_selection` | `planned` | `E-LAG` |
| `econ.ts.arima` | `planned` | `E-UNIVARIATE` |
| `econ.ts.sarimax` | `planned` | `E-UNIVARIATE` |
| `econ.ts.ardl_bounds` | `planned` | `E-UNIVARIATE` |
| `econ.ts.coint_engle_granger` | `planned` | `E-COINTEGRATION` |
| `econ.ts.coint_johansen` | `planned` | `E-COINTEGRATION` |
| `econ.ts.var` | `planned` | `E-VAR` |
| `econ.ts.svar` | `planned` | `E-VAR` |
| `econ.ts.vecm` | `planned` | `E-VAR` |
| `econ.ts.granger` | `planned` | `E-VAR` |
| `econ.ts.garch` | `planned` | `E-VOLATILITY` |
| `econ.ts.egarch` | `planned` | `E-VOLATILITY` |
| `econ.ts.gjr_garch` | `planned` | `E-VOLATILITY` |
| `econ.ts.forecast_eval` | `planned` | `E-FORECAST` |
| `econ.diag.breusch_godfrey` | `planned` | `E-DIAGNOSTIC` |
| `econ.diag.arch_lm` | `planned` | `E-DIAGNOSTIC` |
| `econ.diag.jarque_bera` | `planned` | `E-DIAGNOSTIC` |
| `econ.diag.chow` | `planned` | `E-DIAGNOSTIC` |
| `econ.diag.quandt_andrews` | `planned` | `E-DIAGNOSTIC` |
| `econ.diag.bai_perron` | `planned` | `E-DIAGNOSTIC` |
| `econ.diag.cusum` | `planned` | `E-DIAGNOSTIC` |
| `econ.diag.cusumsq` | `planned` | `E-DIAGNOSTIC` |
| `econ.panel.pooled_ols` | `planned` | `E-PANEL` |
| `econ.panel.fixed_effects` | `planned` | `E-PANEL` |
| `econ.panel.random_effects` | `planned` | `E-PANEL` |
| `econ.panel.first_difference` | `planned` | `E-PANEL` |
| `econ.panel.specification_tests` | `planned` | `E-PANEL` |
| `econ.panel.hdfe` | `planned` | `E-PANEL` |
| `econ.panel.iv_2sls` | `planned` | `E-PANEL` |
| `econ.panel.gmm_ab_diff` | `planned` | `E-PANEL` |
| `econ.panel.gmm_ab_sys` | `planned` | `E-PANEL` |
| `econ.micro.margins` | `planned` | `E-MICRO` |
| `econ.micro.tobit` | `planned` | `E-MICRO` |
| `econ.micro.heckman_two_step` | `planned` | `E-MICRO` |
| `econ.micro.quantile_regression` | `planned` | `E-MICRO` |
| `econ.post.wald_test` | `planned` | `E-POSTEST` |
| `econ.post.lincom` | `planned` | `E-POSTEST` |
| `econ.post.nlcom` | `planned` | `E-POSTEST` |
| `causal.did.callaway_santanna` | `planned` | `C-DID` |
| `causal.did.sun_abraham` | `planned` | `C-DID` |
| `causal.did.imputation_borusyak` | `planned` | `C-DID` |
| `causal.did.lp_did` | `planned` | `C-DID` |
| `causal.did.honest_did` | `planned` | `C-DID` |
| `causal.did.event_study` | `planned` | `C-DID` |
| `causal.sdid.synthetic_did` | `planned` | `C-SDID` |
| `causal.matching.psm` | `planned` | `C-MATCHING` |
| `causal.matching.aipw` | `planned` | `C-MATCHING` |
| `causal.rdd.sharp` | `planned` | `C-RDD` |
| `causal.rdd.fuzzy` | `planned` | `C-RDD` |
| `causal.dml.dml` | `planned` | `C-DML` |
| `sem.pls.pls_sem` | `planned` | `S-PLS` |
| `sem.pls.plsc` | `planned` | `S-PLS` |
| `sem.pls.bootstrap` | `planned` | `S-PLS` |
| `sem.pls.mediation` | `planned` | `S-PLS` |
| `sem.pls.moderation` | `planned` | `S-PLS` |
| `sem.pls.quadratic` | `planned` | `S-PLS` |
| `sem.pls.higher_order` | `planned` | `S-PLS` |
| `sem.pls.mga` | `planned` | `S-PLS` |
| `sem.pls.micom` | `planned` | `S-PLS` |
| `sem.pls.fimix` | `planned` | `S-PLS` |
| `sem.pls.copula_endogeneity` | `planned` | `S-PLS` |
| `sem.pls.plspredict` | `planned` | `S-PLS` |
| `sem.pls.cvpat` | `planned` | `S-PLS` |
| `sem.pls.ipma` | `planned` | `S-PLS` |
| `sem.pls.nca` | `planned` | `S-PLS` |
| `sem.eval.htmt` | `planned` | `S-EVAL` |
| `sem.eval.fornell_larcker` | `planned` | `S-EVAL` |
| `sem.eval.blindfolding_q2` | `planned` | `S-EVAL` |
| `sem.cb.cbsem_ml` | `planned` | `S-CBSEM` |
| `sem.cb.cbsem_mlm` | `planned` | `S-CBSEM` |
| `script.run.stata` | `planned` | `SCRIPT` |
| `script.run.spss` | `planned` | `SCRIPT` |
| `script.run.eviews` | `planned` | `SCRIPT` |

## Exit rule

Move an ID to `implemented` only when the matching engine dispatch exists, the request is type-validated, result/error shapes are covered, and algorithm-specific regression/oracle tests pass. Updating a blocker note alone never changes runtime support.
