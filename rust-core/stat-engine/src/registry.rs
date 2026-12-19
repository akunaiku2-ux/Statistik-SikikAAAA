//! Canonical method catalogue derived from Charter A.8. Methods not yet
//! backed by the executable engine are exposed honestly as `planned`.

use stat_data::{DataType, Measure};

pub const DESCRIPTIVES_SUMMARY_ID: &str = "general.descriptives.summary";
pub const DESCRIPTIVES_EXPLORE_ID: &str = "general.descriptives.explore";
pub const CROSSTABS_ASSOCIATION_ID: &str = "general.crosstabs.association";
pub const SHAPIRO_WILK_ID: &str = "general.assumptions.shapiro_wilk";
pub const LEVENE_ID: &str = "general.assumptions.levene";
pub const BARTLETT_ID: &str = "general.assumptions.bartlett";
pub const TTEST_ONE_SAMPLE_ID: &str = "general.ttest.one_sample";
pub const TTEST_INDEPENDENT_ID: &str = "general.ttest.independent";
pub const TTEST_PAIRED_ID: &str = "general.ttest.paired";
pub const ANOVA_ONEWAY_ID: &str = "general.anova.oneway";
pub const ANOVA_TWOWAY_ID: &str = "general.anova.twoway";
pub const OLS_ID: &str = "general.reg.ols";
pub const PEARSON_ID: &str = "general.corr.pearson";
pub const SPEARMAN_ID: &str = "general.corr.spearman";
pub const KENDALL_ID: &str = "general.corr.kendall_tau_b";
pub const PARTIAL_CORR_ID: &str = "general.corr.partial";
pub const CRONBACH_ALPHA_ID: &str = "general.reliability.cronbach_alpha";
pub const MANN_WHITNEY_ID: &str = "general.nonpar.mann_whitney";
pub const WILCOXON_ID: &str = "general.nonpar.wilcoxon";

const METHOD_IDS: &[&str] = &[
    "general.descriptives.summary",
    "general.descriptives.explore",
    "general.crosstabs.association",
    "general.assumptions.shapiro_wilk",
    "general.assumptions.ks_lilliefors",
    "general.assumptions.levene",
    "general.assumptions.bartlett",
    "general.ttest.one_sample",
    "general.ttest.independent",
    "general.ttest.paired",
    "general.anova.oneway",
    "general.anova.twoway",
    "general.anova.ancova",
    "general.anova.manova",
    "general.posthoc.tukey",
    "general.posthoc.bonferroni",
    "general.posthoc.games_howell",
    "general.nonpar.mann_whitney",
    "general.nonpar.wilcoxon",
    "general.nonpar.kruskal_wallis",
    "general.nonpar.friedman",
    "general.corr.pearson",
    "general.corr.spearman",
    "general.corr.kendall_tau_b",
    "general.corr.partial",
    "general.reliability.cronbach_alpha",
    "general.reliability.mcdonald_omega",
    "general.dimred.efa",
    "general.dimred.pca",
    "general.cluster.kmeans",
    "general.cluster.hierarchical",
    "general.discriminant.lda",
    "general.reg.ols",
    "general.reg.logit_binary",
    "general.reg.logit_multinomial",
    "general.reg.ordinal",
    "general.glm.poisson",
    "general.glm.negbin",
    "general.mixed.lmm",
    "general.survival.kaplan_meier",
    "general.survival.cox",
    "general.diag.roc_auc",
    "econ.ts.unitroot_adf",
    "econ.ts.unitroot_pp",
    "econ.ts.unitroot_kpss",
    "econ.ts.unitroot_zivot_andrews",
    "econ.ts.filter_hp",
    "econ.ts.stl",
    "econ.ts.lag_selection",
    "econ.ts.arima",
    "econ.ts.sarimax",
    "econ.ts.ardl_bounds",
    "econ.ts.coint_engle_granger",
    "econ.ts.coint_johansen",
    "econ.ts.var",
    "econ.ts.svar",
    "econ.ts.vecm",
    "econ.ts.granger",
    "econ.ts.garch",
    "econ.ts.egarch",
    "econ.ts.gjr_garch",
    "econ.ts.forecast_eval",
    "econ.diag.breusch_godfrey",
    "econ.diag.arch_lm",
    "econ.diag.jarque_bera",
    "econ.diag.chow",
    "econ.diag.quandt_andrews",
    "econ.diag.bai_perron",
    "econ.diag.cusum",
    "econ.diag.cusumsq",
    "econ.panel.pooled_ols",
    "econ.panel.fixed_effects",
    "econ.panel.random_effects",
    "econ.panel.first_difference",
    "econ.panel.specification_tests",
    "econ.panel.hdfe",
    "econ.panel.iv_2sls",
    "econ.panel.gmm_ab_diff",
    "econ.panel.gmm_ab_sys",
    "econ.micro.margins",
    "econ.micro.tobit",
    "econ.micro.heckman_two_step",
    "econ.micro.quantile_regression",
    "econ.post.wald_test",
    "econ.post.lincom",
    "econ.post.nlcom",
    "causal.did.callaway_santanna",
    "causal.did.sun_abraham",
    "causal.did.imputation_borusyak",
    "causal.did.lp_did",
    "causal.did.honest_did",
    "causal.did.event_study",
    "causal.sdid.synthetic_did",
    "causal.matching.psm",
    "causal.matching.aipw",
    "causal.rdd.sharp",
    "causal.rdd.fuzzy",
    "causal.dml.dml",
    "sem.pls.pls_sem",
    "sem.pls.plsc",
    "sem.pls.bootstrap",
    "sem.pls.mediation",
    "sem.pls.moderation",
    "sem.pls.quadratic",
    "sem.pls.higher_order",
    "sem.pls.mga",
    "sem.pls.micom",
    "sem.pls.fimix",
    "sem.pls.copula_endogeneity",
    "sem.pls.plspredict",
    "sem.pls.cvpat",
    "sem.pls.ipma",
    "sem.pls.nca",
    "sem.eval.htmt",
    "sem.eval.fornell_larcker",
    "sem.eval.blindfolding_q2",
    "sem.cb.cbsem_ml",
    "sem.cb.cbsem_mlm",
    "script.run.stata",
    "script.run.spss",
    "script.run.eviews",
];

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MethodStatus {
    Implemented,
    Planned,
}

impl MethodStatus {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Implemented => "implemented",
            Self::Planned => "planned",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CompatibilityProfile {
    Neutral,
    Spss,
    Stata,
    Eviews,
    SmartPls,
}

impl CompatibilityProfile {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Neutral => "neutral",
            Self::Spss => "spss",
            Self::Stata => "stata",
            Self::Eviews => "eviews",
            Self::SmartPls => "smartpls",
        }
    }

    pub fn parse(value: &str) -> Option<Self> {
        match value {
            "neutral" => Some(Self::Neutral),
            "spss" => Some(Self::Spss),
            "stata" => Some(Self::Stata),
            "eviews" => Some(Self::Eviews),
            "smartpls" => Some(Self::SmartPls),
            _ => None,
        }
    }
}

#[derive(Debug, Clone, PartialEq)]
pub enum MethodOptionValue {
    Boolean(bool),
    Integer(i64),
    Number(f64),
    String(String),
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MethodOptionKind {
    Boolean,
    Integer,
    Float,
    String,
}

impl MethodOptionKind {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Boolean => "bool",
            Self::Integer => "int",
            Self::Float => "float",
            Self::String => "string",
        }
    }
}

#[derive(Debug, Clone, PartialEq)]
pub struct MethodOptionDescriptor {
    pub key: String,
    pub kind: MethodOptionKind,
    pub default: MethodOptionValue,
    pub advanced: bool,
    pub label_id: String,
    pub label_en: String,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MethodSlot {
    pub key: String,
    pub label_id: String,
    pub label_en: String,
    pub measures: Vec<Measure>,
    pub data_types: Vec<DataType>,
    pub min: usize,
    pub max: usize,
    pub required: bool,
}

#[derive(Debug, Clone, PartialEq)]
pub struct MethodReferenceDescriptor {
    pub id: String,
    pub citation_text: String,
    pub doi: Option<String>,
    pub url: Option<String>,
    pub why_id: String,
    pub why_en: String,
    pub verified: bool,
}

#[derive(Debug, Clone, PartialEq)]
pub struct MethodDescriptor {
    pub id: String,
    pub tier: String,
    pub family: String,
    pub title_id: String,
    pub title_en: String,
    pub description_id: String,
    pub description_en: String,
    pub status: MethodStatus,
    pub profiles_supported: Vec<CompatibilityProfile>,
    pub slots: Vec<MethodSlot>,
    pub options: Vec<MethodOptionDescriptor>,
    pub references: Vec<MethodReferenceDescriptor>,
    pub supports_canvas: bool,
}

/// Returns the v1 registry IDs in the order defined by Charter A.8.
pub fn method_ids() -> &'static [&'static str] {
    METHOD_IDS
}

/// Returns descriptors for all 121 canonical v1 registry entries.
/// Only methods with a working engine dispatch are marked `implemented`.
pub fn method_catalog() -> Vec<MethodDescriptor> {
    METHOD_IDS.iter().map(|id| descriptor(id)).collect()
}

pub fn method_descriptor(method_id: &str) -> Option<MethodDescriptor> {
    METHOD_IDS
        .iter()
        .find(|id| **id == method_id)
        .map(|id| descriptor(id))
}

fn descriptor(method_id: &str) -> MethodDescriptor {
    let mut parts = method_id.split('.');
    let tier = parts.next().unwrap_or_default();
    let family = parts.next().unwrap_or_default();
    let method = parts.collect::<Vec<_>>().join(".");
    let is_descriptives = method_id == DESCRIPTIVES_SUMMARY_ID;
    let is_explore = method_id == DESCRIPTIVES_EXPLORE_ID;
    let is_crosstabs = method_id == CROSSTABS_ASSOCIATION_ID;
    let is_shapiro_wilk = method_id == SHAPIRO_WILK_ID;
    let is_levene = method_id == LEVENE_ID;
    let is_bartlett = method_id == BARTLETT_ID;
    let is_ttest_one_sample = method_id == TTEST_ONE_SAMPLE_ID;
    let is_ttest_independent = method_id == TTEST_INDEPENDENT_ID;
    let is_ttest_paired = method_id == TTEST_PAIRED_ID;
    let is_anova_oneway = method_id == ANOVA_ONEWAY_ID;
    let is_anova_twoway = method_id == ANOVA_TWOWAY_ID;
    let is_ols = method_id == OLS_ID;
    let is_pearson = method_id == PEARSON_ID;
    let is_spearman = method_id == SPEARMAN_ID;
    let is_kendall = method_id == KENDALL_ID;
    let is_partial_corr = method_id == PARTIAL_CORR_ID;
    let is_cronbach_alpha = method_id == CRONBACH_ALPHA_ID;
    let is_mann_whitney = method_id == MANN_WHITNEY_ID;
    let is_wilcoxon = method_id == WILCOXON_ID;
    let implemented = is_descriptives
        || is_explore
        || is_crosstabs
        || is_shapiro_wilk
        || is_levene
        || is_bartlett
        || is_ttest_one_sample
        || is_ttest_independent
        || is_ttest_paired
        || is_anova_oneway
        || is_anova_twoway
        || is_ols
        || is_pearson
        || is_spearman
        || is_kendall
        || is_partial_corr
        || is_cronbach_alpha
        || is_mann_whitney
        || is_wilcoxon;
    let title_en = humanize(&method);
    let title_id = if is_descriptives {
        "Ringkasan deskriptif".to_owned()
    } else if is_explore {
        "Eksplorasi distribusi".to_owned()
    } else if is_crosstabs {
        "Asosiasi tabulasi silang".to_owned()
    } else if is_shapiro_wilk {
        "Uji normalitas Shapiro-Wilk".to_owned()
    } else if is_levene {
        "Uji kesamaan varians Levene".to_owned()
    } else if is_bartlett {
        "Uji Bartlett kesamaan varians".to_owned()
    } else if is_ttest_one_sample {
        "Uji t satu sampel".to_owned()
    } else if is_ttest_independent {
        "Uji t dua sampel independen".to_owned()
    } else if is_ttest_paired {
        "Uji t berpasangan".to_owned()
    } else if is_anova_oneway {
        "ANOVA satu arah".to_owned()
    } else if is_anova_twoway {
        "ANOVA faktorial dua arah".to_owned()
    } else if is_ols {
        "Regresi kuadrat terkecil biasa".to_owned()
    } else if is_pearson {
        "Korelasi Pearson".to_owned()
    } else if is_spearman {
        "Korelasi peringkat Spearman".to_owned()
    } else if is_kendall {
        "Korelasi Kendall tau-b".to_owned()
    } else if is_partial_corr {
        "Korelasi parsial Pearson".to_owned()
    } else if is_cronbach_alpha {
        "Alfa Cronbach".to_owned()
    } else if is_mann_whitney {
        "Uji Mann–Whitney".to_owned()
    } else if is_wilcoxon {
        "Uji signed-rank Wilcoxon".to_owned()
    } else {
        format!("Metode {}", title_en)
    };
    let description_id = if is_descriptives {
        "Ringkasan numerik dengan simpangan baku sampel, momen bentuk terkoreksi, kuantil tipe 7, galat baku, dan interval kepercayaan t 95%.".to_owned()
    } else if is_explore {
        "Tabel ringkasan numerik dengan histogram berbasis jumlah bin yang dapat dikonfigurasi dan plot kuantil normal untuk setiap variabel numerik.".to_owned()
    } else if is_crosstabs {
        "Tabulasi silang kategorikal dengan uji chi-kuadrat Pearson, Fisher eksak 2x2, V Cramér, koefisien kontingensi, Gamma Goodman-Kruskal, dan Somers' D ordinal.".to_owned()
    } else if is_shapiro_wilk {
        "Uji Shapiro-Wilk Royston untuk sampel 3 sampai 5.000 pengamatan, dengan nilai W dan pendekatan p-value finite-sample.".to_owned()
    } else if is_levene {
        "Menguji kesamaan varians antar kelompok dengan statistik Levene berbasis deviasi absolut dari mean atau median, serta p-value distribusi F.".to_owned()
    } else if is_bartlett {
        "Uji Bartlett untuk kesamaan varians kelompok dengan koreksi sampel kecil dan pendekatan distribusi chi-kuadrat; sensitif terhadap penyimpangan normalitas.".to_owned()
    } else if is_ttest_one_sample {
        "Menguji rerata satu sampel terhadap nilai hipotesis dengan distribusi t Student dan interval kepercayaan yang sesuai dengan hipotesis alternatif.".to_owned()
    } else if is_ttest_independent {
        "Membandingkan rerata dua kelompok independen dengan uji Welch atau varians gabungan serta interval kepercayaan untuk perbedaan rerata.".to_owned()
    } else if is_ttest_paired {
        "Menguji rerata selisih pasangan pengukuran terkait menggunakan distribusi t Student dan interval kepercayaan untuk perubahan rerata.".to_owned()
    } else if is_anova_oneway {
        "Menguji kesamaan rerata beberapa kelompok independen dengan ANOVA satu arah, tabel SS/df/MS, statistik F, p-value, dan eta kuadrat.".to_owned()
    } else if is_anova_twoway {
        "ANOVA faktorial dua arah dengan efek faktor A, faktor B, dan interaksi; versi ini mensyaratkan desain sel lengkap dan seimbang.".to_owned()
    } else if is_ols {
        "Estimasi koefisien OLS ber-rank penuh, statistik kecocokan, dan galat baku klasik koefisien; nilai-p, interval kepercayaan, dan kovarians robust belum tersedia.".to_owned()
    } else if is_pearson {
        "Korelasi Pearson product-moment, uji t untuk korelasi nol, nilai-p sesuai hipotesis alternatif, dan interval kepercayaan transformasi Fisher.".to_owned()
    } else if is_spearman {
        "Korelasi peringkat Spearman dengan peringkat midrank untuk ties dan uji asimtotik t, termasuk hipotesis alternatif satu atau dua sisi.".to_owned()
    } else if is_kendall {
        "Korelasi Kendall tau-b dengan koreksi ties, varians asimtotik dan uji normal satu atau dua sisi.".to_owned()
    } else if is_partial_corr {
        "Korelasi Pearson antara residual dua variabel setelah masing-masing diregresikan pada satu atau lebih variabel kontrol.".to_owned()
    } else if is_mann_whitney {
        "Membandingkan dua sampel independen menggunakan jumlah peringkat Mann–Whitney dengan pendekatan normal dan koreksi ties.".to_owned()
    } else if is_wilcoxon {
        "Menguji pergeseran berpasangan menggunakan jumlah peringkat bertanda, mengabaikan selisih nol, dan pendekatan normal terkoreksi ties.".to_owned()
    } else if is_cronbach_alpha {
        "Mengukur konsistensi internal beberapa item dengan alfa Cronbach mentah atau terstandar."
            .to_owned()
    } else {
        "Metode tercatat dalam registri dan belum tersedia.".to_owned()
    };
    let description_en = if is_descriptives {
        "Numeric summary with sample standard deviation, bias-adjusted shape moments, type-7 quantiles, standard errors, and a two-sided 95% Student-t mean interval.".to_owned()
    } else if is_explore {
        "Numeric summary table, configurable equal-width histogram, and normal quantile plot for each numeric variable.".to_owned()
    } else if is_crosstabs {
        "Categorical cross-tabulation with Pearson chi-square, two-sided 2x2 Fisher exact test, Cramer's V, contingency coefficient, Goodman-Kruskal gamma, and directional ordinal Somers' D.".to_owned()
    } else if is_shapiro_wilk {
        "Royston Shapiro-Wilk normality test for samples of 3 to 5,000 observations, returning W and a finite-sample p-value approximation.".to_owned()
    } else if is_levene {
        "Tests equality of variance across groups using Levene statistics based on absolute deviations from group means or medians, with an F-distribution p-value.".to_owned()
    } else if is_bartlett {
        "Bartlett's test of equal group variances with a small-sample correction and chi-square p-value; it is sensitive to departures from normality.".to_owned()
    } else if is_ttest_one_sample {
        "Tests a sample mean against a hypothesized value using Student's t distribution and an alternative-consistent confidence interval.".to_owned()
    } else if is_ttest_independent {
        "Compares two independent group means using Welch's or pooled-variance t-test with an interval for the mean difference.".to_owned()
    } else if is_ttest_paired {
        "Tests the mean difference between paired measurements using Student's t distribution and a confidence interval for the mean change.".to_owned()
    } else if is_anova_oneway {
        "Tests equality of independent group means with one-way ANOVA, reporting sums of squares, degrees of freedom, mean squares, F, p-value, and eta squared.".to_owned()
    } else if is_anova_twoway {
        "Factorial two-way ANOVA for factors A and B plus their interaction; this implementation requires a complete balanced-cell design.".to_owned()
    } else if is_ols {
        "Full-rank OLS coefficient estimates, fit statistics, and classical coefficient standard errors; p-values, confidence intervals, and robust covariance are not yet available.".to_owned()
    } else if is_pearson {
        "Pearson product-moment correlation, a t test of zero correlation, alternative-specific p-values, and Fisher-transformation confidence intervals.".to_owned()
    } else if is_spearman {
        "Spearman rank correlation with average ranks for ties and asymptotic t inference for one- or two-sided alternatives.".to_owned()
    } else if is_kendall {
        "Kendall tau-b correlation with tie correction, asymptotic variance, and one- or two-sided normal inference.".to_owned()
    } else if is_partial_corr {
        "Pearson correlation between two variables after linearly controlling for one or more covariates.".to_owned()
    } else if is_mann_whitney {
        "Compares two independent samples using the Mann–Whitney rank sum with a tie-corrected normal approximation.".to_owned()
    } else if is_wilcoxon {
        "Tests paired shifts using the signed-rank sum, discarding zero differences and using a tie-corrected normal approximation.".to_owned()
    } else if is_cronbach_alpha {
        "Measures internal consistency across items using raw or standardized Cronbach's alpha."
            .to_owned()
    } else {
        "This method is registered but not yet implemented.".to_owned()
    };
    let slots = if is_descriptives || is_explore || is_shapiro_wilk || is_ttest_one_sample {
        vec![numeric_slot("variables", "Variabel", "Variables", 1, 64)]
    } else if is_ttest_independent {
        vec![
            numeric_slot("group_a", "Kelompok A", "Group A", 1, 1),
            numeric_slot("group_b", "Kelompok B", "Group B", 1, 1),
        ]
    } else if is_ttest_paired {
        vec![
            numeric_slot("first", "Pengukuran pertama", "First measurement", 1, 1),
            numeric_slot("second", "Pengukuran kedua", "Second measurement", 1, 1),
        ]
    } else if is_anova_oneway {
        vec![
            numeric_slot("dependent", "Variabel dependen", "Dependent variable", 1, 1),
            categorical_slot("group", "Kelompok", "Group"),
        ]
    } else if is_anova_twoway {
        vec![
            numeric_slot("dependent", "Variabel dependen", "Dependent variable", 1, 1),
            categorical_slot("factor_a", "Faktor A", "Factor A"),
            categorical_slot("factor_b", "Faktor B", "Factor B"),
        ]
    } else if is_levene {
        vec![
            numeric_slot("variables", "Variabel", "Variables", 1, 64),
            categorical_slot("groups", "Kelompok", "Groups"),
        ]
    } else if is_bartlett {
        vec![
            numeric_slot("dependent", "Variabel dependen", "Dependent variable", 1, 1),
            categorical_slot("group", "Kelompok", "Group"),
        ]
    } else if is_crosstabs {
        vec![
            categorical_slot("rows", "Baris", "Rows"),
            categorical_slot("columns", "Kolom", "Columns"),
        ]
    } else if is_mann_whitney {
        vec![
            numeric_slot("group_a", "Kelompok A", "Group A", 1, 1),
            numeric_slot("group_b", "Kelompok B", "Group B", 1, 1),
        ]
    } else if is_wilcoxon {
        vec![
            numeric_slot("first", "Pengukuran pertama", "First measurement", 1, 1),
            numeric_slot("second", "Pengukuran kedua", "Second measurement", 1, 1),
        ]
    } else if is_cronbach_alpha {
        vec![numeric_slot("items", "Item", "Items", 2, 64)]
    } else if is_partial_corr {
        vec![
            numeric_slot("variables", "Variabel", "Variables", 2, 2),
            numeric_slot("controls", "Variabel kontrol", "Control variables", 1, 64),
        ]
    } else if is_pearson || is_spearman || is_kendall {
        vec![numeric_slot("variables", "Variabel", "Variables", 2, 2)]
    } else if is_ols {
        vec![
            numeric_slot("dependent", "Variabel dependen", "Dependent variable", 1, 1),
            numeric_slot(
                "predictors",
                "Prediktor",
                "Predictors",
                1,
                u32::MAX as usize,
            ),
        ]
    } else {
        Vec::new()
    };
    let options = if is_spearman || is_kendall || is_mann_whitney || is_wilcoxon {
        vec![
            MethodOptionDescriptor {
                key: "exact".to_owned(),
                kind: MethodOptionKind::Boolean,
                default: MethodOptionValue::Boolean(false),
                advanced: false,
                label_id: "Uji eksak".to_owned(),
                label_en: "Exact test".to_owned(),
            },
            MethodOptionDescriptor {
                key: "continuity".to_owned(),
                kind: MethodOptionKind::Boolean,
                default: MethodOptionValue::Boolean(false),
                advanced: false,
                label_id: "Koreksi kontinuitas".to_owned(),
                label_en: "Continuity correction".to_owned(),
            },
            MethodOptionDescriptor {
                key: "alternative".to_owned(),
                kind: MethodOptionKind::String,
                default: MethodOptionValue::String("two.sided".to_owned()),
                advanced: false,
                label_id: "Hipotesis alternatif".to_owned(),
                label_en: "Alternative hypothesis".to_owned(),
            },
            MethodOptionDescriptor {
                key: "na_action".to_owned(),
                kind: MethodOptionKind::String,
                default: MethodOptionValue::String("fail".to_owned()),
                advanced: false,
                label_id: "Penanganan nilai hilang".to_owned(),
                label_en: "Missing-value action".to_owned(),
            },
        ]
    } else if is_cronbach_alpha {
        vec![
            MethodOptionDescriptor {
                key: "standardized".to_owned(),
                kind: MethodOptionKind::Boolean,
                default: MethodOptionValue::Boolean(false),
                advanced: false,
                label_id: "Alfa terstandar".to_owned(),
                label_en: "Standardized alpha".to_owned(),
            },
            MethodOptionDescriptor {
                key: "na_action".to_owned(),
                kind: MethodOptionKind::String,
                default: MethodOptionValue::String("fail".to_owned()),
                advanced: false,
                label_id: "Penanganan nilai hilang".to_owned(),
                label_en: "Missing-value action".to_owned(),
            },
        ]
    } else if is_partial_corr {
        vec![
            MethodOptionDescriptor {
                key: "method".to_owned(),
                kind: MethodOptionKind::String,
                default: MethodOptionValue::String("pearson".to_owned()),
                advanced: false,
                label_id: "Metode".to_owned(),
                label_en: "Method".to_owned(),
            },
            MethodOptionDescriptor {
                key: "alternative".to_owned(),
                kind: MethodOptionKind::String,
                default: MethodOptionValue::String("two.sided".to_owned()),
                advanced: false,
                label_id: "Hipotesis alternatif".to_owned(),
                label_en: "Alternative hypothesis".to_owned(),
            },
            MethodOptionDescriptor {
                key: "na_action".to_owned(),
                kind: MethodOptionKind::String,
                default: MethodOptionValue::String("fail".to_owned()),
                advanced: false,
                label_id: "Penanganan nilai hilang".to_owned(),
                label_en: "Missing-value action".to_owned(),
            },
        ]
    } else if is_pearson {
        vec![
            MethodOptionDescriptor {
                key: "alternative".to_owned(),
                kind: MethodOptionKind::String,
                default: MethodOptionValue::String("two.sided".to_owned()),
                advanced: false,
                label_id: "Hipotesis alternatif".to_owned(),
                label_en: "Alternative hypothesis".to_owned(),
            },
            MethodOptionDescriptor {
                key: "confidence".to_owned(),
                kind: MethodOptionKind::Float,
                default: MethodOptionValue::Number(0.95),
                advanced: false,
                label_id: "Tingkat kepercayaan".to_owned(),
                label_en: "Confidence level".to_owned(),
            },
            MethodOptionDescriptor {
                key: "na_action".to_owned(),
                kind: MethodOptionKind::String,
                default: MethodOptionValue::String("fail".to_owned()),
                advanced: false,
                label_id: "Penanganan nilai hilang".to_owned(),
                label_en: "Missing-value action".to_owned(),
            },
        ]
    } else if is_anova_twoway || is_anova_oneway {
        vec![MethodOptionDescriptor {
            key: "na_action".to_owned(),
            kind: MethodOptionKind::String,
            default: MethodOptionValue::String("fail".to_owned()),
            advanced: false,
            label_id: "Penanganan nilai hilang".to_owned(),
            label_en: "Missing-value action".to_owned(),
        }]
    } else if is_ttest_independent {
        vec![
            MethodOptionDescriptor {
                key: "var_equal".to_owned(),
                kind: MethodOptionKind::Boolean,
                default: MethodOptionValue::Boolean(false),
                advanced: false,
                label_id: "Varians sama".to_owned(),
                label_en: "Assume equal variances".to_owned(),
            },
            MethodOptionDescriptor {
                key: "alternative".to_owned(),
                kind: MethodOptionKind::String,
                default: MethodOptionValue::String("two.sided".to_owned()),
                advanced: false,
                label_id: "Hipotesis alternatif".to_owned(),
                label_en: "Alternative hypothesis".to_owned(),
            },
            MethodOptionDescriptor {
                key: "confidence".to_owned(),
                kind: MethodOptionKind::Float,
                default: MethodOptionValue::Number(0.95),
                advanced: false,
                label_id: "Tingkat kepercayaan".to_owned(),
                label_en: "Confidence level".to_owned(),
            },
            MethodOptionDescriptor {
                key: "na_action".to_owned(),
                kind: MethodOptionKind::String,
                default: MethodOptionValue::String("omit".to_owned()),
                advanced: false,
                label_id: "Penanganan nilai hilang".to_owned(),
                label_en: "Missing-value action".to_owned(),
            },
        ]
    } else if is_ttest_paired {
        vec![
            MethodOptionDescriptor {
                key: "alternative".to_owned(),
                kind: MethodOptionKind::String,
                default: MethodOptionValue::String("two.sided".to_owned()),
                advanced: false,
                label_id: "Hipotesis alternatif".to_owned(),
                label_en: "Alternative hypothesis".to_owned(),
            },
            MethodOptionDescriptor {
                key: "confidence".to_owned(),
                kind: MethodOptionKind::Float,
                default: MethodOptionValue::Number(0.95),
                advanced: false,
                label_id: "Tingkat kepercayaan".to_owned(),
                label_en: "Confidence level".to_owned(),
            },
            MethodOptionDescriptor {
                key: "na_action".to_owned(),
                kind: MethodOptionKind::String,
                default: MethodOptionValue::String("omit".to_owned()),
                advanced: false,
                label_id: "Penanganan nilai hilang".to_owned(),
                label_en: "Missing-value action".to_owned(),
            },
        ]
    } else if is_ttest_one_sample {
        vec![
            MethodOptionDescriptor {
                key: "mu".to_owned(),
                kind: MethodOptionKind::Float,
                default: MethodOptionValue::Number(0.0),
                advanced: false,
                label_id: "Rerata hipotesis".to_owned(),
                label_en: "Hypothesized mean".to_owned(),
            },
            MethodOptionDescriptor {
                key: "alternative".to_owned(),
                kind: MethodOptionKind::String,
                default: MethodOptionValue::String("two.sided".to_owned()),
                advanced: false,
                label_id: "Hipotesis alternatif".to_owned(),
                label_en: "Alternative hypothesis".to_owned(),
            },
            MethodOptionDescriptor {
                key: "confidence".to_owned(),
                kind: MethodOptionKind::Float,
                default: MethodOptionValue::Number(0.95),
                advanced: false,
                label_id: "Tingkat kepercayaan".to_owned(),
                label_en: "Confidence level".to_owned(),
            },
            MethodOptionDescriptor {
                key: "na_action".to_owned(),
                kind: MethodOptionKind::String,
                default: MethodOptionValue::String("omit".to_owned()),
                advanced: false,
                label_id: "Penanganan nilai hilang".to_owned(),
                label_en: "Missing-value action".to_owned(),
            },
        ]
    } else if is_bartlett {
        vec![MethodOptionDescriptor {
            key: "na_action".to_owned(),
            kind: MethodOptionKind::String,
            default: MethodOptionValue::String("fail".to_owned()),
            advanced: false,
            label_id: "Penanganan nilai hilang".to_owned(),
            label_en: "Missing-value action".to_owned(),
        }]
    } else if is_levene {
        vec![
            MethodOptionDescriptor {
                key: "center".to_owned(),
                kind: MethodOptionKind::String,
                default: MethodOptionValue::String("median".to_owned()),
                advanced: false,
                label_id: "Pemusatan deviasi".to_owned(),
                label_en: "Deviation center".to_owned(),
            },
            MethodOptionDescriptor {
                key: "na_action".to_owned(),
                kind: MethodOptionKind::String,
                default: MethodOptionValue::String("omit".to_owned()),
                advanced: false,
                label_id: "Penanganan nilai hilang".to_owned(),
                label_en: "Missing-value action".to_owned(),
            },
        ]
    } else if is_shapiro_wilk {
        vec![MethodOptionDescriptor {
            key: "na_action".to_owned(),
            kind: MethodOptionKind::String,
            default: MethodOptionValue::String("fail".to_owned()),
            advanced: false,
            label_id: "Penanganan nilai hilang".to_owned(),
            label_en: "Missing-value action".to_owned(),
        }]
    } else if is_explore {
        vec![MethodOptionDescriptor {
            key: "histogram_bins".to_owned(),
            kind: MethodOptionKind::Integer,
            default: MethodOptionValue::Integer(8),
            advanced: false,
            label_id: "Jumlah bin histogram".to_owned(),
            label_en: "Histogram bins".to_owned(),
        }]
    } else if is_ols {
        vec![MethodOptionDescriptor {
            key: "include_intercept".to_owned(),
            kind: MethodOptionKind::Boolean,
            default: MethodOptionValue::Boolean(true),
            advanced: false,
            label_id: "Sertakan intersep".to_owned(),
            label_en: "Include intercept".to_owned(),
        }]
    } else {
        Vec::new()
    };

    MethodDescriptor {
        id: method_id.to_owned(),
        tier: tier.to_owned(),
        family: family.to_owned(),
        title_id,
        title_en,
        description_id,
        description_en,
        status: if implemented {
            MethodStatus::Implemented
        } else {
            MethodStatus::Planned
        },
        profiles_supported: if implemented {
            vec![CompatibilityProfile::Neutral]
        } else {
            Vec::new()
        },
        slots,
        options,
        references: if is_descriptives {
            vec![MethodReferenceDescriptor {
                id: "joanes-gill-1998".to_owned(),
                citation_text: "Joanes, D. N., & Gill, C. A. (1998). Comparing measures of sample skewness and kurtosis. Journal of the Royal Statistical Society: Series D (The Statistician), 47(1), 183–189.".to_owned(),
                doi: None,
                url: None,
                why_id: "Dasar pilihan koreksi bias untuk skewness dan kurtosis sampel.".to_owned(),
                why_en: "Basis for the bias corrections used for sample skewness and kurtosis.".to_owned(),
                verified: false,
            }]
        } else if is_crosstabs {
            vec![
                MethodReferenceDescriptor {
                    id: "cochran-1954".to_owned(),
                    citation_text: "Cochran, W. G. (1954). Some methods for strengthening the common chi-square tests. Biometrics, 10(4), 417–451.".to_owned(),
                    doi: None,
                    url: None,
                    why_id: "Rujukan konvensi dan batas pendekatan uji chi-kuadrat pada tabel kontingensi.".to_owned(),
                    why_en: "Reference for chi-square test conventions and approximation limits in contingency tables.".to_owned(),
                    verified: false,
                },
                MethodReferenceDescriptor {
                    id: "goodman-kruskal-1954".to_owned(),
                    citation_text: "Goodman, L. A., & Kruskal, W. H. (1954). Measures of association for cross classifications. Journal of the American Statistical Association, 49(268), 732–764.".to_owned(),
                    doi: None,
                    url: None,
                    why_id: "Rujukan ukuran asosiasi untuk klasifikasi silang.".to_owned(),
                    why_en: "Reference for association measures in cross-classifications.".to_owned(),
                    verified: false,
                },
                MethodReferenceDescriptor {
                    id: "fisher-1935".to_owned(),
                    citation_text: "Fisher, R. A. (1935). The logic of inductive inference. Journal of the Royal Statistical Society, 98(1), 39–82.".to_owned(),
                    doi: None,
                    url: None,
                    why_id: "Rujukan inferensi eksak bersyarat untuk tabel 2x2.".to_owned(),
                    why_en: "Reference for conditional exact inference in 2x2 tables.".to_owned(),
                    verified: false,
                },
            ]
        } else if is_shapiro_wilk {
            vec![
                MethodReferenceDescriptor {
                    id: "shapiro-wilk-1965".to_owned(),
                    citation_text: "Shapiro, S. S., & Wilk, M. B. (1965). An analysis of variance test for normality (complete samples). Biometrika, 52(3/4), 591–611.".to_owned(),
                    doi: None,
                    url: None,
                    why_id: "Rujukan asli statistik Shapiro-Wilk untuk menguji normalitas sampel lengkap.".to_owned(),
                    why_en: "Original reference for the Shapiro-Wilk statistic for testing normality in complete samples.".to_owned(),
                    verified: false,
                },
                MethodReferenceDescriptor {
                    id: "royston-1995".to_owned(),
                    citation_text: "Royston, P. (1995). Remark AS R94: A remark on Algorithm AS 181: The W-test for normality. Applied Statistics, 44(4), 547–551.".to_owned(),
                    doi: None,
                    url: None,
                    why_id: "Rujukan koefisien dan pendekatan p-value finite-sample yang digunakan.".to_owned(),
                    why_en: "Reference for the coefficient and finite-sample p-value approximations used.".to_owned(),
                    verified: false,
                },
            ]
        } else if is_explore {
            vec![MethodReferenceDescriptor {
                id: "wilk-gnanadesikan-1968".to_owned(),
                citation_text: "Wilk, M. B., & Gnanadesikan, R. (1968). Probability plotting methods for the analysis of data. Biometrika, 55(1), 1–17.".to_owned(),
                doi: None,
                url: None,
                why_id: "Dasar penggunaan plot probabilitas normal untuk diagnostik distribusi.".to_owned(),
                why_en: "Basis for normal probability plots as distribution diagnostics.".to_owned(),
                verified: false,
            }]
        } else if is_levene {
            vec![
                MethodReferenceDescriptor {
                    id: "levene-1960".to_owned(),
                    citation_text: "Levene, H. (1960). Robust tests for equality of variances. In I. Olkin et al. (Eds.), Contributions to Probability and Statistics (pp. 278–292). Stanford University Press.".to_owned(),
                    doi: None,
                    url: None,
                    why_id: "Rujukan uji Levene untuk kesamaan varians.".to_owned(),
                    why_en: "Original reference for Levene's test of equal variances.".to_owned(),
                    verified: false,
                },
                MethodReferenceDescriptor {
                    id: "brown-forsythe-1974".to_owned(),
                    citation_text: "Brown, M. B., & Forsythe, A. B. (1974). Robust tests for the equality of variances. Journal of the American Statistical Association, 69(346), 364–367.".to_owned(),
                    doi: None,
                    url: None,
                    why_id: "Rujukan varian Brown–Forsythe yang berpusat pada median kelompok.".to_owned(),
                    why_en: "Reference for the median-centered Brown–Forsythe variant.".to_owned(),
                    verified: false,
                },
            ]
        } else if is_ttest_independent {
            vec![MethodReferenceDescriptor {
                id: "welch-1947".to_owned(),
                citation_text: "Welch, B. L. (1947). The generalization of Student's problem when several different population variances are involved. Biometrika, 34(1/2), 28–35.".to_owned(),
                doi: None,
                url: None,
                why_id: "Rujukan pendekatan Welch untuk membandingkan rerata dengan varians populasi berbeda.".to_owned(),
                why_en: "Reference for Welch's unequal-variance two-sample t-test.".to_owned(),
                verified: false,
            }]
        } else if is_anova_twoway {
            vec![MethodReferenceDescriptor {
                id: "fisher-1935-design-experiments".to_owned(),
                citation_text: "Fisher, R. A. (1935). The Design of Experiments. Oliver and Boyd."
                    .to_owned(),
                doi: None,
                url: None,
                why_id: "Rujukan desain faktorial dan analisis efek utama serta interaksi."
                    .to_owned(),
                why_en:
                    "Reference for factorial designs and analysis of main and interaction effects."
                        .to_owned(),
                verified: false,
            }]
        } else if is_anova_oneway {
            vec![MethodReferenceDescriptor {
                id: "fisher-1925-anova".to_owned(),
                citation_text: "Fisher, R. A. (1925). Statistical Methods for Research Workers. Oliver and Boyd.".to_owned(),
                doi: None,
                url: None,
                why_id: "Rujukan metode analisis varians untuk membandingkan rerata kelompok.".to_owned(),
                why_en: "Reference for analysis of variance as a method for comparing group means.".to_owned(),
                verified: false,
            }]
        } else if is_wilcoxon {
            vec![MethodReferenceDescriptor {
                id: "wilcoxon-1945".to_owned(),
                citation_text: "Wilcoxon, F. (1945). Individual comparisons by ranking methods. Biometrics Bulletin, 1(6), 80–83.".to_owned(),
                doi: None,
                url: None,
                why_id: "Rujukan uji signed-rank untuk perbedaan berpasangan.".to_owned(),
                why_en: "Reference for the signed-rank test for paired differences.".to_owned(),
                verified: false,
            }]
        } else if is_mann_whitney {
            vec![MethodReferenceDescriptor {
                id: "mann-whitney-1947".to_owned(),
                citation_text: "Mann, H. B., & Whitney, D. R. (1947). On a test of whether one of two random variables is stochastically larger than the other. The Annals of Mathematical Statistics, 18(1), 50–60.".to_owned(),
                doi: None,
                url: None,
                why_id: "Rujukan uji jumlah peringkat untuk dua sampel independen.".to_owned(),
                why_en: "Reference for the rank-sum test comparing two independent samples.".to_owned(),
                verified: false,
            }]
        } else if is_cronbach_alpha {
            vec![MethodReferenceDescriptor {
                id: "cronbach-1951".to_owned(),
                citation_text: "Cronbach, L. J. (1951). Coefficient alpha and the internal structure of tests. Psychometrika, 16, 297–334.".to_owned(),
                doi: None,
                url: None,
                why_id: "Rujukan definisi alfa sebagai ukuran konsistensi internal item.".to_owned(),
                why_en: "Reference for coefficient alpha as a measure of internal consistency.".to_owned(),
                verified: false,
            }]
        } else if is_partial_corr {
            vec![MethodReferenceDescriptor {
                id: "partial-correlation-2003".to_owned(),
                citation_text: "Cohen, J., Cohen, P., West, S. G., & Aiken, L. S. (2003). Applied Multiple Regression/Correlation Analysis for the Behavioral Sciences (3rd ed.). Lawrence Erlbaum Associates.".to_owned(),
                doi: None,
                url: None,
                why_id: "Rujukan regresi dan korelasi parsial dengan variabel kontrol.".to_owned(),
                why_en: "Reference for regression and partial correlation controlling for covariates.".to_owned(),
                verified: false,
            }]
        } else if is_kendall {
            vec![MethodReferenceDescriptor {
                id: "kendall-1938".to_owned(),
                citation_text: "Kendall, M. G. (1938). A new measure of rank correlation. Biometrika, 30(1/2), 81–93.".to_owned(),
                doi: None,
                url: None,
                why_id: "Rujukan dasar korelasi peringkat Kendall dan koreksi ties tau-b.".to_owned(),
                why_en: "Reference for Kendall rank correlation and the tau-b tie correction.".to_owned(),
                verified: false,
            }]
        } else if is_spearman {
            vec![MethodReferenceDescriptor {
                id: "spearman-1904".to_owned(),
                citation_text: "Spearman, C. (1904). The proof and measurement of association between two things. The American Journal of Psychology, 15(1), 72–101.".to_owned(),
                doi: None,
                url: None,
                why_id: "Rujukan ukuran asosiasi berbasis peringkat Spearman.".to_owned(),
                why_en: "Reference for Spearman's rank-based measure of association.".to_owned(),
                verified: false,
            }]
        } else if is_pearson {
            vec![MethodReferenceDescriptor {
                id: "pearson-1895".to_owned(),
                citation_text: "Pearson, K. (1895). Note on regression and inheritance in the case of two parents. Proceedings of the Royal Society of London, 58, 240–242.".to_owned(),
                doi: None,
                url: None,
                why_id: "Rujukan historis untuk koefisien korelasi produk-momen Pearson.".to_owned(),
                why_en: "Historical reference for the Pearson product-moment correlation coefficient.".to_owned(),
                verified: false,
            }]
        } else if is_ttest_paired {
            vec![MethodReferenceDescriptor {
                id: "student-1908-paired".to_owned(),
                citation_text: "Student. (1908). The probable error of a mean. Biometrika, 6(1), 1–25.".to_owned(),
                doi: None,
                url: None,
                why_id: "Uji berpasangan direduksi menjadi uji t satu sampel pada selisih setiap pasangan.".to_owned(),
                why_en: "The paired test reduces to a one-sample t-test on within-pair differences.".to_owned(),
                verified: false,
            }]
        } else if is_ttest_one_sample {
            vec![MethodReferenceDescriptor {
                id: "student-1908".to_owned(),
                citation_text:
                    "Student. (1908). The probable error of a mean. Biometrika, 6(1), 1–25."
                        .to_owned(),
                doi: None,
                url: None,
                why_id: "Rujukan distribusi t untuk inferensi rerata sampel kecil.".to_owned(),
                why_en:
                    "Reference for the Student t distribution used in small-sample mean inference."
                        .to_owned(),
                verified: false,
            }]
        } else if is_bartlett {
            vec![MethodReferenceDescriptor {
                id: "bartlett-1937".to_owned(),
                citation_text: "Bartlett, M. S. (1937). Properties of sufficiency and statistical tests. Proceedings of the Royal Society of London. Series A, 160(901), 268–282.".to_owned(),
                doi: None,
                url: None,
                why_id: "Rujukan statistik uji Bartlett dan koreksi sampel kecil.".to_owned(),
                why_en: "Reference for Bartlett's statistic and its small-sample correction.".to_owned(),
                verified: false,
            }]
        } else {
            Vec::new()
        },
        supports_canvas: false,
    }
}

fn numeric_slot(key: &str, label_id: &str, label_en: &str, min: usize, max: usize) -> MethodSlot {
    MethodSlot {
        key: key.to_owned(),
        label_id: label_id.to_owned(),
        label_en: label_en.to_owned(),
        measures: vec![Measure::Scale],
        data_types: vec![DataType::F64, DataType::I64],
        min,
        max,
        required: true,
    }
}

fn categorical_slot(key: &str, label_id: &str, label_en: &str) -> MethodSlot {
    MethodSlot {
        key: key.to_owned(),
        label_id: label_id.to_owned(),
        label_en: label_en.to_owned(),
        measures: vec![Measure::Nominal, Measure::Ordinal],
        data_types: vec![
            DataType::F64,
            DataType::I64,
            DataType::Str,
            DataType::Bool,
            DataType::Date,
            DataType::DateTime,
        ],
        min: 1,
        max: 1,
        required: true,
    }
}

fn humanize(value: &str) -> String {
    value
        .split('_')
        .filter(|part| !part.is_empty())
        .map(|part| {
            let mut characters = part.chars();
            match characters.next() {
                Some(first) => first.to_uppercase().chain(characters).collect::<String>(),
                None => String::new(),
            }
        })
        .collect::<Vec<_>>()
        .join(" ")
}

#[cfg(test)]
mod tests {
    use super::{
        method_catalog, method_descriptor, method_ids, MethodStatus, ANOVA_ONEWAY_ID,
        ANOVA_TWOWAY_ID, BARTLETT_ID, CRONBACH_ALPHA_ID, CROSSTABS_ASSOCIATION_ID,
        DESCRIPTIVES_EXPLORE_ID, KENDALL_ID, LEVENE_ID, MANN_WHITNEY_ID, OLS_ID, PARTIAL_CORR_ID,
        PEARSON_ID, SHAPIRO_WILK_ID, SPEARMAN_ID, TTEST_INDEPENDENT_ID, TTEST_ONE_SAMPLE_ID,
        TTEST_PAIRED_ID, WILCOXON_ID,
    };

    #[test]
    fn catalog_contains_all_canonical_v1_ids_once() {
        let catalog = method_catalog();
        assert_eq!(catalog.len(), 121);
        assert_eq!(method_ids().len(), 121);
        for (descriptor, expected_id) in catalog.iter().zip(method_ids()) {
            assert_eq!(descriptor.id, *expected_id);
        }
        let mut unique = method_ids().to_vec();
        unique.sort_unstable();
        unique.dedup();
        assert_eq!(unique.len(), method_ids().len());
    }

    #[test]
    fn planned_methods_never_claim_profile_support() {
        for descriptor in method_catalog() {
            if descriptor.status == MethodStatus::Planned {
                assert!(descriptor.profiles_supported.is_empty());
            }
        }
    }

    #[test]
    fn explore_catalog_descriptor_advertises_implemented_numeric_diagnostics() {
        let descriptor = method_descriptor(DESCRIPTIVES_EXPLORE_ID).unwrap();
        assert_eq!(descriptor.status, MethodStatus::Implemented);
        assert_eq!(descriptor.slots.len(), 1);
        assert_eq!(descriptor.slots[0].key, "variables");
        assert_eq!(
            descriptor.profiles_supported,
            vec![super::CompatibilityProfile::Neutral]
        );
        assert_eq!(descriptor.options.len(), 1);
        assert_eq!(descriptor.options[0].key, "histogram_bins");
        assert_eq!(
            descriptor.options[0].default,
            super::MethodOptionValue::Integer(8)
        );
        assert_eq!(descriptor.references.len(), 1);
        assert!(descriptor
            .references
            .iter()
            .all(|reference| !reference.verified));
    }

    #[test]
    fn crosstabs_catalog_descriptor_exposes_two_categorical_roles() {
        let descriptor = method_descriptor(CROSSTABS_ASSOCIATION_ID).unwrap();
        assert_eq!(descriptor.status, MethodStatus::Implemented);
        assert_eq!(descriptor.slots.len(), 2);
        assert_eq!(descriptor.slots[0].key, "rows");
        assert_eq!(descriptor.slots[1].key, "columns");
        assert!(descriptor
            .slots
            .iter()
            .all(|slot| slot.measures == vec![super::Measure::Nominal, super::Measure::Ordinal]));
        assert_eq!(descriptor.references.len(), 3);
        assert!(descriptor
            .references
            .iter()
            .all(|reference| !reference.verified));
    }

    #[test]
    fn shapiro_wilk_catalog_descriptor_matches_supported_roles_and_missing_policy() {
        let descriptor = method_descriptor(SHAPIRO_WILK_ID).unwrap();
        assert_eq!(descriptor.status, MethodStatus::Implemented);
        assert_eq!(descriptor.slots.len(), 1);
        assert_eq!(descriptor.slots[0].key, "variables");
        assert_eq!(descriptor.slots[0].min, 1);
        assert_eq!(descriptor.slots[0].max, 64);
        assert_eq!(descriptor.options.len(), 1);
        assert_eq!(descriptor.options[0].key, "na_action");
        assert_eq!(
            descriptor.options[0].default,
            super::MethodOptionValue::String("fail".into())
        );
        assert_eq!(descriptor.references.len(), 2);
    }

    #[test]
    fn ols_catalog_descriptor_matches_the_implemented_output() {
        let descriptor = method_descriptor(OLS_ID).unwrap();
        assert_eq!(descriptor.status, MethodStatus::Implemented);
        assert_eq!(descriptor.options.len(), 1);
        assert_eq!(descriptor.options[0].key, "include_intercept");
        assert!(descriptor
            .description_en
            .contains("classical coefficient standard errors"));
        assert!(descriptor.description_en.contains(
            "p-values, confidence intervals, and robust covariance are not yet available"
        ));
        assert!(descriptor
            .description_id
            .contains("galat baku klasik koefisien"));
        assert!(descriptor
            .description_id
            .contains("nilai-p, interval kepercayaan, dan kovarians robust belum tersedia"));
    }
    #[test]
    fn levene_catalog_descriptor_matches_supported_roles_and_options() {
        let descriptor = method_descriptor(LEVENE_ID).unwrap();
        assert_eq!(descriptor.status, MethodStatus::Implemented);
        assert_eq!(descriptor.slots.len(), 2);
        assert_eq!(descriptor.slots[0].key, "variables");
        assert_eq!(descriptor.slots[1].key, "groups");
        assert_eq!(descriptor.options.len(), 2);
        assert_eq!(descriptor.options[0].key, "center");
        assert_eq!(descriptor.options[1].key, "na_action");
        assert_eq!(descriptor.references.len(), 2);
    }
    #[test]
    fn bartlett_catalog_descriptor_matches_numeric_group_roles() {
        let descriptor = method_descriptor(BARTLETT_ID).unwrap();
        assert_eq!(descriptor.status, MethodStatus::Implemented);
        assert_eq!(descriptor.slots.len(), 2);
        assert_eq!(descriptor.slots[0].key, "dependent");
        assert_eq!(descriptor.slots[1].key, "group");
        assert_eq!(descriptor.options.len(), 1);
        assert_eq!(descriptor.options[0].key, "na_action");
        assert_eq!(descriptor.references.len(), 1);
    }
    #[test]
    fn one_sample_t_catalog_descriptor_matches_roles_and_inference_options() {
        let descriptor = method_descriptor(TTEST_ONE_SAMPLE_ID).unwrap();
        assert_eq!(descriptor.status, MethodStatus::Implemented);
        assert_eq!(descriptor.slots.len(), 1);
        assert_eq!(descriptor.slots[0].key, "variables");
        assert_eq!(descriptor.options.len(), 4);
        assert_eq!(descriptor.options[0].key, "mu");
        assert_eq!(descriptor.options[1].key, "alternative");
        assert_eq!(descriptor.options[2].key, "confidence");
        assert_eq!(descriptor.options[3].key, "na_action");
        assert_eq!(descriptor.references.len(), 1);
    }

    #[test]
    fn independent_t_catalog_descriptor_exposes_two_numeric_samples() {
        let descriptor = method_descriptor(TTEST_INDEPENDENT_ID).unwrap();
        assert_eq!(descriptor.status, MethodStatus::Implemented);
        assert_eq!(descriptor.slots.len(), 2);
        assert_eq!(descriptor.slots[0].key, "group_a");
        assert_eq!(descriptor.slots[1].key, "group_b");
        assert_eq!(descriptor.options.len(), 4);
        assert_eq!(descriptor.options[0].key, "var_equal");
        assert_eq!(descriptor.options[1].key, "alternative");
        assert_eq!(descriptor.options[2].key, "confidence");
        assert_eq!(descriptor.options[3].key, "na_action");
        assert_eq!(descriptor.references.len(), 1);
    }

    #[test]
    fn paired_t_catalog_descriptor_exposes_two_numeric_measurements() {
        let descriptor = method_descriptor(TTEST_PAIRED_ID).unwrap();
        assert_eq!(descriptor.status, MethodStatus::Implemented);
        assert_eq!(descriptor.slots.len(), 2);
        assert_eq!(descriptor.slots[0].key, "first");
        assert_eq!(descriptor.slots[1].key, "second");
        assert_eq!(descriptor.options.len(), 3);
        assert_eq!(descriptor.options[0].key, "alternative");
        assert_eq!(descriptor.options[1].key, "confidence");
        assert_eq!(descriptor.options[2].key, "na_action");
        assert_eq!(descriptor.references.len(), 1);
    }

    #[test]
    fn one_way_anova_catalog_descriptor_exposes_response_and_group_roles() {
        let descriptor = method_descriptor(ANOVA_ONEWAY_ID).unwrap();
        assert_eq!(descriptor.status, MethodStatus::Implemented);
        assert_eq!(descriptor.slots.len(), 2);
        assert_eq!(descriptor.slots[0].key, "dependent");
        assert_eq!(descriptor.slots[1].key, "group");
        assert_eq!(descriptor.options.len(), 1);
        assert_eq!(descriptor.options[0].key, "na_action");
        assert_eq!(descriptor.references.len(), 1);
    }

    #[test]
    fn pearson_catalog_descriptor_exposes_two_numeric_variables_and_test_options() {
        let descriptor = method_descriptor(PEARSON_ID).unwrap();
        assert_eq!(descriptor.status, MethodStatus::Implemented);
        assert_eq!(descriptor.slots.len(), 1);
        assert_eq!(descriptor.slots[0].key, "variables");
        assert_eq!(descriptor.slots[0].min, 2);
        assert_eq!(descriptor.slots[0].max, 2);
        assert_eq!(descriptor.options.len(), 3);
        assert_eq!(descriptor.references.len(), 1);
    }

    #[test]
    fn cronbach_alpha_catalog_descriptor_exposes_item_role_and_options() {
        let descriptor = method_descriptor(CRONBACH_ALPHA_ID).unwrap();
        assert_eq!(descriptor.status, MethodStatus::Implemented);
        assert_eq!(descriptor.slots.len(), 1);
        assert_eq!(descriptor.slots[0].key, "items");
        assert_eq!(descriptor.slots[0].min, 2);
        assert_eq!(descriptor.slots[0].max, 64);
        assert_eq!(descriptor.options.len(), 2);
        assert_eq!(descriptor.references.len(), 1);
    }

    #[test]
    fn mann_whitney_catalog_descriptor_exposes_samples_and_rank_options() {
        let descriptor = method_descriptor(MANN_WHITNEY_ID).unwrap();
        assert_eq!(descriptor.status, MethodStatus::Implemented);
        assert_eq!(descriptor.slots.len(), 2);
        assert_eq!(descriptor.slots[0].key, "group_a");
        assert_eq!(descriptor.slots[1].key, "group_b");
        assert_eq!(descriptor.options.len(), 4);
        assert_eq!(descriptor.options[0].key, "exact");
        assert_eq!(descriptor.options[1].key, "continuity");
        assert_eq!(descriptor.options[2].key, "alternative");
        assert_eq!(descriptor.options[3].key, "na_action");
        assert_eq!(descriptor.references.len(), 1);
    }

    #[test]
    fn wilcoxon_catalog_descriptor_exposes_paired_roles_and_rank_options() {
        let descriptor = method_descriptor(WILCOXON_ID).unwrap();
        assert_eq!(descriptor.status, MethodStatus::Implemented);
        assert_eq!(descriptor.slots.len(), 2);
        assert_eq!(descriptor.slots[0].key, "first");
        assert_eq!(descriptor.slots[1].key, "second");
        assert_eq!(descriptor.options.len(), 4);
        assert_eq!(descriptor.options[0].key, "exact");
        assert_eq!(descriptor.options[1].key, "continuity");
        assert_eq!(descriptor.options[2].key, "alternative");
        assert_eq!(descriptor.options[3].key, "na_action");
        assert_eq!(descriptor.references.len(), 1);
    }

    #[test]
    fn partial_correlation_catalog_descriptor_exposes_variables_and_controls() {
        let descriptor = method_descriptor(PARTIAL_CORR_ID).unwrap();
        assert_eq!(descriptor.status, MethodStatus::Implemented);
        assert_eq!(descriptor.slots.len(), 2);
        assert_eq!(descriptor.slots[0].key, "variables");
        assert_eq!(descriptor.slots[1].key, "controls");
        assert_eq!(descriptor.slots[1].min, 1);
        assert_eq!(descriptor.slots[1].max, 64);
        assert_eq!(descriptor.options.len(), 3);
        assert_eq!(descriptor.references.len(), 1);
    }

    #[test]
    fn kendall_catalog_descriptor_exposes_two_variables_and_asymptotic_options() {
        let descriptor = method_descriptor(KENDALL_ID).unwrap();
        assert_eq!(descriptor.status, MethodStatus::Implemented);
        assert_eq!(descriptor.slots.len(), 1);
        assert_eq!(descriptor.slots[0].key, "variables");
        assert_eq!(descriptor.slots[0].min, 2);
        assert_eq!(descriptor.slots[0].max, 2);
        assert_eq!(descriptor.options.len(), 4);
        assert_eq!(descriptor.references.len(), 1);
    }

    #[test]
    fn spearman_catalog_descriptor_exposes_two_variables_and_asymptotic_options() {
        let descriptor = method_descriptor(SPEARMAN_ID).unwrap();
        assert_eq!(descriptor.status, MethodStatus::Implemented);
        assert_eq!(descriptor.slots.len(), 1);
        assert_eq!(descriptor.slots[0].key, "variables");
        assert_eq!(descriptor.slots[0].min, 2);
        assert_eq!(descriptor.slots[0].max, 2);
        assert_eq!(descriptor.options.len(), 4);
        assert_eq!(descriptor.references.len(), 1);
    }

    #[test]
    fn two_way_anova_catalog_descriptor_exposes_response_and_two_factor_roles() {
        let descriptor = method_descriptor(ANOVA_TWOWAY_ID).unwrap();
        assert_eq!(descriptor.status, MethodStatus::Implemented);
        assert_eq!(descriptor.slots.len(), 3);
        assert_eq!(descriptor.slots[0].key, "dependent");
        assert_eq!(descriptor.slots[1].key, "factor_a");
        assert_eq!(descriptor.slots[2].key, "factor_b");
        assert_eq!(descriptor.options.len(), 1);
        assert_eq!(descriptor.options[0].key, "na_action");
        assert_eq!(descriptor.references.len(), 1);
    }
}
