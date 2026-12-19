use stat_data::{Column, ColumnData, Dataset, Measure};
use stat_engine::{
    method_descriptor, run_method, CompatibilityProfile, MethodOptionValue, MethodRequest,
    ResultBlock, TableBlock, TableCell, ANOVA_MANOVA_ID,
};

use crate::realistic_dgp::{manova_rows, ManovaRow, Scenario};

fn dataset(rows: &[ManovaRow]) -> Dataset {
    Dataset::new(
        "manova-multidgp",
        "Seeded MANOVA DGP",
        rows.len(),
        vec![
            Column::new(
                "group",
                ColumnData::I64(rows.iter().map(|r| Some(r.group)).collect()),
            )
            .unwrap()
            .with_measure(Measure::Nominal),
            Column::new(
                "first",
                ColumnData::F64(rows.iter().map(|r| r.first).collect()),
            )
            .unwrap()
            .with_measure(Measure::Scale),
            Column::new(
                "second",
                ColumnData::F64(rows.iter().map(|r| r.second).collect()),
            )
            .unwrap()
            .with_measure(Measure::Scale),
        ],
    )
    .unwrap()
}

fn request(data: &Dataset, na_action: &str) -> MethodRequest {
    let mut request = MethodRequest::new(
        ANOVA_MANOVA_ID,
        data.dataset_id(),
        CompatibilityProfile::Neutral,
    );
    request.roles.insert(
        "dependents".to_owned(),
        vec!["first".to_owned(), "second".to_owned()],
    );
    request
        .roles
        .insert("group".to_owned(), vec!["group".to_owned()]);
    request.options.insert(
        "na_action".to_owned(),
        MethodOptionValue::String(na_action.to_owned()),
    );
    request
}

fn result_table<'a>(result: &'a stat_engine::MethodResult) -> &'a TableBlock {
    result
        .blocks
        .iter()
        .find_map(|block| match block {
            ResultBlock::Table(table) if table.id == "anova.manova.pillai" => Some(table),
            _ => None,
        })
        .expect("Pillai result table")
}

fn numeric(table: &TableBlock, key: &str) -> f64 {
    let col = table
        .columns
        .iter()
        .position(|column| column.key == key)
        .unwrap();
    match &table.rows[0][col] {
        TableCell::Number(Some(value)) => *value,
        TableCell::Integer(value) => *value as f64,
        other => panic!("{key} is not numeric: {other:?}"),
    }
}

fn assert_saved_matches(generated: &[ManovaRow], csv: &str) {
    let lines: Vec<_> = csv.lines().collect();
    assert_eq!(lines.len(), generated.len() + 1);
    for (index, (line, expected)) in lines.iter().skip(1).zip(generated).enumerate() {
        let fields: Vec<_> = line.split(',').collect();
        assert_eq!(
            fields[0].parse::<i64>().unwrap(),
            expected.group,
            "group row {}",
            index + 1
        );
        for (field, value) in [(fields[1], expected.first), (fields[2], expected.second)] {
            match (field.is_empty(), value) {
                (true, None) => {}
                (false, Some(expected)) => {
                    assert!((field.parse::<f64>().unwrap() - expected).abs() < 2e-14)
                }
                _ => panic!("saved missingness differs at row {}", index + 1),
            }
        }
    }
}

#[test]
fn four_seeded_dgps_match_saved_truth_and_run_one_way_manova() {
    let cases = [
        (
            Scenario::Baseline,
            include_str!("../synthetic_data/anova/manova/baseline.csv"),
        ),
        (
            Scenario::Heterogeneous,
            include_str!("../synthetic_data/anova/manova/heterogeneous.csv"),
        ),
        (
            Scenario::HeavyTailed,
            include_str!("../synthetic_data/anova/manova/heavy_tailed.csv"),
        ),
        (
            Scenario::EdgeMissing,
            include_str!("../synthetic_data/anova/manova/edge_missing.csv"),
        ),
    ];
    for (scenario, asset) in cases {
        let generated = manova_rows(scenario);
        assert_saved_matches(&generated, asset);
        let data = dataset(&generated);
        let result = run_method(&data, &request(&data, "omit")).unwrap();
        if matches!(scenario, Scenario::EdgeMissing) {
            assert_eq!(result.warnings.len(), 1);
            assert!(run_method(&data, &request(&data, "fail")).is_err());
        } else {
            assert!(result.warnings.is_empty());
        }
        let table = result_table(&result);
        assert_eq!(table.rows.len(), 1);
        for key in [
            "pillai_trace",
            "approx_f",
            "df_effect",
            "df_error",
            "p_value",
            "n",
        ] {
            assert!(numeric(table, key).is_finite(), "{scenario:?}: {key}");
        }
        assert!(numeric(table, "pillai_trace") > 0.0);
        assert!((0.0..=1.0).contains(&numeric(table, "p_value")));
        if matches!(scenario, Scenario::Baseline) {
            assert!(numeric(table, "p_value") < 0.001);
        }
    }
}

#[test]
fn manova_rejects_singular_and_too_small_residual_sscp_and_registers_sources() {
    let singular_rows: Vec<_> = (0..90)
        .map(|index| {
            let group = (index % 3) as i64;
            let first = (index as f64 * 0.37).sin() + group as f64;
            ManovaRow {
                group,
                first: Some(first),
                second: Some(2.0 * first),
            }
        })
        .collect();
    let singular = dataset(&singular_rows);
    assert!(run_method(&singular, &request(&singular, "fail")).is_err());

    let small_rows: Vec<_> = (0..5)
        .map(|index| {
            let group = (index % 3) as i64;
            ManovaRow {
                group,
                first: Some(index as f64),
                second: Some((index * index) as f64),
            }
        })
        .collect();
    let small = dataset(&small_rows);
    assert!(run_method(&small, &request(&small, "fail")).is_err());

    let descriptor = method_descriptor(ANOVA_MANOVA_ID).unwrap();
    assert_eq!(descriptor.status, stat_engine::MethodStatus::Implemented);
    assert!(descriptor
        .references
        .iter()
        .any(|reference| reference.id == "pillai-1955-manova" && reference.verified));
    assert!(descriptor
        .references
        .iter()
        .any(|reference| reference.id == "olson-1974-manova-robustness" && reference.verified));
}
