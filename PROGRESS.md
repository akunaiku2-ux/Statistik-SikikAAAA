# PROGRESS.md — Statistik-SikikAAAA

> Tracker ketat 100% sesuai acceptance aktif. Status `[x]` hanya dipakai bila seluruh implementasi, literatur, multi-DGP, verifikasi CI, dan penutupan PR terpenuhi. Checklist CORE (`docs/progress/core/method-checklist.md`) terpisah: `[x]` di sana hanya berarti jalur engine/katalog tersedia.

## Ringkasan

- **Selesai 100% terverifikasi: 1 / 283.** ANCOVA memenuhi acceptance per-metode; MANOVA tetap `[ ]` karena dua rujukan historisnya belum memiliki EID Scopus first-party terverifikasi.
- **Jalur implementasi engine yang terdaftar: 31 / 283.** Keberadaan kode tidak otomatis berarti selesai 100%.
- **Batch dua ID aktif:** Tukey dan Bonferroni memiliki implementasi engine, tests, DGP, dan catatan literatur; status ketat **0/2 diterima** sampai hosted checks lulus dan PR di-merge. Tidak ada metode ketiga yang dimulai.
- **Audit enam referensi:** **4/6 EID first-party terverifikasi** — ANCOVA 3/3; MANOVA 1/3. Wilks (1932) dan Pillai (1955) tetap belum terverifikasi; ini bukan bukti bahwa keduanya tidak ada di Scopus. Sesuai instruksi pengguna, tidak ada pencarian lanjutan dilakukan.
- **Branch aktif:** `arena/b4574895-statistik-sikikaaaa` (dikunci Arena). Implementasi ANCOVA/MANOVA dan pengujian Rust telah merged; Rust, quick-oracle, ownership, guard, actionlint, dan repository-quality checks lulus pada PR #249. Pembaruan evidence Scopus terkait juga tercatat pada PR #257/#258.
- Repository memakai `rust-core/stat-engine` sebagai crate metode; tidak ada direktori `stat-methods`. Modul, file test, dan dataset terpisah per metode.

## 1. Metode selesai 100%

- [x] `general.anova.ancova` — `rust-core/stat-engine/src/anova/ancova.rs`; test `rust-core/stat-engine/tests/anova/ancova_test.rs`; dataset `rust-core/stat-engine/tests/synthetic_data/anova/ancova/` (4 DGP + `ground_truth.json`); referensi dan EID Scopus first-party 3/3 pada `docs/literature/anova-ancova.md`; Rust/oracle/guard checks PASS dan PR #249 merged.

Dari dua ID pada batch, ANCOVA memenuhi seluruh bukti acceptance per-metode. Checkmark ini tidak mengubah hitungan audit enam DOI yang masih 4/6.

## 2. Batch ANCOVA/MANOVA sebelumnya — penerimaan ketat 1/2

| ID | Implementasi | Test / dataset | Literatur / Scopus | CI / PR / status |
|---|---|---|---|---|
| `general.anova.ancova` | `rust-core/stat-engine/src/anova/ancova.rs` | `rust-core/stat-engine/tests/anova/ancova_test.rs`; `rust-core/stat-engine/tests/synthetic_data/anova/ancova/` (4 DGP + ground truth) | EID first-party **3/3**: Cochran `2-s2.0-0000904703` (`https://www.scopus.com/pages/publications/0000904703`), Miller–Chapman `2-s2.0-0035095424` (`https://www.scopus.com/pages/publications/0035095424`), Gao `2-s2.0-85207999886` (`https://www.scopus.com/pages/publications/85207999886`) | Hosted Rust/oracle/guard checks PASS; PR #249 merged. **Selesai 100%.** |
| `general.anova.manova` | `rust-core/stat-engine/src/anova/manova.rs` | `rust-core/stat-engine/tests/anova/manova_test.rs`; `rust-core/stat-engine/tests/synthetic_data/anova/manova/` (4 DGP + ground truth) | EID first-party **1/3**: Olson `2-s2.0-84919348797` (`https://www.scopus.com/pages/publications/84919348797`); Wilks dan Pillai belum terverifikasi first-party | Hosted Rust/oracle/guard checks PASS; PR #249 merged. Implementasi selesai, tetapi status 100% tertahan pada penerimaan evidence literature; jangan inferensi absensi. |

Pencarian Scopus untuk Wilks dan Pillai dihentikan sesuai arahan pengguna; catat keduanya sebagai **belum terverifikasi**, bukan tidak terindeks. OUCI tetap bukti sekunder dan bukan pengganti EID first-party. Source-year coverage juga tidak menentukan keberadaan record individual.

Kedua ID memiliki dispatch, registry descriptors, dataset sintetis empat skenario (baseline, efek heterogen/nonlinier, heavy-tailed, dan edge/missing), serta integration tests terpisah. CI hosted pada PR #249 melaporkan Rust checks (format, Clippy, workspace tests), quick PR oracle, ownership, guard, actionlint, dan repository-quality sebagai PASS; PR telah merged.

## 3. Batch aktif — Tukey dan Bonferroni (implementasi selesai; penerimaan ketat 0/2)

| ID | Implementasi | Test / dataset | Literatur dan formula | CI / PR / status |
|---|---|---|---|---|
| `general.posthoc.tukey` | `rust-core/stat-engine/src/posthoc/tukey.rs`; dispatch/validasi bersama pada `src/posthoc/mod.rs` | `rust-core/stat-engine/tests/posthoc/tukey_test.rs`; `tests/synthetic_data/posthoc/tukey/` (baseline, heterogeneous/nonlinear, heavy-tailed/heteroskedastic, edge/missing; `ground_truth.json`) | Tukey 1949; Kramer 1956; Hayter 1984. Studentized range/Tukey–Kramer; independence, approximate within-group normality, and common variance; unequal n supported, heteroskedasticity is not. Notes: `docs/literature/posthoc-tukey.md`. | PR #261 open. Rust and compile-test pass on the last completed run. Hosted Rust and compile-test pass. The quick-oracle lockfile has been refreshed from the current CORE dependency graph; CI revalidation is pending. Repository-quality bare-URL lint findings in the literature notes are fixed. Ownership still rejects root `PROGRESS.md`: base policy assigns it to platform, while this PR is `for:core`; strict completion is blocked until that policy conflict is resolved. Not strictly complete. |
| `general.posthoc.bonferroni` | `rust-core/stat-engine/src/posthoc/bonferroni.rs`; dispatch/validasi bersama pada `src/posthoc/mod.rs` | `rust-core/stat-engine/tests/posthoc/bonferroni_test.rs`; `tests/synthetic_data/posthoc/bonferroni/` (same four DGP and ground truth) | Dunn 1961. Two-sided pooled t tests; adjusted p=`min(1,m*p)` and simultaneous t intervals with alpha/(2m); common variance assumptions remain and are not repaired by Bonferroni. Notes: `docs/literature/posthoc-bonferroni.md`. | PR #261 open. Rust and compile-test pass on the last completed run. Hosted Rust and compile-test pass. The quick-oracle lockfile has been refreshed from the current CORE dependency graph; CI revalidation is pending. Repository-quality bare-URL lint findings in the literature notes are fixed. Ownership still rejects root `PROGRESS.md`: base policy assigns it to platform, while this PR is `for:core`; strict completion is blocked until that policy conflict is resolved. Not strictly complete. |

Local Cargo is unavailable (`cargo: command not found`). DGP truth checks, Rust formatter/parser check, and `git diff --check` passed locally. No completion checkmarks have been added; the current core PR has not passed all hosted checks or merged.

## 4. Antrean metode mendatang

Urutan antrean mengikuti A.8. Dua ID berikutnya ditandai `NEXT`; jangan mulai sebelum batch aktif diterima dan ditutup.

- `[ ] NEXT` `general.posthoc.games_howell`
- `[ ] NEXT` `general.posthoc.scheffe`

### Daftar seluruh ID A.8 (urut kanonis)

Status `[ ]` berarti belum terverifikasi selesai 100%; label implementasi hanya menunjukkan jalur kode/katalog yang sudah ada. Dua ID NEXT di atas adalah antrean setelah batch aktif, bukan izin untuk melompati penyelesaian PR aktif.

- [ ] `general.descriptives.summary` — jalur engine/katalog ada; completion 100% belum diaudit.
- [ ] `general.descriptives.explore` — jalur engine/katalog ada; completion 100% belum diaudit.
- [ ] `general.descriptives.frequencies` — jalur engine/katalog ada; completion 100% belum diaudit.
- [ ] `general.crosstabs.association` — jalur engine/katalog ada; completion 100% belum diaudit.
- [ ] `general.crosstabs.mcnemar` — jalur engine/katalog ada; completion 100% belum diaudit.
- [ ] `general.crosstabs.cochran_q` — jalur engine/katalog ada; completion 100% belum diaudit.
- [ ] `general.crosstabs.mantel_haenszel` — jalur engine/katalog ada; completion 100% belum diaudit.
- [ ] `general.crosstabs.cohens_kappa` — jalur engine/katalog ada; completion 100% belum diaudit.
- [ ] `general.assumptions.shapiro_wilk` — jalur engine/katalog ada; completion 100% belum diaudit.
- [ ] `general.assumptions.ks_lilliefors` — jalur engine/katalog ada; completion 100% belum diaudit.
- [ ] `general.assumptions.levene` — jalur engine/katalog ada; completion 100% belum diaudit.
- [ ] `general.assumptions.bartlett` — jalur engine/katalog ada; completion 100% belum diaudit.
- [ ] `general.assumptions.anderson_darling` — jalur engine/katalog ada; completion 100% belum diaudit.
- [ ] `general.assumptions.brown_forsythe` — jalur engine/katalog ada; completion 100% belum diaudit.
- [ ] `general.assumptions.mauchly_sphericity` — belum diimplementasikan / belum diaudit.
- [ ] `general.assumptions.box_m` — belum diimplementasikan / belum diaudit.
- [ ] `general.assumptions.mahalanobis_outliers` — belum diimplementasikan / belum diaudit.
- [ ] `general.assumptions.little_mcar` — belum diimplementasikan / belum diaudit.
- [ ] `general.ttest.one_sample` — jalur engine/katalog ada; completion 100% belum diaudit.
- [ ] `general.ttest.independent` — jalur engine/katalog ada; completion 100% belum diaudit.
- [ ] `general.ttest.paired` — jalur engine/katalog ada; completion 100% belum diaudit.
- [ ] `general.anova.oneway` — jalur engine/katalog ada; completion 100% belum diaudit.
- [ ] `general.anova.twoway` — jalur engine/katalog ada; completion 100% belum diaudit.
- [x] `general.anova.ancova` — selesai 100%; EID first-party 3/3, multi-DGP/tests, hosted CI, dan PR #249 merged.
- [ ] `general.anova.manova` — implementasi dan hosted CI selesai; strict completion tertunda karena EID first-party Wilks/Pillai belum terverifikasi.
- [ ] `general.anova.welch_oneway` — belum diimplementasikan / belum diaudit.
- [ ] `general.anova.repeated_measures` — belum diimplementasikan / belum diaudit.
- [ ] `general.anova.mixed_design` — belum diimplementasikan / belum diaudit.
- [ ] `general.posthoc.tukey` — engine/test/DGP/literature tersedia; penerimaan strict menunggu hosted CI dan PR merge.
- [ ] `general.posthoc.bonferroni` — engine/test/DGP/literature tersedia; penerimaan strict menunggu hosted CI dan PR merge.
- [ ] `general.posthoc.games_howell` — **NEXT — setelah batch aktif ditutup**.
- [ ] `general.posthoc.scheffe` — **NEXT — setelah batch aktif ditutup**.
- [ ] `general.posthoc.dunnett` — belum diimplementasikan / belum diaudit.
- [ ] `general.posthoc.dunn` — belum diimplementasikan / belum diaudit.
- [ ] `general.posthoc.holm` — belum diimplementasikan / belum diaudit.
- [ ] `general.posthoc.benjamini_hochberg` — belum diimplementasikan / belum diaudit.
- [ ] `general.effect_size.cohens_d` — belum diimplementasikan / belum diaudit.
- [ ] `general.effect_size.hedges_g` — belum diimplementasikan / belum diaudit.
- [ ] `general.effect_size.eta_squared` — belum diimplementasikan / belum diaudit.
- [ ] `general.effect_size.omega_squared` — belum diimplementasikan / belum diaudit.
- [ ] `general.power.sample_size` — belum diimplementasikan / belum diaudit.
- [ ] `general.power.power_analysis` — belum diimplementasikan / belum diaudit.
- [ ] `general.nonpar.mann_whitney` — jalur engine/katalog ada; completion 100% belum diaudit.
- [ ] `general.nonpar.wilcoxon` — jalur engine/katalog ada; completion 100% belum diaudit.
- [ ] `general.nonpar.kruskal_wallis` — belum diimplementasikan / belum diaudit.
- [ ] `general.nonpar.friedman` — belum diimplementasikan / belum diaudit.
- [ ] `general.nonpar.sign_test` — belum diimplementasikan / belum diaudit.
- [ ] `general.nonpar.mood_median` — belum diimplementasikan / belum diaudit.
- [ ] `general.nonpar.jonckheere_terpstra` — belum diimplementasikan / belum diaudit.
- [ ] `general.nonpar.runs_test` — belum diimplementasikan / belum diaudit.
- [ ] `general.nonpar.ks_two_sample` — belum diimplementasikan / belum diaudit.
- [ ] `general.corr.pearson` — jalur engine/katalog ada; completion 100% belum diaudit.
- [ ] `general.corr.spearman` — jalur engine/katalog ada; completion 100% belum diaudit.
- [ ] `general.corr.kendall_tau_b` — jalur engine/katalog ada; completion 100% belum diaudit.
- [ ] `general.corr.partial` — jalur engine/katalog ada; completion 100% belum diaudit.
- [ ] `general.corr.semipartial` — belum diimplementasikan / belum diaudit.
- [ ] `general.corr.polychoric` — belum diimplementasikan / belum diaudit.
- [ ] `general.corr.tetrachoric` — belum diimplementasikan / belum diaudit.
- [ ] `general.corr.point_biserial` — belum diimplementasikan / belum diaudit.
- [ ] `general.corr.icc` — belum diimplementasikan / belum diaudit.
- [ ] `general.corr.bland_altman` — belum diimplementasikan / belum diaudit.
- [ ] `general.reliability.cronbach_alpha` — jalur engine/katalog ada; completion 100% belum diaudit.
- [ ] `general.reliability.mcdonald_omega` — belum diimplementasikan / belum diaudit.
- [ ] `general.reliability.split_half` — belum diimplementasikan / belum diaudit.
- [ ] `general.reliability.item_analysis` — belum diimplementasikan / belum diaudit.
- [ ] `general.dimred.efa` — belum diimplementasikan / belum diaudit.
- [ ] `general.dimred.pca` — belum diimplementasikan / belum diaudit.
- [ ] `general.dimred.cca` — belum diimplementasikan / belum diaudit.
- [ ] `general.dimred.correspondence` — belum diimplementasikan / belum diaudit.
- [ ] `general.dimred.mds` — belum diimplementasikan / belum diaudit.
- [ ] `general.cluster.kmeans` — belum diimplementasikan / belum diaudit.
- [ ] `general.cluster.hierarchical` — belum diimplementasikan / belum diaudit.
- [ ] `general.cluster.gmm` — belum diimplementasikan / belum diaudit.
- [ ] `general.cluster.dbscan` — belum diimplementasikan / belum diaudit.
- [ ] `general.discriminant.lda` — belum diimplementasikan / belum diaudit.
- [ ] `general.discriminant.qda` — belum diimplementasikan / belum diaudit.
- [ ] `general.irt.rasch` — belum diimplementasikan / belum diaudit.
- [ ] `general.irt.two_pl` — belum diimplementasikan / belum diaudit.
- [ ] `general.irt.graded_response` — belum diimplementasikan / belum diaudit.
- [ ] `general.lca.latent_class` — belum diimplementasikan / belum diaudit.
- [ ] `general.reg.ols` — jalur engine/katalog ada; completion 100% belum diaudit.
- [ ] `general.reg.logit_binary` — belum diimplementasikan / belum diaudit.
- [ ] `general.reg.logit_multinomial` — belum diimplementasikan / belum diaudit.
- [ ] `general.reg.ordinal` — belum diimplementasikan / belum diaudit.
- [ ] `general.reg.probit` — belum diimplementasikan / belum diaudit.
- [ ] `general.reg.cloglog` — belum diimplementasikan / belum diaudit.
- [ ] `general.reg.ridge` — belum diimplementasikan / belum diaudit.
- [ ] `general.reg.lasso` — belum diimplementasikan / belum diaudit.
- [ ] `general.reg.elastic_net` — belum diimplementasikan / belum diaudit.
- [ ] `general.reg.robust_mm` — belum diimplementasikan / belum diaudit.
- [ ] `general.reg.wls` — belum diimplementasikan / belum diaudit.
- [ ] `general.reg.gls_ar1` — belum diimplementasikan / belum diaudit.
- [ ] `general.reg.beta` — belum diimplementasikan / belum diaudit.
- [ ] `general.reg.stepwise` — belum diimplementasikan / belum diaudit.
- [ ] `general.glm.poisson` — belum diimplementasikan / belum diaudit.
- [ ] `general.glm.negbin` — belum diimplementasikan / belum diaudit.
- [ ] `general.glm.zip` — belum diimplementasikan / belum diaudit.
- [ ] `general.glm.zinb` — belum diimplementasikan / belum diaudit.
- [ ] `general.glm.hurdle` — belum diimplementasikan / belum diaudit.
- [ ] `general.glm.gamma` — belum diimplementasikan / belum diaudit.
- [ ] `general.glm.quasi` — belum diimplementasikan / belum diaudit.
- [ ] `general.mixed.lmm` — belum diimplementasikan / belum diaudit.
- [ ] `general.mixed.glmm` — belum diimplementasikan / belum diaudit.
- [ ] `general.mixed.gee` — belum diimplementasikan / belum diaudit.
- [ ] `general.survival.kaplan_meier` — belum diimplementasikan / belum diaudit.
- [ ] `general.survival.cox` — belum diimplementasikan / belum diaudit.
- [ ] `general.survival.log_rank` — belum diimplementasikan / belum diaudit.
- [ ] `general.survival.cox_time_varying` — belum diimplementasikan / belum diaudit.
- [ ] `general.survival.aft_weibull` — belum diimplementasikan / belum diaudit.
- [ ] `general.survival.fine_gray` — belum diimplementasikan / belum diaudit.
- [ ] `general.diag.roc_auc` — belum diimplementasikan / belum diaudit.
- [ ] `general.diag.calibration` — belum diimplementasikan / belum diaudit.
- [ ] `general.diag.hosmer_lemeshow` — belum diimplementasikan / belum diaudit.
- [ ] `general.missing.mice` — belum diimplementasikan / belum diaudit.
- [ ] `general.missing.em` — belum diimplementasikan / belum diaudit.
- [ ] `general.meta.random_effects` — belum diimplementasikan / belum diaudit.
- [ ] `general.meta.meta_regression` — belum diimplementasikan / belum diaudit.
- [ ] `general.meta.publication_bias` — belum diimplementasikan / belum diaudit.
- [ ] `general.resampling.bootstrap_ci` — belum diimplementasikan / belum diaudit.
- [ ] `general.resampling.permutation_test` — belum diimplementasikan / belum diaudit.
- [ ] `general.mediation.process_models` — belum diimplementasikan / belum diaudit.
- [ ] `econ.ts.unitroot_adf` — belum diimplementasikan / belum diaudit.
- [ ] `econ.ts.unitroot_pp` — belum diimplementasikan / belum diaudit.
- [ ] `econ.ts.unitroot_kpss` — belum diimplementasikan / belum diaudit.
- [ ] `econ.ts.unitroot_zivot_andrews` — belum diimplementasikan / belum diaudit.
- [ ] `econ.ts.unitroot_dfgls` — belum diimplementasikan / belum diaudit.
- [ ] `econ.ts.unitroot_lee_strazicich` — belum diimplementasikan / belum diaudit.
- [ ] `econ.ts.filter_hp` — belum diimplementasikan / belum diaudit.
- [ ] `econ.ts.stl` — belum diimplementasikan / belum diaudit.
- [ ] `econ.ts.filter_hamilton` — belum diimplementasikan / belum diaudit.
- [ ] `econ.ts.filter_baxter_king` — belum diimplementasikan / belum diaudit.
- [ ] `econ.ts.filter_christiano_fitzgerald` — belum diimplementasikan / belum diaudit.
- [ ] `econ.ts.lag_selection` — belum diimplementasikan / belum diaudit.
- [ ] `econ.ts.arima` — belum diimplementasikan / belum diaudit.
- [ ] `econ.ts.sarimax` — belum diimplementasikan / belum diaudit.
- [ ] `econ.ts.ets` — belum diimplementasikan / belum diaudit.
- [ ] `econ.ts.holt_winters` — belum diimplementasikan / belum diaudit.
- [ ] `econ.ts.structural_kalman` — belum diimplementasikan / belum diaudit.
- [ ] `econ.ts.ardl_bounds` — belum diimplementasikan / belum diaudit.
- [ ] `econ.ts.nardl` — belum diimplementasikan / belum diaudit.
- [ ] `econ.ts.coint_engle_granger` — belum diimplementasikan / belum diaudit.
- [ ] `econ.ts.coint_johansen` — belum diimplementasikan / belum diaudit.
- [ ] `econ.ts.coint_gregory_hansen` — belum diimplementasikan / belum diaudit.
- [ ] `econ.ts.var` — belum diimplementasikan / belum diaudit.
- [ ] `econ.ts.svar` — belum diimplementasikan / belum diaudit.
- [ ] `econ.ts.vecm` — belum diimplementasikan / belum diaudit.
- [ ] `econ.ts.bvar_minnesota` — belum diimplementasikan / belum diaudit.
- [ ] `econ.ts.granger` — belum diimplementasikan / belum diaudit.
- [ ] `econ.ts.toda_yamamoto` — belum diimplementasikan / belum diaudit.
- [ ] `econ.ts.local_projections` — belum diimplementasikan / belum diaudit.
- [ ] `econ.ts.garch` — belum diimplementasikan / belum diaudit.
- [ ] `econ.ts.egarch` — belum diimplementasikan / belum diaudit.
- [ ] `econ.ts.gjr_garch` — belum diimplementasikan / belum diaudit.
- [ ] `econ.ts.garch_m` — belum diimplementasikan / belum diaudit.
- [ ] `econ.ts.dcc_garch` — belum diimplementasikan / belum diaudit.
- [ ] `econ.ts.markov_switching` — belum diimplementasikan / belum diaudit.
- [ ] `econ.ts.threshold_setar` — belum diimplementasikan / belum diaudit.
- [ ] `econ.ts.forecast_eval` — belum diimplementasikan / belum diaudit.
- [ ] `econ.ts.diebold_mariano` — belum diimplementasikan / belum diaudit.
- [ ] `econ.diag.breusch_godfrey` — belum diimplementasikan / belum diaudit.
- [ ] `econ.diag.arch_lm` — belum diimplementasikan / belum diaudit.
- [ ] `econ.diag.jarque_bera` — belum diimplementasikan / belum diaudit.
- [ ] `econ.diag.chow` — belum diimplementasikan / belum diaudit.
- [ ] `econ.diag.quandt_andrews` — belum diimplementasikan / belum diaudit.
- [ ] `econ.diag.bai_perron` — belum diimplementasikan / belum diaudit.
- [ ] `econ.diag.cusum` — belum diimplementasikan / belum diaudit.
- [ ] `econ.diag.cusumsq` — belum diimplementasikan / belum diaudit.
- [ ] `econ.diag.ramsey_reset` — belum diimplementasikan / belum diaudit.
- [ ] `econ.diag.white_heteroskedasticity` — belum diimplementasikan / belum diaudit.
- [ ] `econ.panel.pooled_ols` — belum diimplementasikan / belum diaudit.
- [ ] `econ.panel.fixed_effects` — belum diimplementasikan / belum diaudit.
- [ ] `econ.panel.random_effects` — belum diimplementasikan / belum diaudit.
- [ ] `econ.panel.first_difference` — belum diimplementasikan / belum diaudit.
- [ ] `econ.panel.specification_tests` — belum diimplementasikan / belum diaudit.
- [ ] `econ.panel.between` — belum diimplementasikan / belum diaudit.
- [ ] `econ.panel.hdfe` — belum diimplementasikan / belum diaudit.
- [ ] `econ.panel.iv_2sls` — belum diimplementasikan / belum diaudit.
- [ ] `econ.panel.gmm_ab_diff` — belum diimplementasikan / belum diaudit.
- [ ] `econ.panel.gmm_ab_sys` — belum diimplementasikan / belum diaudit.
- [ ] `econ.panel.hausman_taylor` — belum diimplementasikan / belum diaudit.
- [ ] `econ.panel.fgls_ar1` — belum diimplementasikan / belum diaudit.
- [ ] `econ.panel.driscoll_kraay` — belum diimplementasikan / belum diaudit.
- [ ] `econ.panel.ppml` — belum diimplementasikan / belum diaudit.
- [ ] `econ.panel.unitroot_llc` — belum diimplementasikan / belum diaudit.
- [ ] `econ.panel.unitroot_ips` — belum diimplementasikan / belum diaudit.
- [ ] `econ.panel.unitroot_fisher` — belum diimplementasikan / belum diaudit.
- [ ] `econ.panel.unitroot_cips` — belum diimplementasikan / belum diaudit.
- [ ] `econ.panel.coint_pedroni` — belum diimplementasikan / belum diaudit.
- [ ] `econ.panel.coint_kao` — belum diimplementasikan / belum diaudit.
- [ ] `econ.panel.coint_westerlund` — belum diimplementasikan / belum diaudit.
- [ ] `econ.panel.pmg_mg` — belum diimplementasikan / belum diaudit.
- [ ] `econ.panel.ccemg` — belum diimplementasikan / belum diaudit.
- [ ] `econ.panel.dumitrescu_hurlin` — belum diimplementasikan / belum diaudit.
- [ ] `econ.micro.margins` — belum diimplementasikan / belum diaudit.
- [ ] `econ.micro.tobit` — belum diimplementasikan / belum diaudit.
- [ ] `econ.micro.heckman_two_step` — belum diimplementasikan / belum diaudit.
- [ ] `econ.micro.quantile_regression` — belum diimplementasikan / belum diaudit.
- [ ] `econ.micro.conditional_logit` — belum diimplementasikan / belum diaudit.
- [ ] `econ.micro.ivprobit` — belum diimplementasikan / belum diaudit.
- [ ] `econ.micro.oaxaca_blinder` — belum diimplementasikan / belum diaudit.
- [ ] `econ.micro.sfa` — belum diimplementasikan / belum diaudit.
- [ ] `econ.micro.dea` — belum diimplementasikan / belum diaudit.
- [ ] `econ.post.wald_test` — belum diimplementasikan / belum diaudit.
- [ ] `econ.post.lincom` — belum diimplementasikan / belum diaudit.
- [ ] `econ.post.nlcom` — belum diimplementasikan / belum diaudit.
- [ ] `econ.spatial.weights_builder` — belum diimplementasikan / belum diaudit.
- [ ] `econ.spatial.moran_i` — belum diimplementasikan / belum diaudit.
- [ ] `econ.spatial.lisa` — belum diimplementasikan / belum diaudit.
- [ ] `econ.spatial.sar` — belum diimplementasikan / belum diaudit.
- [ ] `econ.spatial.sem_error` — belum diimplementasikan / belum diaudit.
- [ ] `econ.spatial.sdm` — belum diimplementasikan / belum diaudit.
- [ ] `econ.spatial.spatial_panel` — belum diimplementasikan / belum diaudit.
- [ ] `econ.regional.location_quotient` — belum diimplementasikan / belum diaudit.
- [ ] `econ.regional.klassen_typology` — belum diimplementasikan / belum diaudit.
- [ ] `econ.regional.williamson_index` — belum diimplementasikan / belum diaudit.
- [ ] `econ.regional.gini_theil_atkinson` — belum diimplementasikan / belum diaudit.
- [ ] `econ.regional.shift_share` — belum diimplementasikan / belum diaudit.
- [ ] `econ.regional.convergence_sigma_beta` — belum diimplementasikan / belum diaudit.
- [ ] `econ.regional.inequality_decomposition` — belum diimplementasikan / belum diaudit.
- [ ] `causal.did.callaway_santanna` — belum diimplementasikan / belum diaudit.
- [ ] `causal.did.sun_abraham` — belum diimplementasikan / belum diaudit.
- [ ] `causal.did.imputation_borusyak` — belum diimplementasikan / belum diaudit.
- [ ] `causal.did.lp_did` — belum diimplementasikan / belum diaudit.
- [ ] `causal.did.honest_did` — belum diimplementasikan / belum diaudit.
- [ ] `causal.did.event_study` — belum diimplementasikan / belum diaudit.
- [ ] `causal.did.continuous_cgs` — belum diimplementasikan / belum diaudit.
- [ ] `causal.did.dechaisemartin_dhaultfoeuille` — belum diimplementasikan / belum diaudit.
- [ ] `causal.did.etwfe_wooldridge` — belum diimplementasikan / belum diaudit.
- [ ] `causal.did.gardner_did2s` — belum diimplementasikan / belum diaudit.
- [ ] `causal.did.bacon_decomposition` — belum diimplementasikan / belum diaudit.
- [ ] `causal.did.triple_diff` — belum diimplementasikan / belum diaudit.
- [ ] `causal.sdid.synthetic_did` — belum diimplementasikan / belum diaudit.
- [ ] `causal.synth.synthetic_control` — belum diimplementasikan / belum diaudit.
- [ ] `causal.synth.augmented_synth` — belum diimplementasikan / belum diaudit.
- [ ] `causal.synth.conformal_synth` — belum diimplementasikan / belum diaudit.
- [ ] `causal.matching.psm` — belum diimplementasikan / belum diaudit.
- [ ] `causal.matching.aipw` — belum diimplementasikan / belum diaudit.
- [ ] `causal.matching.ipw` — belum diimplementasikan / belum diaudit.
- [ ] `causal.matching.cem` — belum diimplementasikan / belum diaudit.
- [ ] `causal.matching.entropy_balancing` — belum diimplementasikan / belum diaudit.
- [ ] `causal.matching.overlap_diagnostics` — belum diimplementasikan / belum diaudit.
- [ ] `causal.rdd.sharp` — belum diimplementasikan / belum diaudit.
- [ ] `causal.rdd.fuzzy` — belum diimplementasikan / belum diaudit.
- [ ] `causal.rdd.density_test` — belum diimplementasikan / belum diaudit.
- [ ] `causal.rdd.kink` — belum diimplementasikan / belum diaudit.
- [ ] `causal.iv.late` — belum diimplementasikan / belum diaudit.
- [ ] `causal.iv.anderson_rubin` — belum diimplementasikan / belum diaudit.
- [ ] `causal.dml.dml` — belum diimplementasikan / belum diaudit.
- [ ] `causal.dml.causal_forest` — belum diimplementasikan / belum diaudit.
- [ ] `causal.sensitivity.oster` — belum diimplementasikan / belum diaudit.
- [ ] `causal.sensitivity.e_value` — belum diimplementasikan / belum diaudit.
- [ ] `causal.sensitivity.cinelli_hazlett` — belum diimplementasikan / belum diaudit.
- [ ] `sem.pls.pls_sem` — belum diimplementasikan / belum diaudit.
- [ ] `sem.pls.plsc` — belum diimplementasikan / belum diaudit.
- [ ] `sem.pls.bootstrap` — belum diimplementasikan / belum diaudit.
- [ ] `sem.pls.mediation` — belum diimplementasikan / belum diaudit.
- [ ] `sem.pls.moderation` — belum diimplementasikan / belum diaudit.
- [ ] `sem.pls.quadratic` — belum diimplementasikan / belum diaudit.
- [ ] `sem.pls.higher_order` — belum diimplementasikan / belum diaudit.
- [ ] `sem.pls.mga` — belum diimplementasikan / belum diaudit.
- [ ] `sem.pls.micom` — belum diimplementasikan / belum diaudit.
- [ ] `sem.pls.fimix` — belum diimplementasikan / belum diaudit.
- [ ] `sem.pls.copula_endogeneity` — belum diimplementasikan / belum diaudit.
- [ ] `sem.pls.plspredict` — belum diimplementasikan / belum diaudit.
- [ ] `sem.pls.cvpat` — belum diimplementasikan / belum diaudit.
- [ ] `sem.pls.ipma` — belum diimplementasikan / belum diaudit.
- [ ] `sem.pls.nca` — belum diimplementasikan / belum diaudit.
- [ ] `sem.pls.pls_pos` — belum diimplementasikan / belum diaudit.
- [ ] `sem.pls.cta_pls` — belum diimplementasikan / belum diaudit.
- [ ] `sem.pls.model_comparison_bic` — belum diimplementasikan / belum diaudit.
- [ ] `sem.eval.htmt` — belum diimplementasikan / belum diaudit.
- [ ] `sem.eval.fornell_larcker` — belum diimplementasikan / belum diaudit.
- [ ] `sem.eval.blindfolding_q2` — belum diimplementasikan / belum diaudit.
- [ ] `sem.cb.cbsem_ml` — belum diimplementasikan / belum diaudit.
- [ ] `sem.cb.cbsem_mlm` — belum diimplementasikan / belum diaudit.
- [ ] `sem.cb.cfa` — belum diimplementasikan / belum diaudit.
- [ ] `sem.cb.cbsem_wlsmv` — belum diimplementasikan / belum diaudit.
- [ ] `sem.cb.mg_cfa_invariance` — belum diimplementasikan / belum diaudit.
- [ ] `sem.cb.path_analysis` — belum diimplementasikan / belum diaudit.
- [ ] `sem.cb.latent_growth` — belum diimplementasikan / belum diaudit.
- [ ] `script.run.stata` — belum diimplementasikan / belum diaudit.
- [ ] `script.run.spss` — belum diimplementasikan / belum diaudit.
- [ ] `script.run.eviews` — belum diimplementasikan / belum diaudit.

## Bukti verifikasi terakhir

- Commit aktif terakhir saat tracker dibuat: `f79a1b7c815d7092cb98754be484e9f86616c28f`.
- GitHub Rust checks pada head tersebut: **PASS** (format, Clippy, workspace tests, NIST comparison, dependency/license audit).
- Contract schema, Android checks, Android native prerequisites, dan CORE integration: **PASS** pada head tersebut.
- Quick PR oracle: **FAIL** — membutuhkan fixture R tersimpan untuk kedua metode di `tools/oracle_r/fixtures/`, jalur di luar kepemilikan CORE.
- Cross-agent core-contract: **FAIL** — checker PLATFORM melaporkan banyak ID katalog lain hilang; tidak diubah dari jalur CORE dalam batch ini.
- Guard ownership/repository-quality: **FAIL** pada jalur `.github`; perubahan di sana tidak dibuat pada batch ini.
- PR #208 tetap OPEN; tidak di-merge dengan check wajib merah.

## Batasan bukti

EID first-party diverifikasi dengan mencocokkan record Scopus terhadap identitas artikel; status agregator OUCI dan cakupan jurnal/tahun tidak diperlakukan sebagai EID. Audit terbaru memverifikasi 4/6 EID: ANCOVA 3/3 dan MANOVA 1/3. Wilks dan Pillai tetap unresolved; atas instruksi pengguna, pencarian tambahan dihentikan. Jangan menyimpulkan absensi dari kegagalan pencarian, login redirect, atau gap source coverage. Branch dikunci Arena dan tetap pada `arena/b4574895-statistik-sikikaaaa`.


## Scopus article-record audit continuation (2026-12-18)

A first-party Scopus Preview Document Details page at `https://www.scopus.com/pages/publications/0000904703` displays Cochran’s “Analysis of covariance: Its nature and uses,” *Biometrics* 13(3), 261–281 (1957), EID `2-s2.0-0000904703`. The DOI is not shown on the Scopus page; matching is based on title/author/year/journal/volume/pages. This verifies **1/6 first-party EIDs** (ANCOVA 1/3; MANOVA 0/3). Searches for matching first-party records for the other five DOI references were unsuccessful; this continuation also searched each DOI with `Scopus - Document Details`/`EID` and each title with `2-s2.0`/ORCID; it also ran author/page-range queries for the three historical MANOVA papers and Scopus/KISTI terms for Gao et al. No matching EID surfaced; unrelated hits were rejected. A further exact-title/DOI Scopus-targeted search returned publisher/PubMed citation metadata and unrelated Scopus pages, but no matching Scopus record for the five unresolved references. Additional exact-DOI searches of Scopus-linked university repositories and KISTI's Scopus-derived pages surfaced unrelated records; direct Scopus DOI-search URLs for all five unresolved references redirected to the Elsevier sign-in prompt. These outcomes add no first-party EIDs and do not establish article absence. OUCI flags remain secondary. Do not infer absence from search failure, login redirects, or source-coverage gaps. Keep both methods incomplete; do not start a third method.

Further continuation: exact-title/DOI searches explicitly requesting “Scopus ID”/EID still did not surface matching Scopus Document Details pages for Miller–Chapman, Gao, Wilks, Pillai, or Olson. APA PsycNET, Springer/BMC, Oxford Academic, Project Euclid, and Taylor & Francis verify bibliographic identity only; OUCI's flags remain secondary. A citation-list statement about Gao is not an EID or first-party record. Verification remains **1/6 overall** (ANCOVA 1/3; MANOVA 0/3); no absence claim is made. Strict completion is still blocked pending first-party acceptance evidence; do not begin a third method.

## Scopus access and broad identifier-search continuation (2026-12-18)

Ran exact DOI + `2-s2.0` / “Scopus EID/ID” / `AN - SCOPUS` / Scopus `inward/record.url` and publication-page searches for all five unresolved targets, plus exact-title searches for Scopus record links and metadata. Search hits were unrelated records, generic API guidance, citation references, or publisher pages; none matched the target DOI/title as a Scopus document. Separately opened first-party Scopus Preview `results/results.uri` searches by DOI for all five. Each redirected to the official Elsevier identity prompt (“Enter your email to continue with Scopus”) without showing results. This is an access block, not absence evidence. Publisher pages reconfirm article identities; OUCI flags remain secondary. First-party count remains **1/6** (Cochran `2-s2.0-0000904703` only); the other five are unresolved, not absent. Strict completion remains pending and no third method was started.

A final discovery route checked Elsevier Pure institutional portals (exact titles, plus Scopus-document-link terms) for all five unresolved targets. Search returned unrelated portal records or third-party bibliographies citing the targets; no target-specific portal entry with an EID/Scopus Document Details link appeared. Bibliography mentions (e.g. Wilks in a different OUCI-indexed article; Pillai/Olson references in other works) are not records of the cited papers. Still **1/6 first-party EIDs**; unresolved means unverified, not absent. Scopus' own DOI queries continue to stop at sign-in.

User requested Google-based discovery rather than publisher pages for the next pass. Ran Google-indexed exact-title searches and Google Scholar lookup queries, combining each title with Scopus/EID terms and `site:scopus.com/pages/publications`. Google surfaced two Scopus candidate URLs for Miller–Chapman/Gao and two for Wilks/Pillai. Opened each Scopus Document Details page to validate: Miller candidate `85049670418` is *Accessibility: measurement and application in transportation planning* (DOI `10.1080/01441647.2018.1492778`); Gao candidate `0000057635` is *The Randomization Theory of Experimental Inference* (DOI `10.1080/01621459.1955.10501979`); Wilks candidate `85052632777` is *Metabolic syndrome and weight management programs in primary care* (DOI `10.1071/PY18021`); Pillai candidate `105028862629` is a 2025 concrete/nanoparticles article (DOI `10.28991/CEJ-2025-011-12-08`). All are false matches and rejected. Google Scholar and other Google results provided bibliographic/abstract metadata, citation mentions, or secondary index entries but no EID for any target. Olson remains without a candidate. Count unchanged **1/6**; no absence inference; no third method started.

User authorized additional discovery in Stata/EViews/SPSS documentation and GitHub. Ran exact-title/DOI searches across those terms, plus target DOI-only GitHub searches. Stata's official MANOVA documentation references Wilks (1932), and IBM SPSS documentation cites Olson (1974); both are secondary mentions of the works, not target Scopus records or EIDs. Google results included references/abstracts, unrelated software documentation, unrelated GitHub datasets and examples, and general Scopus tooling or schema explanations; no Scopus export, snapshot row, document page, or DOI-matched EID for the five targets was found. Counts remain **1/6** overall (ANCOVA 1/3; MANOVA 0/3). OUCI's Gao “Indexed in Scopus: Yes” is still secondary and supplies no EID. Absence is not inferred; no third method started.

User supplied all six reference PDFs on 2026-12-19. Text extraction confirmed the bibliographic identities for Cochran (1957), Miller & Chapman (2001), Gao et al. (2024), Wilks (1932), and Olson (1974). Important correction: Gao et al.'s actual title is “When does adjusting covariate under randomization help? A comparative study on current practices”; a prior reply incorrectly gave another title. The Pillai (1955) PDF is image/scanned-only to the available text extractor, so its text layer did not confirm its identity. No Scopus EID was present in the text-extractable PDFs. These supplied papers help confirm citation identity but do not constitute Scopus article records. EID status remains **1/6** (Cochran only).

**Major audit update (2026-12-19):** Direct DOI lookup through Elsevier's API, followed by matching official Scopus Document Details pages, verified three additional first-party EIDs:
- Miller & Chapman (2001), DOI `10.1037/0021-843X.110.1.40` → `2-s2.0-0035095424`, official record `https://www.scopus.com/pages/publications/0035095424`.
- Gao, Liu & Matsouaka (2024), DOI `10.1186/s12874-024-02375-3` → `2-s2.0-85207999886`, official record `https://www.scopus.com/pages/publications/85207999886`.
- Olson (1974), DOI `10.1080/01621459.1974.10480224` → `2-s2.0-84919348797`, official record `https://www.scopus.com/pages/publications/84919348797`.
Each fetched first-party Scopus page itself displays the target title and DOI, along with matching author/source/year metadata. With Cochran (1957) already verified as EID `2-s2.0-0000904703`, status rises to **4/6 first-party EIDs verified** (ANCOVA 3/3; MANOVA 1/3). Wilks (1932) and Pillai (1955) remain unresolved. Their DOI-specific requests through the Elsevier API did not load, and Google-indexed exact title/EID searches did not reveal matching official records; these failures do not prove absence. OUCI secondary status is “Yes” for Wilks and “No” for Pillai, but neither secondary claim substitutes for a first-party EID. Supplied PDFs were inspected for bibliographic identity and no Scopus EID was printed in the text-extractable PDFs.
