use stat_data::{Column, ColumnData, Dataset, Measure};
use stat_engine::{
    run_method, CompatibilityProfile, MethodRequest, ResultBlock, TableCell, BROWN_FORSYTHE_ID,
};

use crate::realistic_dgp::{brown_forsythe_rows, Scenario};

fn dataset(rows: Vec<(i64, Option<f64>)>) -> Dataset {
    let n = rows.len();
    let groups = rows.iter().map(|(group, _)| Some(*group)).collect();
    let values = rows.into_iter().map(|(_, value)| value).collect();
    Dataset::new(
        "brown-forsythe-dgp",
        "Deterministic Brown-Forsythe DGP",
        n,
        vec![
            Column::new("group", ColumnData::I64(groups))
                .unwrap()
                .with_measure(Measure::Nominal),
            Column::new("outcome", ColumnData::F64(values)).unwrap(),
        ],
    )
    .unwrap()
}

fn analyze(data: &Dataset) -> stat_engine::MethodResult {
    let mut request = MethodRequest::new(
        BROWN_FORSYTHE_ID,
        data.dataset_id(),
        CompatibilityProfile::Neutral,
    );
    request
        .roles
        .insert("variables".to_owned(), vec!["outcome".to_owned()]);
    request
        .roles
        .insert("groups".to_owned(), vec!["group".to_owned()]);
    run_method(data, &request).unwrap()
}

fn assert_asset_matches(rows: &[(i64, Option<f64>)], asset: &str) {
    let records = asset.lines().skip(1).collect::<Vec<_>>();
    assert_eq!(records.len(), rows.len());
    for (index, (record, (expected_group, expected_value))) in records.iter().zip(rows).enumerate()
    {
        let mut fields = record.split(',');
        let observed_group = fields.next().unwrap().parse::<i64>().unwrap();
        assert_eq!(
            observed_group,
            *expected_group,
            "group at row {}",
            index + 1
        );
        let observed = fields.next().unwrap();
        match (observed.is_empty(), expected_value) {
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
        panic!("Brown-Forsythe must return a result table");
    };
    assert_eq!(table.id, "assumptions.brown_forsythe");
    assert!(table.title.contains("Brown-Forsythe"));
    assert!(table.notes[0].contains("median"));
    let row = &table.rows[0];
    let TableCell::Number(Some(n)) = &row[2] else {
        panic!("effective N must be finite");
    };
    let TableCell::Integer(missing) = &row[3] else {
        panic!("missing count must be an integer");
    };
    let TableCell::Number(Some(statistic)) = &row[4] else {
        panic!("F statistic must be finite");
    };
    let TableCell::Number(Some(p_value)) = &row[7] else {
        panic!("p-value must be finite");
    };
    assert!(n.is_finite() && *n >= 0.0);
    assert!(statistic.is_finite() && *statistic >= 0.0);
    assert!(p_value.is_finite() && (0.0..=1.0).contains(p_value));
    (*n as usize, *missing, *statistic, *p_value)
}

#[test]
fn four_seeded_dgps_validate_location_robust_variance_inference_and_missing_policy() {
    let baseline_rows = brown_forsythe_rows(Scenario::Baseline);
    assert_asset_matches(
        &baseline_rows,
        include_str!("../synthetic_data/assumptions/brown_forsythe/baseline.csv"),
    );
    let baseline = analyze(&dataset(baseline_rows));
    let (n, missing, _, baseline_p) = result_cells(&baseline);
    assert_eq!((n, missing), (1_200, 0));
    assert!(
        baseline_p > 0.001,
        "equal-variance location-shift p={baseline_p}"
    );

    let unequal_rows = brown_forsythe_rows(Scenario::Heterogeneous);
    assert_asset_matches(
        &unequal_rows,
        include_str!("../synthetic_data/assumptions/brown_forsythe/heterogeneous.csv"),
    );
    let unequal_variances = analyze(&dataset(unequal_rows));
    let (_, _, _, unequal_p) = result_cells(&unequal_variances);
    assert!(unequal_p < 0.05, "unequal-variance p={unequal_p}");

    let heavy_rows = brown_forsythe_rows(Scenario::HeavyTailed);
    assert_asset_matches(
        &heavy_rows,
        include_str!("../synthetic_data/assumptions/brown_forsythe/heavy_tailed.csv"),
    );
    let heavy_tailed = analyze(&dataset(heavy_rows));
    let (_, _, _, heavy_p) = result_cells(&heavy_tailed);
    assert!(heavy_p < 0.05, "heteroskedastic heavy-tail p={heavy_p}");

    let edge_rows = brown_forsythe_rows(Scenario::EdgeMissing);
    assert_asset_matches(
        &edge_rows,
        include_str!("../synthetic_data/assumptions/brown_forsythe/edge_missing.csv"),
    );
    let mut selected = Vec::new();
    let mut group_counts = [0; 3];
    for row in edge_rows {
        let group = row.0 as usize;
        let target = [24, 27, 31][group];
        if group_counts[group] < target {
            selected.push(row);
            group_counts[group] += 1;
        }
    }
    let edge = analyze(&dataset(selected));
    let (n, missing, statistic, p_value) = result_cells(&edge);
    assert_eq!((n, missing), (79, 3));
    assert!(statistic.is_finite() && p_value.is_finite());
    assert_eq!(edge.warnings.len(), 1);
}

#[test]
fn brown_forsythe_respects_na_fail_and_rejects_degenerate_group_designs() {
    let incomplete = dataset(vec![
        (0, Some(1.0)),
        (0, Some(2.0)),
        (0, Some(3.0)),
        (1, Some(1.0)),
        (1, Some(2.0)),
        (1, None),
    ]);
    let mut fail_request = MethodRequest::new(
        BROWN_FORSYTHE_ID,
        incomplete.dataset_id(),
        CompatibilityProfile::Neutral,
    );
    fail_request
        .roles
        .insert("variables".to_owned(), vec!["outcome".to_owned()]);
    fail_request
        .roles
        .insert("groups".to_owned(), vec!["group".to_owned()]);
    fail_request.options.insert(
        "na_action".to_owned(),
        stat_engine::MethodOptionValue::String("fail".to_owned()),
    );
    assert!(run_method(&incomplete, &fail_request).is_err());

    let degenerate = dataset(vec![(0, Some(1.0)), (0, Some(2.0)), (0, Some(3.0))]);
    let mut request = MethodRequest::new(
        BROWN_FORSYTHE_ID,
        degenerate.dataset_id(),
        CompatibilityProfile::Neutral,
    );
    request
        .roles
        .insert("variables".to_owned(), vec!["outcome".to_owned()]);
    request
        .roles
        .insert("groups".to_owned(), vec!["group".to_owned()]);
    assert!(run_method(&degenerate, &request).is_err());
}
