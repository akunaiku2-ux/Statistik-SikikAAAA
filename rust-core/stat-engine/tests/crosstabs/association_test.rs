use stat_data::{Column, ColumnData, Dataset, Measure};
use stat_engine::{
    run_method, CompatibilityProfile, MethodRequest, ResultBlock, TableCell,
    CROSSTABS_ASSOCIATION_ID,
};

use crate::realistic_dgp::{association_rows, Scenario};

fn dataset(rows: Vec<(Option<i64>, Option<i64>)>) -> Dataset {
    let n = rows.len();
    let row_values = rows.iter().map(|(row, _)| *row).collect();
    let column_values = rows.iter().map(|(_, column)| *column).collect();
    Dataset::new(
        "crosstabs-association-dgp",
        "Deterministic association DGP",
        n,
        vec![
            Column::new("row_factor", ColumnData::I64(row_values))
                .unwrap()
                .with_measure(Measure::Ordinal),
            Column::new("column_factor", ColumnData::I64(column_values))
                .unwrap()
                .with_measure(Measure::Ordinal),
        ],
    )
    .unwrap()
}

fn analyze(data: &Dataset) -> stat_engine::MethodResult {
    let mut request = MethodRequest::new(
        CROSSTABS_ASSOCIATION_ID,
        data.dataset_id(),
        CompatibilityProfile::Neutral,
    );
    request
        .roles
        .insert("rows".to_owned(), vec!["row_factor".to_owned()]);
    request
        .roles
        .insert("columns".to_owned(), vec!["column_factor".to_owned()]);
    run_method(data, &request).unwrap()
}

fn assert_asset_matches(generated: &[(Option<i64>, Option<i64>)], asset: &str) {
    let records = asset.lines().skip(1).collect::<Vec<_>>();
    assert_eq!(records.len(), generated.len());
    for (index, (record, (expected_row, expected_column))) in
        records.iter().zip(generated).enumerate()
    {
        let mut fields = record.split(',');
        for (field, expected) in [fields.next().unwrap(), fields.next().unwrap()]
            .into_iter()
            .zip([expected_row, expected_column])
        {
            match (field.is_empty(), expected) {
                (true, None) => {}
                (false, Some(expected)) => assert_eq!(field.parse::<i64>().unwrap(), *expected),
                _ => panic!("association DGP asset differs at row {}", index + 1),
            }
        }
    }
}

fn counts_table(result: &stat_engine::MethodResult) -> &stat_engine::TableBlock {
    let ResultBlock::Table(table) = &result.blocks[0] else {
        panic!("cross-tab counts table must be first");
    };
    assert_eq!(table.id, "crosstabs.counts");
    table
}

fn statistics_table(result: &stat_engine::MethodResult) -> &stat_engine::TableBlock {
    let ResultBlock::Table(table) = &result.blocks[2] else {
        panic!("association statistics table must be third");
    };
    assert_eq!(table.id, "crosstabs.association");
    table
}

fn number(cell: &TableCell) -> f64 {
    match cell {
        TableCell::Number(Some(value)) => *value,
        _ => panic!("expected a finite numeric cell, got {cell:?}"),
    }
}

fn statistic_row<'a>(result: &'a stat_engine::MethodResult, label: &str) -> &'a Vec<TableCell> {
    statistics_table(result)
        .rows
        .iter()
        .find(|row| row[0] == TableCell::Text(label.to_owned()))
        .unwrap()
}

fn statistic_value(result: &stat_engine::MethodResult, label: &str) -> f64 {
    number(&statistic_row(result, label)[1])
}

fn statistic_p_value(result: &stat_engine::MethodResult, label: &str) -> f64 {
    number(&statistic_row(result, label)[3])
}

#[test]
fn four_seeded_contingency_dgps_match_cell_truth_and_association_inference() {
    let scenarios = [
        (
            Scenario::Baseline,
            include_str!("../synthetic_data/crosstabs/association/baseline.csv"),
            1_000,
        ),
        (
            Scenario::Heterogeneous,
            include_str!("../synthetic_data/crosstabs/association/heterogeneous.csv"),
            1_000,
        ),
        (
            Scenario::HeavyTailed,
            include_str!("../synthetic_data/crosstabs/association/heavy_tailed.csv"),
            1_000,
        ),
        (
            Scenario::EdgeMissing,
            include_str!("../synthetic_data/crosstabs/association/edge_missing.csv"),
            500,
        ),
    ];

    for (scenario, asset, expected_rows) in scenarios {
        let rows = association_rows(scenario);
        assert_eq!(rows.len(), expected_rows);
        assert_asset_matches(&rows, asset);
        let valid_n = rows
            .iter()
            .filter(|(row, column)| row.is_some() && column.is_some())
            .count();
        let result = analyze(&dataset(rows.clone()));
        assert_eq!(result.blocks.len(), 3);
        let counts = counts_table(&result);
        let category_count = counts.columns.len() - 2;
        let count_total = counts
            .rows
            .last()
            .unwrap()
            .iter()
            .skip(1)
            .take(category_count)
            .map(number)
            .sum::<f64>();
        assert_eq!(count_total, valid_n as f64);
        let mut observed = vec![vec![0.0; category_count]; counts.rows.len() - 1];
        for (row_value, column_value) in &rows {
            if let (Some(row_value), Some(column_value)) = (row_value, column_value) {
                observed[*row_value as usize][*column_value as usize] += 1.0;
            }
        }
        for (row_index, row) in observed.iter().enumerate() {
            for (column_index, expected) in row.iter().enumerate() {
                assert_eq!(number(&counts.rows[row_index][column_index + 1]), *expected);
            }
        }
        let row_totals = observed
            .iter()
            .map(|row| row.iter().sum::<f64>())
            .collect::<Vec<_>>();
        let column_totals = (0..category_count)
            .map(|column| observed.iter().map(|row| row[column]).sum::<f64>())
            .collect::<Vec<_>>();
        let mut expected_pearson = 0.0;
        for (row, values) in observed.iter().enumerate() {
            for (column, value) in values.iter().enumerate() {
                let expected = row_totals[row] * column_totals[column] / valid_n as f64;
                expected_pearson += (value - expected).powi(2) / expected;
            }
        }

        let pearson = statistic_value(&result, "Pearson chi-square");
        assert!((pearson - expected_pearson).abs() < 1e-10);
        let p_value = statistic_p_value(&result, "Pearson chi-square");
        assert!(pearson.is_finite() && pearson >= 0.0);
        assert!((0.0..=1.0).contains(&p_value));
        let fisher_row = statistics_table(&result)
            .rows
            .iter()
            .find(|row| row[0] == TableCell::Text("Fisher exact (two-sided)".to_owned()))
            .unwrap();
        assert_eq!(fisher_row[1], TableCell::Number(None));
        if matches!(scenario, Scenario::Heterogeneous) {
            assert_eq!(fisher_row[3], TableCell::Number(None));
        } else {
            let fisher_p = number(&fisher_row[3]);
            assert!((0.0..=1.0).contains(&fisher_p));
        }
        let gamma = statistic_value(&result, "Goodman-Kruskal gamma");
        let somers = statistic_value(&result, "Somers' D (column | row)");
        assert!(gamma.is_finite() && somers.is_finite());

        match scenario {
            Scenario::Baseline => {
                assert_eq!(valid_n, 1_000);
                assert!(pearson.abs() < 1e-12);
                assert!((p_value - 1.0).abs() < 1e-12);
                assert!(gamma.abs() < 1e-12 && somers.abs() < 1e-12);
            }
            Scenario::Heterogeneous => {
                assert_eq!(valid_n, 1_000);
                assert!(pearson > 100.0 && p_value < 0.05);
                // The U-shaped association is intentionally non-monotonic.
                assert!(gamma.is_finite() && somers.is_finite());
            }
            Scenario::HeavyTailed => {
                assert_eq!(valid_n, 1_000);
                assert!(pearson > 100.0 && p_value < 0.05);
                assert!(gamma > 0.0 && somers > 0.0);
            }
            Scenario::EdgeMissing => {
                assert_eq!(valid_n, 8);
                assert_eq!(result.warnings.len(), 2);
                let warning_codes = result
                    .warnings
                    .iter()
                    .map(|warning| warning.code.as_str())
                    .collect::<Vec<_>>();
                assert!(warning_codes.contains(&"W_LISTWISE_DELETION"));
                assert!(warning_codes.contains(&"W_CHI_SQUARE_EXPECTED_LT5"));
                assert!(pearson.is_finite() && p_value.is_finite());
            }
        }
        assert!(result
            .references
            .iter()
            .all(|reference| !reference.citation_text.is_empty()));
    }
}
