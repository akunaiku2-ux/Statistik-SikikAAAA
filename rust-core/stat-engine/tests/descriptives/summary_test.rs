use stat_data::{Column, ColumnData, Dataset};
use stat_engine::{
    run_method, CompatibilityProfile, MethodRequest, ResultBlock, TableCell,
    DESCRIPTIVES_SUMMARY_ID,
};

use crate::realistic_dgp::{descriptive_values, Scenario};

fn dataset(values: Vec<Option<f64>>) -> Dataset {
    let n = values.len();
    Dataset::new(
        "descriptive-summary-dgp",
        "Deterministic descriptive summary DGP",
        n,
        vec![Column::new("value", ColumnData::F64(values)).unwrap()],
    )
    .unwrap()
}

fn analyze(data: &Dataset) -> stat_engine::MethodResult {
    let mut request = MethodRequest::new(
        DESCRIPTIVES_SUMMARY_ID,
        data.dataset_id(),
        CompatibilityProfile::Neutral,
    );
    request
        .roles
        .insert("variables".to_owned(), vec!["value".to_owned()]);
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
            _ => panic!("saved summary DGP missingness differs at row {}", index + 1),
        }
    }
}

fn read_summary(result: &stat_engine::MethodResult) -> (usize, usize, f64, f64, Option<f64>) {
    let ResultBlock::Table(table) = &result.blocks[0] else {
        panic!("summary must return a table");
    };
    assert_eq!(table.id, "descriptives.summary");
    assert_eq!(table.rows.len(), 1);
    let row = &table.rows[0];
    let TableCell::Integer(n) = &row[1] else {
        panic!("N must be an integer");
    };
    let TableCell::Integer(missing) = &row[2] else {
        panic!("missing count must be an integer");
    };
    let TableCell::Number(Some(mean)) = &row[3] else {
        panic!("mean must be finite");
    };
    let TableCell::Number(Some(sd)) = &row[4] else {
        panic!("sample standard deviation must be finite");
    };
    let skewness = match &row[12] {
        TableCell::Number(value) => *value,
        _ => panic!("skewness must be numeric or undefined"),
    };
    assert!(mean.is_finite() && sd.is_finite() && *sd >= 0.0);
    if let Some(value) = skewness {
        assert!(value.is_finite());
    }
    (*n, *missing, *mean, *sd, skewness)
}

#[test]
fn four_seeded_dgps_validate_summary_statistics_and_missingness() {
    let scenarios = [
        (
            Scenario::Baseline,
            include_str!("../synthetic_data/descriptives/summary/baseline.csv"),
        ),
        (
            Scenario::Heterogeneous,
            include_str!("../synthetic_data/descriptives/summary/heterogeneous.csv"),
        ),
        (
            Scenario::HeavyTailed,
            include_str!("../synthetic_data/descriptives/summary/heavy_tailed.csv"),
        ),
        (
            Scenario::EdgeMissing,
            include_str!("../synthetic_data/descriptives/summary/edge_missing.csv"),
        ),
    ];

    for (scenario, asset) in scenarios {
        let values = descriptive_values(scenario);
        assert_asset_matches(&values, asset);
        let result = analyze(&dataset(values));
        let (n, missing, mean, sd, skewness) = read_summary(&result);
        match scenario {
            Scenario::Baseline => {
                assert_eq!((n, missing), (1_000, 0));
                assert!((mean - 2.0).abs() < 0.35, "normal DGP mean={mean}");
                assert!((sd - 3.0).abs() < 0.35, "normal DGP SD={sd}");
            }
            Scenario::Heterogeneous => {
                assert_eq!((n, missing), (1_000, 0));
                assert!(mean > 1.0, "positive lognormal mixture mean={mean}");
                assert!(skewness.unwrap() > 1.0, "mixture skewness={skewness:?}");
            }
            Scenario::HeavyTailed => {
                assert_eq!((n, missing), (1_000, 0));
                assert!(mean.abs() < 0.35, "Student-t mean={mean}");
                assert!(sd > 1.4, "Student-t sample SD={sd}");
            }
            Scenario::EdgeMissing => {
                assert_eq!((n, missing), (18, 482));
                assert!(
                    skewness.is_some_and(|value| value.abs() < 1e-12),
                    "symmetric finite support should have zero skewness: {skewness:?}"
                );
                assert!(result.warnings.is_empty());
            }
        }
    }
}
