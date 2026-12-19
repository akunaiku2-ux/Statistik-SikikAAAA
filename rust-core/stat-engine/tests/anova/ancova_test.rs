use stat_data::{Column, ColumnData, Dataset, Measure};
use stat_engine::{
    method_descriptor, run_method, CompatibilityProfile, MethodOptionValue, MethodRequest,
    ResultBlock, TableBlock, TableCell, ANOVA_ANCOVA_ID,
};

use crate::realistic_dgp::{ancova_rows, AncovaRow, Scenario};

fn dataset(rows: &[AncovaRow]) -> Dataset {
    let n = rows.len();
    Dataset::new(
        "ancova-multidgp",
        "Seeded ANCOVA DGP",
        n,
        vec![
            Column::new(
                "group",
                ColumnData::I64(rows.iter().map(|r| Some(r.group)).collect()),
            )
            .unwrap()
            .with_measure(Measure::Nominal),
            Column::new(
                "x",
                ColumnData::F64(rows.iter().map(|r| Some(r.x)).collect()),
            )
            .unwrap()
            .with_measure(Measure::Scale),
            Column::new(
                "duplicate_x",
                ColumnData::F64(rows.iter().map(|r| Some(r.duplicate_x)).collect()),
            )
            .unwrap()
            .with_measure(Measure::Scale),
            Column::new(
                "outcome",
                ColumnData::F64(rows.iter().map(|r| r.outcome).collect()),
            )
            .unwrap()
            .with_measure(Measure::Scale),
        ],
    )
    .unwrap()
}

fn request(data: &Dataset, covariates: &[&str], na_action: &str) -> MethodRequest {
    let mut request = MethodRequest::new(
        ANOVA_ANCOVA_ID,
        data.dataset_id(),
        CompatibilityProfile::Neutral,
    );
    request
        .roles
        .insert("dependent".to_owned(), vec!["outcome".to_owned()]);
    request
        .roles
        .insert("group".to_owned(), vec!["group".to_owned()]);
    request.roles.insert(
        "covariates".to_owned(),
        covariates.iter().map(|name| (*name).to_owned()).collect(),
    );
    request.options.insert(
        "na_action".to_owned(),
        MethodOptionValue::String(na_action.to_owned()),
    );
    request
}

fn table<'a>(result: &'a stat_engine::MethodResult, id: &str) -> &'a TableBlock {
    result
        .blocks
        .iter()
        .find_map(|block| match block {
            ResultBlock::Table(table) if table.id == id => Some(table),
            _ => None,
        })
        .unwrap_or_else(|| panic!("missing table {id}"))
}

fn numeric(table: &TableBlock, row: usize, key: &str) -> f64 {
    let col = table
        .columns
        .iter()
        .position(|column| column.key == key)
        .unwrap();
    match &table.rows[row][col] {
        TableCell::Number(Some(value)) => *value,
        TableCell::Integer(value) => *value as f64,
        other => panic!("{key} is not numeric: {other:?}"),
    }
}

fn assert_saved_matches(generated: &[AncovaRow], csv: &str) {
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
        for (field, value) in [(fields[1], expected.x), (fields[2], expected.duplicate_x)] {
            assert!((field.parse::<f64>().unwrap() - value).abs() < 2e-14);
        }
        match (fields[3].is_empty(), expected.outcome) {
            (true, None) => {}
            (false, Some(value)) => {
                assert!((fields[3].parse::<f64>().unwrap() - value).abs() < 2e-14)
            }
            _ => panic!("saved missingness differs at row {}", index + 1),
        }
    }
}

#[test]
fn four_seeded_dgps_match_saved_truth_and_run_complete_ancova_outputs() {
    let cases = [
        (
            Scenario::Baseline,
            include_str!("../synthetic_data/anova/ancova/baseline.csv"),
        ),
        (
            Scenario::Heterogeneous,
            include_str!("../synthetic_data/anova/ancova/heterogeneous.csv"),
        ),
        (
            Scenario::HeavyTailed,
            include_str!("../synthetic_data/anova/ancova/heavy_tailed.csv"),
        ),
        (
            Scenario::EdgeMissing,
            include_str!("../synthetic_data/anova/ancova/edge_missing.csv"),
        ),
    ];
    for (scenario, asset) in cases {
        let generated = ancova_rows(scenario);
        assert_saved_matches(&generated, asset);
        let data = dataset(&generated);
        let result = run_method(&data, &request(&data, &["x"], "omit")).unwrap();
        if matches!(scenario, Scenario::EdgeMissing) {
            assert_eq!(result.warnings.len(), 1);
            assert!(run_method(&data, &request(&data, &["x"], "fail")).is_err());
        } else {
            assert!(result.warnings.is_empty());
        }
        let effect = table(&result, "anova.ancova.effect");
        let slopes = table(&result, "anova.ancova.slope_homogeneity");
        let coefficients = table(&result, "anova.ancova.coefficients");
        let adjusted = table(&result, "anova.ancova.adjusted_means");
        assert_eq!(effect.rows.len(), 1);
        assert_eq!(slopes.rows.len(), 1);
        assert_eq!(adjusted.rows.len(), 3);
        assert!(coefficients.rows.len() >= 3);
        assert!(result
            .blocks
            .iter()
            .flat_map(|block| match block {
                ResultBlock::Table(table) => table.rows.iter().flatten().collect::<Vec<_>>(),
                _ => Vec::new(),
            })
            .all(|cell| match cell {
                TableCell::Number(Some(value)) => value.is_finite(),
                _ => true,
            }));
        assert!((0.0..=1.0).contains(&numeric(effect, 0, "p_value")));
        assert!((0.0..=1.0).contains(&numeric(slopes, 0, "p_value")));
        if matches!(scenario, Scenario::Baseline) {
            let group_one = coefficients.rows.iter().position(|row| matches!(&row[0], TableCell::Text(label) if label.starts_with("group[1]"))).unwrap();
            assert!((numeric(coefficients, group_one, "estimate") - 1.25).abs() < 0.3);
            assert!(numeric(effect, 0, "p_value") < 0.01);
        }
        if matches!(scenario, Scenario::Heterogeneous) {
            assert!(numeric(slopes, 0, "p_value") < 0.01);
        }
    }
}

#[test]
fn ancova_rejects_exactly_collinear_covariates_and_catalogs_reference_model() {
    let rows = ancova_rows(Scenario::Baseline);
    let data = dataset(&rows);
    assert!(run_method(&data, &request(&data, &["x", "duplicate_x"], "fail")).is_err());
    let descriptor = method_descriptor(ANOVA_ANCOVA_ID).unwrap();
    assert_eq!(descriptor.status, stat_engine::MethodStatus::Implemented);
    assert!(descriptor
        .references
        .iter()
        .any(|reference| reference.id == "cochran-1957-ancova" && reference.verified));
    assert!(descriptor
        .references
        .iter()
        .any(|reference| reference.id == "miller-chapman-2001-ancova" && reference.verified));
}
