# PROGRESS.md — Statistik-SikikAAAA

> Tracker ketat 100% sesuai acceptance aktif. Status `[x]` hanya dipakai bila seluruh implementasi, literatur, multi-DGP, verifikasi CI, dan penutupan PR terpenuhi. Checklist CORE (`docs/progress/core/method-checklist.md`) terpisah: `[x]` di sana hanya berarti jalur engine/katalog tersedia.

## Ringkasan

- **Selesai 100% terverifikasi: 0 / 283.** Belum ada metode yang memenuhi dan memiliki bukti lengkap pada tracker ketat ini.
- **Jalur implementasi engine yang terdaftar: 29 / 283.** Keberadaan kode tidak dipromosikan menjadi selesai 100% tanpa bukti SOP.
- **Batch aktif (tepat 2 ID):** `general.anova.ancova` dan `general.anova.manova`.
- **Branch aktif:** `arena/b4574895-statistik-sikikaaaa` (branch dikunci oleh Arena). PR #249 (oracle), #251 (cakupan sumber), #253 (hambatan lookup), #255 (matriks enam DOI), dan #257 (hasil lookup DOI-matched OUCI) merged; PR tracker #252, #254, dan #258 juga merged pada 2026-12-19. Checks dokumentasi lulus setelah OUCI link disimpan sebagai URL salin-tempel karena CI mendapat 403. OUCI merupakan bukti sekunder, bukan hasil first-party Scopus/EID.
- Repository memakai `rust-core/stat-engine` sebagai crate metode; tidak ada direktori `stat-methods`. Struktur modul, test, dan data per-metode sudah dipisahkan di crate yang ada.

## 1. Metode selesai 100%

Belum ada entri yang boleh dicentang `[x]` pada standar ketat ini. Sebanyak 29 checkmark historis di checklist CORE hanya mencatat keberadaan jalur implementasi, bukan completion. Audit independen per metode belum membuktikan seluruh syarat literatur Scopus, multi-DGP, dan penutupan CI/PR.

## 2. Batch aktif pada sesi ini — belum selesai

| ID | Implementasi | Test / dataset | Literatur | CI / PR |
|---|---|---|---|---|
| `general.anova.ancova` | `rust-core/stat-engine/src/anova/ancova.rs` | `rust-core/stat-engine/tests/anova/ancova_test.rs`; `rust-core/stat-engine/tests/synthetic_data/anova/ancova/` (4 DGP + ground truth) | DOI-matched OUCI reports Scopus **Yes (3/3)**; first-party Scopus EID **0/3**, belum diverifikasi | Hosted Rust, quick oracle, ownership, guard, actionlint, dan repository-quality lulus pada PR #249; matriks OUCI DOI-matched lulus checks dan PR #257 merged. Direct Scopus lookup tetap terhalang sign-in; EID belum diverifikasi dan strict completion tertunda. |
| `general.anova.manova` | `rust-core/stat-engine/src/anova/manova.rs` | `rust-core/stat-engine/tests/anova/manova_test.rs`; `rust-core/stat-engine/tests/synthetic_data/anova/manova/` (4 DGP + ground truth) | DOI-matched OUCI reports Scopus **Yes 2/3, No 1/3**; first-party Scopus EID **0/3**, belum diverifikasi | Hosted Rust, quick oracle, ownership, guard, actionlint, dan repository-quality lulus pada PR #249; matriks OUCI DOI-matched lulus checks dan PR #257 merged. Direct Scopus lookup tetap terhalang sign-in; EID belum diverifikasi dan strict completion tertunda. |

Pemeriksaan lanjutan yang masih terbuka: corroborate OUCI’s article-level fields with first-party Scopus document pages/EIDs for all six DOIs. OUCI reports “Yes” for Cochran, Miller–Chapman, Gao, Wilks, and Olson, and “No” for Pillai (DOI-matched pages; see `docs/literature/anova-ancova.md` and `docs/literature/anova-manova.md`). These are secondary-source reports, not verified Scopus EIDs, and do not yet satisfy strict completion.

Ringkasan source-level: tiga tahun terbit merupakan kandidat cakupan jurnal (Miller & Chapman 2001, Gao et al. 2024, Olson 1974). Tiga referensi lain tidak mendapat dukungan source/year dari pemeriksaan yang ditemukan (Cochran 1957 berada pada gap cakupan Biometrics; tahun Wilks 1932 tidak tercantum pada source profile Biometrika; pencarian ISSN Annals of Mathematical Statistics menghasilkan nol baris). Ini bukan kesimpulan ada/tidaknya rekaman artikel individual.

Percobaan Scopus Preview langsung pada keenam DOI per 2026-12-19 semuanya dialihkan ke halaman sign-in Elsevier sebelum hasil dokumen/EID tampil. Tidak ada EID first-party yang berhasil diverifikasi (0/6); hambatan akses ini bukan bukti bahwa artikel tidak ada di Scopus. OUCI menunjukkan lima status “Yes” dan satu “No” pada halaman artikel DOI-matched, tetapi tetap merupakan metadata aggregator yang belum dikonfirmasi langsung di Scopus.

Kedua ID telah memiliki dispatch, registry descriptors, dataset deterministik multi-DGP (baseline, heterogen/nonlinier, heavy-tailed, edge/missing), dan pengujian integrasi. Jangan ubah status menjadi `[x]` sampai semua check wajib hijau, isu fixture/cross-agent terselesaikan oleh pemilik jalurnya, dan PR merge selesai.

## 3. Antrean metode mendatang

Urutan antrean mengikuti A.8. Dua ID tepat setelah batch aktif ditandai `NEXT`; jangan mulai sebelum batch aktif diterima dan ditutup.

- `[ ] NEXT` `general.posthoc.tukey`
- `[ ] NEXT` `general.posthoc.bonferroni`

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
- [ ] `general.anova.ancova` — **IN PROGRESS — batch aktif; strict completion belum terpenuhi**.
- [ ] `general.anova.manova` — **IN PROGRESS — batch aktif; strict completion belum terpenuhi**.
- [ ] `general.anova.welch_oneway` — belum diimplementasikan / belum diaudit.
- [ ] `general.anova.repeated_measures` — belum diimplementasikan / belum diaudit.
- [ ] `general.anova.mixed_design` — belum diimplementasikan / belum diaudit.
- [ ] `general.posthoc.tukey` — **NEXT — setelah batch aktif ditutup**.
- [ ] `general.posthoc.bonferroni` — **NEXT — setelah batch aktif ditutup**.
- [ ] `general.posthoc.games_howell` — belum diimplementasikan / belum diaudit.
- [ ] `general.posthoc.scheffe` — belum diimplementasikan / belum diaudit.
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

Referensi jurnal/DOI pada registry dan `docs/literature/anova-*.md` diverifikasi sebagai sitasi. Tidak ada klaim bahwa jurnal tersebut terindeks Scopus karena indeks Scopus tidak diperiksa langsung. Root tracker ini dibuat sesuai permintaan aktif; branch tidak diganti karena Arena mengunci satu branch per sesi.
