use std::collections::BTreeMap;

use stat_data::{Column, ColumnData, Dataset, Measure};
use stat_engine::{
    run_method, CompatibilityProfile, MethodRequest, ResultBlock, TableCell,
    DESCRIPTIVES_FREQUENCIES_ID,
};

use crate::realistic_dgp::{frequency_values, Scenario};

fn dataset(values: Vec<Option<i64>>, measure: Measure) -> Dataset {
    let n = values.len();
    Dataset::new(
        "frequency-dgp",
        "Deterministic frequency-table DGP",
        n,
        vec![Column::new("category", ColumnData::I64(values))
            .unwrap()
            .with_measure(measure)],
    )
    .unwrap()
}

fn analyze(data: &Dataset) -> stat_engine::MethodResult {
    let mut request = MethodRequest::new(
        DESCRIPTIVES_FREQUENCIES_ID,
        data.dataset_id(),
        CompatibilityProfile::Neutral,
    );
    request
        .roles
        .insert("variables".to_owned(), vec!["category".to_owned()]);
    run_method(data, &request).unwrap()
}

fn assert_asset_matches(generated: &[Option<i64>], asset: &str) {
    let records = asset.lines().skip(1).collect::<Vec<_>>();
    assert_eq!(records.len(), generated.len());
    for (index, (record, expected)) in records.iter().zip(generated).enumerate() {
        match (record.is_empty(), expected) {
            (true, None) => {}
            (false, Some(expected)) => assert_eq!(record.parse::<i64>().unwrap(), *expected),
            _ => panic!(
                "frequency DGP asset missingness differs at row {}",
                index + 1
            ),
        }
    }
}

fn frequency_rows(result: &stat_engine::MethodResult) -> &Vec<Vec<TableCell>> {
    let ResultBlock::Table(table) = &result.blocks[0] else {
        panic!("frequency method must return a table");
    };
    assert_eq!(table.id, "descriptives.frequencies.1");
    assert_eq!(table.columns.len(), 5);
    &table.rows
}

#[test]
fn four_seeded_categorical_dgps_match_counts_percentages_and_missing_totals() {
    let scenarios = [
        (
            Scenario::Baseline,
            include_str!("../synthetic_data/descriptives/frequencies/baseline.csv"),
        ),
        (
            Scenario::Heterogeneous,
            include_str!("../synthetic_data/descriptives/frequencies/heterogeneous.csv"),
        ),
        (
            Scenario::HeavyTailed,
            include_str!("../synthetic_data/descriptives/frequencies/heavy_tailed.csv"),
        ),
        (
            Scenario::EdgeMissing,
            include_str!("../synthetic_data/descriptives/frequencies/edge_missing.csv"),
        ),
    ];

    for (scenario, asset) in scenarios {
        let values = frequency_values(scenario);
        assert_asset_matches(&values, asset);
        let counts = values
            .iter()
            .flatten()
            .fold(BTreeMap::new(), |mut counts, value| {
                *counts.entry(*value).or_insert(0usize) += 1;
                counts
            });
        let missing = values.iter().filter(|value| value.is_none()).count();
        let total_rows = values.len();
        let result = analyze(&dataset(values, Measure::Ordinal));
        let rows = frequency_rows(&result);
        assert_eq!(rows.len(), counts.len() + usize::from(missing > 0));

        let valid_total = values_valid(&counts);
        let mut cumulative = 0usize;
        for (row_index, (category, count)) in counts.iter().enumerate() {
            let row = &rows[row_index];
            assert_eq!(row[0], TableCell::Text(category.to_string()));
            assert_eq!(row[1], TableCell::Integer(*count));
            let TableCell::Number(Some(percent)) = &row[2] else {
                panic!("overall percent must be defined for observed categories");
            };
            let TableCell::Number(Some(valid_percent)) = &row[3] else {
                panic!("valid percent must be defined for observed categories");
            };
            assert!((percent - (*count as f64 / total_rows as f64 * 100.0)).abs() < 1e-9);
            assert!((valid_percent - (*count as f64 / valid_total as f64 * 100.0)).abs() < 1e-9);
            cumulative += count;
            let TableCell::Number(Some(cumulative_percent)) = &row[4] else {
                panic!("ordinal cumulative percent must be defined");
            };
            assert!(valid_percent.is_finite() && (0.0..=100.0).contains(valid_percent));
            assert!(
                (cumulative_percent - cumulative as f64 / valid_total as f64 * 100.0).abs() < 1e-9
            );
        }
        if missing > 0 {
            let row = rows.last().unwrap();
            assert_eq!(row[0], TableCell::Text("Missing (system/user)".to_owned()));
            assert_eq!(row[1], TableCell::Integer(missing));
            let TableCell::Number(Some(missing_percent)) = &row[2] else {
                panic!("missing percent must be reported");
            };
            assert!((*missing_percent - 100.0 * missing as f64 / total_rows as f64).abs() < 1e-9);
            assert_eq!(row[3], TableCell::Number(None));
            assert_eq!(row[4], TableCell::Number(None));
            assert_eq!(result.warnings.len(), 1);
        } else {
            assert!(result.warnings.is_empty());
        }
        assert!(result
            .references
            .iter()
            .all(|reference| !reference.citation_text.is_empty()));
    }
}

fn values_valid(counts: &BTreeMap<i64, usize>) -> usize {
    counts.values().sum()
}

#[test]
fn nominal_measurement_keeps_cumulative_percent_undefined() {
    let data = dataset(frequency_values(Scenario::Baseline), Measure::Nominal);
    let result = analyze(&data);
    let rows = frequency_rows(&result);
    assert!(rows.iter().all(|row| row[4] == TableCell::Number(None)));
}
