use stat_data::{Column, ColumnData, Dataset};
use stat_engine::{
    run_method, CompatibilityProfile, MethodOptionValue, MethodRequest, ResultBlock,
    DESCRIPTIVES_EXPLORE_ID,
};

use crate::realistic_dgp::{descriptive_values, Scenario};

fn dataset(values: Vec<Option<f64>>) -> Dataset {
    let n = values.len();
    Dataset::new(
        "descriptive-explore-dgp",
        "Deterministic exploratory-descriptives DGP",
        n,
        vec![Column::new("value", ColumnData::F64(values)).unwrap()],
    )
    .unwrap()
}

fn analyze(data: &Dataset) -> stat_engine::MethodResult {
    let mut request = MethodRequest::new(
        DESCRIPTIVES_EXPLORE_ID,
        data.dataset_id(),
        CompatibilityProfile::Neutral,
    );
    request
        .roles
        .insert("variables".to_owned(), vec!["value".to_owned()]);
    request
        .options
        .insert("histogram_bins".to_owned(), MethodOptionValue::Integer(8));
    run_method(data, &request).unwrap()
}

fn assert_asset_matches(generated: &[Option<f64>], asset: &str) {
    let records = asset.lines().skip(1).collect::<Vec<_>>();
    assert_eq!(records.len(), generated.len());
    for (index, (record, expected)) in records.iter().zip(generated).enumerate() {
        match (record.is_empty(), expected) {
            (true, None) => {}
            (false, Some(expected)) => {
                let actual = record.parse::<f64>().unwrap();
                assert!(
                    (actual - expected).abs() <= 1e-12,
                    "DGP mismatch at row {}",
                    index + 1
                );
            }
            _ => panic!(
                "saved exploratory DGP missingness differs at row {}",
                index + 1
            ),
        }
    }
}

#[test]
fn four_seeded_dgps_produce_finite_histograms_and_normal_qq_diagnostics() {
    let scenarios = [
        (
            Scenario::Baseline,
            include_str!("../synthetic_data/descriptives/explore/baseline.csv"),
            1_000,
        ),
        (
            Scenario::Heterogeneous,
            include_str!("../synthetic_data/descriptives/explore/heterogeneous.csv"),
            1_000,
        ),
        (
            Scenario::HeavyTailed,
            include_str!("../synthetic_data/descriptives/explore/heavy_tailed.csv"),
            1_000,
        ),
        (
            Scenario::EdgeMissing,
            include_str!("../synthetic_data/descriptives/explore/edge_missing.csv"),
            18,
        ),
    ];

    for (scenario, asset, expected_n) in scenarios {
        let values = descriptive_values(scenario);
        assert_asset_matches(&values, asset);
        let result = analyze(&dataset(values));
        assert_eq!(result.blocks.len(), 3);
        let ResultBlock::Table(table) = &result.blocks[0] else {
            panic!("explore must return a descriptive table first");
        };
        assert_eq!(table.id, "descriptives.explore");
        let ResultBlock::Chart(histogram) = &result.blocks[1] else {
            panic!("explore must return a histogram second");
        };
        assert_eq!(histogram.chart_kind, "generic");
        assert_eq!(histogram.series.len(), 1);
        assert_eq!(histogram.series[0].x.len(), 8);
        assert_eq!(histogram.series[0].y.len(), 8);
        assert!(histogram.series[0]
            .y
            .iter()
            .all(|count| count.is_finite() && *count >= 0.0));
        let total: f64 = histogram.series[0].y.iter().sum();
        assert!((total - expected_n as f64).abs() < 1e-9);

        let ResultBlock::Chart(qq) = &result.blocks[2] else {
            panic!("explore must return a normal Q-Q plot third");
        };
        assert_eq!(qq.chart_kind, "qq");
        assert_eq!(qq.series.len(), 2);
        assert_eq!(qq.series[0].x.len(), expected_n.min(512));
        assert_eq!(qq.series[0].y.len(), expected_n.min(512));
        assert!(qq
            .series
            .iter()
            .flat_map(|series| series.x.iter().chain(&series.y))
            .all(|v| v.is_finite()));
    }
}

#[test]
fn explore_rejects_invalid_histogram_bin_count() {
    let data = dataset(descriptive_values(Scenario::Baseline));
    let mut request = MethodRequest::new(
        DESCRIPTIVES_EXPLORE_ID,
        data.dataset_id(),
        CompatibilityProfile::Neutral,
    );
    request
        .roles
        .insert("variables".to_owned(), vec!["value".to_owned()]);
    request
        .options
        .insert("histogram_bins".to_owned(), MethodOptionValue::Integer(65));
    assert!(run_method(&data, &request).is_err());
}
