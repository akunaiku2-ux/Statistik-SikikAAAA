use stat_data::{Column, ColumnData, Dataset, Measure};
use stat_engine::{CompatibilityProfile, MethodRequest, ResultBlock, TableBlock, TableCell};

pub fn data(method: &str, scenario: &str) -> Dataset {
    let csv = match (method, scenario) {
        ("tukey", "baseline") => include_str!("../synthetic_data/posthoc/tukey/baseline.csv"),
        ("tukey", "heterogeneous_nonlinear") => {
            include_str!("../synthetic_data/posthoc/tukey/heterogeneous_nonlinear.csv")
        }
        ("tukey", "heavy_tailed_heteroskedastic") => {
            include_str!("../synthetic_data/posthoc/tukey/heavy_tailed_heteroskedastic.csv")
        }
        ("tukey", "edge_missing") => {
            include_str!("../synthetic_data/posthoc/tukey/edge_missing.csv")
        }
        ("bonferroni", "baseline") => {
            include_str!("../synthetic_data/posthoc/bonferroni/baseline.csv")
        }
        ("bonferroni", "heterogeneous_nonlinear") => {
            include_str!("../synthetic_data/posthoc/bonferroni/heterogeneous_nonlinear.csv")
        }
        ("bonferroni", "heavy_tailed_heteroskedastic") => {
            include_str!("../synthetic_data/posthoc/bonferroni/heavy_tailed_heteroskedastic.csv")
        }
        ("bonferroni", "edge_missing") => {
            include_str!("../synthetic_data/posthoc/bonferroni/edge_missing.csv")
        }
        _ => panic!("unknown fixture"),
    };
    let mut groups = Vec::new();
    let mut outcomes = Vec::new();
    for line in csv.lines().skip(1) {
        let mut fields = line.split(',');
        groups.push(Some(fields.next().unwrap().parse::<i64>().unwrap()));
        outcomes.push(fields.next().unwrap().parse::<f64>().ok());
    }
    Dataset::new(
        format!("{method}-{scenario}"),
        format!("{method} {scenario}"),
        groups.len(),
        vec![
            Column::new("group", ColumnData::I64(groups))
                .unwrap()
                .with_measure(Measure::Nominal),
            Column::new("outcome", ColumnData::F64(outcomes))
                .unwrap()
                .with_measure(Measure::Scale),
        ],
    )
    .unwrap()
}

pub fn request(data: &Dataset, method_id: &str) -> MethodRequest {
    let mut req = MethodRequest::new(method_id, data.dataset_id(), CompatibilityProfile::Neutral);
    req.roles
        .insert("dependent".to_owned(), vec!["outcome".to_owned()]);
    req.roles
        .insert("group".to_owned(), vec!["group".to_owned()]);
    req
}

pub fn table(result: &stat_engine::MethodResult) -> &TableBlock {
    result
        .blocks
        .iter()
        .find_map(|block| match block {
            ResultBlock::Table(t) => Some(t),
            _ => None,
        })
        .expect("pairwise table")
}
pub fn number(table: &TableBlock, row: usize, key: &str) -> f64 {
    let index = table.columns.iter().position(|c| c.key == key).unwrap();
    match &table.rows[row][index] {
        TableCell::Number(Some(v)) => *v,
        other => panic!("{key}: {other:?}"),
    }
}
