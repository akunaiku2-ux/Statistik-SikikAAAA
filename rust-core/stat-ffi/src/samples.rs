//! Small deterministic, synthetic datasets embedded in the native library.
//!
//! The checked-in CSV bytes are the data source of truth. They are decoded by
//! the same strict UTF-8 CSV path as user files, then registered as ordinary
//! session-owned datasets. Quick templates are suggestions only; callers must
//! still validate each request against the loaded dataset.

pub(crate) struct SampleRole {
    pub(crate) key: &'static str,
    pub(crate) columns: &'static [&'static str],
}

pub(crate) struct SampleQuickTemplate {
    pub(crate) template_id: &'static str,
    pub(crate) method_id: &'static str,
    pub(crate) profile: &'static str,
    pub(crate) roles: &'static [SampleRole],
    pub(crate) include_intercept: Option<bool>,
}

pub(crate) struct EmbeddedSampleDataset {
    pub(crate) id: &'static str,
    pub(crate) dataset_name: &'static str,
    pub(crate) title_id: &'static str,
    pub(crate) title_en: &'static str,
    pub(crate) description_id: &'static str,
    pub(crate) description_en: &'static str,
    pub(crate) suitable_for: &'static [&'static str],
    pub(crate) data: &'static [u8],
    pub(crate) quick_templates: &'static [SampleQuickTemplate],
}

const SUMMARY_METHOD: &str = "general.descriptives.summary";
const OLS_METHOD: &str = "general.reg.ols";

const SURVEY_SUMMARY_ROLES: &[SampleRole] = &[SampleRole {
    key: "variables",
    columns: &[
        "service_1",
        "service_2",
        "service_3",
        "trust_1",
        "trust_2",
        "trust_3",
        "loyalty_1",
        "loyalty_2",
        "loyalty_3",
    ],
}];
const PANEL_SUMMARY_ROLES: &[SampleRole] = &[SampleRole {
    key: "variables",
    columns: &["outcome", "treatment"],
}];
const PANEL_OLS_ROLES: &[SampleRole] = &[
    SampleRole {
        key: "dependent",
        columns: &["outcome"],
    },
    SampleRole {
        key: "predictors",
        columns: &["treatment", "year"],
    },
];
const FINANCE_SUMMARY_ROLES: &[SampleRole] = &[SampleRole {
    key: "variables",
    columns: &["market_return", "asset_return", "price"],
}];
const FINANCE_OLS_ROLES: &[SampleRole] = &[
    SampleRole {
        key: "dependent",
        columns: &["asset_return"],
    },
    SampleRole {
        key: "predictors",
        columns: &["market_return"],
    },
];
const CLINICAL_SUMMARY_ROLES: &[SampleRole] = &[SampleRole {
    key: "variables",
    columns: &["baseline", "followup", "time_to_event"],
}];
const CLINICAL_OLS_ROLES: &[SampleRole] = &[
    SampleRole {
        key: "dependent",
        columns: &["followup"],
    },
    SampleRole {
        key: "predictors",
        columns: &["baseline", "treatment"],
    },
];

const SURVEY_TEMPLATES: &[SampleQuickTemplate] = &[SampleQuickTemplate {
    template_id: "sample.survey_likert_pls.summary.v1",
    method_id: SUMMARY_METHOD,
    profile: "neutral",
    roles: SURVEY_SUMMARY_ROLES,
    include_intercept: None,
}];
const PANEL_TEMPLATES: &[SampleQuickTemplate] = &[
    SampleQuickTemplate {
        template_id: "sample.panel_econ_did.summary.v1",
        method_id: SUMMARY_METHOD,
        profile: "neutral",
        roles: PANEL_SUMMARY_ROLES,
        include_intercept: None,
    },
    SampleQuickTemplate {
        template_id: "sample.panel_econ_did.ols.v1",
        method_id: OLS_METHOD,
        profile: "neutral",
        roles: PANEL_OLS_ROLES,
        include_intercept: Some(true),
    },
];
const FINANCE_TEMPLATES: &[SampleQuickTemplate] = &[
    SampleQuickTemplate {
        template_id: "sample.timeseries_finance.summary.v1",
        method_id: SUMMARY_METHOD,
        profile: "neutral",
        roles: FINANCE_SUMMARY_ROLES,
        include_intercept: None,
    },
    SampleQuickTemplate {
        template_id: "sample.timeseries_finance.ols.v1",
        method_id: OLS_METHOD,
        profile: "neutral",
        roles: FINANCE_OLS_ROLES,
        include_intercept: Some(true),
    },
];
const CLINICAL_TEMPLATES: &[SampleQuickTemplate] = &[
    SampleQuickTemplate {
        template_id: "sample.clinical_experiment.summary.v1",
        method_id: SUMMARY_METHOD,
        profile: "neutral",
        roles: CLINICAL_SUMMARY_ROLES,
        include_intercept: None,
    },
    SampleQuickTemplate {
        template_id: "sample.clinical_experiment.ols.v1",
        method_id: OLS_METHOD,
        profile: "neutral",
        roles: CLINICAL_OLS_ROLES,
        include_intercept: Some(true),
    },
];

pub(crate) const SAMPLE_DATASETS: &[EmbeddedSampleDataset] = &[
    EmbeddedSampleDataset {
        id: "sample.survey_likert_pls",
        dataset_name: "Synthetic Likert survey",
        title_id: "Survei Likert sintetis",
        title_en: "Synthetic Likert survey",
        description_id: concat!(
            "32 respon sintetis dengan sembilan indikator Likert untuk latihan konstruk ",
            "layanan, kepercayaan, dan loyalitas."
        ),
        description_en: concat!(
            "32 synthetic responses with nine Likert indicators for ",
            "service, trust, and loyalty constructs."
        ),
        suitable_for: &[
            SUMMARY_METHOD,
            "sem.pls.pls_sem",
            "sem.pls.plsc",
            "sem.eval.htmt",
        ],
        data: include_bytes!("../assets/samples/survey_likert_pls.csv"),
        quick_templates: SURVEY_TEMPLATES,
    },
    EmbeddedSampleDataset {
        id: "sample.panel_econ_did",
        dataset_name: "Synthetic staggered-treatment panel",
        title_id: "Panel sintetis dengan perlakuan bertahap",
        title_en: "Synthetic staggered-treatment panel",
        description_id: concat!(
            "Panel seimbang delapan unit selama enam tahun, dengan dua kohor adopsi ",
            "perlakuan dan empat unit pembanding."
        ),
        description_en: concat!(
            "A balanced panel of eight units over six years, with two treatment-adoption ",
            "cohorts and four comparison units."
        ),
        suitable_for: &[
            SUMMARY_METHOD,
            OLS_METHOD,
            "econ.panel.pooled_ols",
            "causal.did.callaway_santanna",
            "causal.did.sun_abraham",
        ],
        data: include_bytes!("../assets/samples/panel_econ_did.csv"),
        quick_templates: PANEL_TEMPLATES,
    },
    EmbeddedSampleDataset {
        id: "sample.timeseries_finance",
        dataset_name: "Synthetic clustered-volatility returns",
        title_id: "Imbal hasil keuangan sintetis dengan volatilitas berkelompok",
        title_en: "Synthetic clustered-volatility returns",
        description_id: concat!(
            "36 observasi imbal hasil bulanan sintetis dengan episode volatilitas rendah ",
            "dan tinggi yang berkelompok."
        ),
        description_en: concat!(
            "36 synthetic monthly return observations with clustered low- and ",
            "high-volatility episodes."
        ),
        suitable_for: &[
            SUMMARY_METHOD,
            OLS_METHOD,
            "econ.ts.garch",
            "econ.ts.egarch",
            "econ.ts.gjr_garch",
            "econ.ts.forecast_eval",
        ],
        data: include_bytes!("../assets/samples/timeseries_finance.csv"),
        quick_templates: FINANCE_TEMPLATES,
    },
    EmbeddedSampleDataset {
        id: "sample.clinical_experiment",
        dataset_name: "Synthetic clinical experiment",
        title_id: "Eksperimen klinis sintetis",
        title_en: "Synthetic clinical experiment",
        description_id: concat!(
            "30 peserta sintetis dengan kelompok kontrol/perlakuan, ukuran sebelum-sesudah, ",
            "waktu-ke-kejadian, dan indikator kejadian."
        ),
        description_en: concat!(
            "30 synthetic participants with control/treatment groups, ",
            "baseline/follow-up measures, time-to-event, and event status."
        ),
        suitable_for: &[
            SUMMARY_METHOD,
            OLS_METHOD,
            "general.anova.oneway",
            "general.survival.kaplan_meier",
            "general.survival.cox",
        ],
        data: include_bytes!("../assets/samples/clinical_experiment.csv"),
        quick_templates: CLINICAL_TEMPLATES,
    },
];

pub(crate) fn find_sample_dataset(sample_id: &str) -> Option<&'static EmbeddedSampleDataset> {
    SAMPLE_DATASETS
        .iter()
        .find(|sample| sample.id == sample_id)
}

pub(crate) const QUICK_TEMPLATE_VERSION: u64 = 1;
