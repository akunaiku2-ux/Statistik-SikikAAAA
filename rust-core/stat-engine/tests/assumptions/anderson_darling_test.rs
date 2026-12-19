use stat_data::{Column, ColumnData, Dataset};
use stat_engine::{
    run_method, CompatibilityProfile, MethodRequest, ResultBlock, TableCell, ANDERSON_DARLING_ID,
};

use crate::realistic_dgp::{anderson_darling_values, Scenario};

fn dataset(values: Vec<Option<f64>>) -> Dataset {
    let n = values.len();
    Dataset::new(
        "anderson-darling-dgp",
        "Deterministic Anderson-Darling DGP",
        n,
        vec![Column::new("outcome", ColumnData::F64(values)).unwrap()],
    )
    .unwrap()
}

fn analyze(data: &Dataset) -> stat_engine::MethodResult {
    let mut request = MethodRequest::new(
        ANDERSON_DARLING_ID,
        data.dataset_id(),
        CompatibilityProfile::Neutral,
    );
    request
        .roles
        .insert("variables".to_owned(), vec!["outcome".to_owned()]);
    run_method(data, &request).unwrap()
}

fn assert_asset_matches(values: &[Option<f64>], asset: &str) {
    let records = asset.lines().skip(1).collect::<Vec<_>>();
    assert_eq!(records.len(), values.len());
    for (index, (record, expected)) in records.iter().zip(values).enumerate() {
        let mut fields = record.split(',');
        assert_eq!(fields.next().unwrap().parse::<usize>().unwrap(), index + 1);
        let observed = fields.next().unwrap();
        match (observed.is_empty(), expected) {
            (true, None) => {}
            (false, Some(expected)) => {
                let observed = observed.parse::<f64>().unwrap();
                assert!((observed - expected).abs() < 1e-12);
            }
            _ => panic!(
                "saved DGP row {} does not match deterministic generator",
                index + 1
            ),
        }
    }
}

fn result_cells(result: &stat_engine::MethodResult) -> (usize, usize, f64, f64) {
    let ResultBlock::Table(table) = &result.blocks[0] else {
        panic!("Anderson-Darling must return a result table");
    };
    assert_eq!(table.id, "general.assumptions.anderson_darling");
    let row = &table.rows[0];
    let TableCell::Integer(n) = &row[1] else {
        panic!("N must be an integer");
    };
    let TableCell::Integer(missing) = &row[2] else {
        panic!("missing count must be an integer");
    };
    let TableCell::Number(Some(statistic)) = &row[3] else {
        panic!("A-squared must be finite");
    };
    let TableCell::Number(Some(p_value)) = &row[4] else {
        panic!("p-value must be finite");
    };
    assert!(statistic.is_finite() && *statistic >= 0.0);
    assert!(p_value.is_finite() && (0.0..=1.0).contains(p_value));
    (*n, *missing, *statistic, *p_value)
}

#[test]
fn four_seeded_dgps_validate_normality_calibration_and_edge_handling() {
    let baseline_values = anderson_darling_values(Scenario::Baseline);
    assert_asset_matches(
        &baseline_values,
        include_str!("../synthetic_data/assumptions/anderson_darling/baseline.csv"),
    );
    let baseline = analyze(&dataset(baseline_values));
    let (n, missing, _, baseline_p) = result_cells(&baseline);
    assert_eq!((n, missing), (1_000, 0));
    assert!(baseline_p > 0.001, "baseline p={baseline_p}");

    let skewed_values = anderson_darling_values(Scenario::Heterogeneous);
    assert_asset_matches(
        &skewed_values,
        include_str!("../synthetic_data/assumptions/anderson_darling/skewed_mixture.csv"),
    );
    let skewed_mixture = analyze(&dataset(skewed_values));
    let (_, _, _, skewed_p) = result_cells(&skewed_mixture);
    assert!(skewed_p < 0.05, "skewed-mixture p={skewed_p}");

    let heavy_values = anderson_darling_values(Scenario::HeavyTailed);
    assert_asset_matches(
        &heavy_values,
        include_str!("../synthetic_data/assumptions/anderson_darling/heavy_tailed.csv"),
    );
    let heavy_tailed = analyze(&dataset(heavy_values));
    let (_, _, _, heavy_p) = result_cells(&heavy_tailed);
    assert!(heavy_p < 0.05, "heavy-tail p={heavy_p}");

    let saved_edge = anderson_darling_values(Scenario::EdgeMissing);
    assert_asset_matches(
        &saved_edge,
        include_str!("../synthetic_data/assumptions/anderson_darling/edge_missing.csv"),
    );
    let edge_values = saved_edge.into_iter().take(80).collect();
    let edge = analyze(&dataset(edge_values));
    let (n, missing, statistic, p_value) = result_cells(&edge);
    assert_eq!((n, missing), (72, 8));
    assert!(statistic.is_finite() && p_value.is_finite());
    assert_eq!(edge.warnings.len(), 1);
}

#[test]
fn rejects_constant_small_and_fail_on_missing_samples_without_nonfinite_results() {
    let constant_data = dataset(vec![Some(3.0); 24]);
    let mut constant_request = MethodRequest::new(
        ANDERSON_DARLING_ID,
        constant_data.dataset_id(),
        CompatibilityProfile::Neutral,
    );
    constant_request
        .roles
        .insert("variables".to_owned(), vec!["outcome".to_owned()]);
    assert!(run_method(&constant_data, &constant_request).is_err());
    let mut small = MethodRequest::new(
        ANDERSON_DARLING_ID,
        "small-ad",
        CompatibilityProfile::Neutral,
    );
    small
        .roles
        .insert("variables".to_owned(), vec!["x".to_owned()]);
    let small_data = Dataset::new(
        "small-ad",
        "Small sample",
        7,
        vec![Column::new("x", ColumnData::F64(vec![Some(1.0); 7])).unwrap()],
    )
    .unwrap();
    assert!(run_method(&small_data, &small).is_err());

    let missing_data = dataset(
        vec![Some(0.0); 20]
            .into_iter()
            .enumerate()
            .map(|(i, v)| if i == 4 { None } else { v })
            .collect(),
    );
    let mut fail_request = MethodRequest::new(
        ANDERSON_DARLING_ID,
        missing_data.dataset_id(),
        CompatibilityProfile::Neutral,
    );
    fail_request
        .roles
        .insert("variables".to_owned(), vec!["outcome".to_owned()]);
    fail_request.options.insert(
        "na_action".to_owned(),
        stat_engine::MethodOptionValue::String("fail".to_owned()),
    );
    assert!(run_method(&missing_data, &fail_request).is_err());
}
