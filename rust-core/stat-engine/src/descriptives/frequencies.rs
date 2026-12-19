use std::cmp::Ordering;
use std::sync::atomic::AtomicBool;

use stat_data::{Column, ColumnData, Dataset, Measure, Value};

use super::super::{
    check_cancelled, dataset_frequency_weights, EngineError, MethodRequest, ResultBlock,
    ResultWarning, TableBlock, TableCell, TableColumn,
};

const MAX_FREQUENCY_VARIABLES: usize = 64;

/// Computes a separate one-way frequency table for each requested variable.
pub(crate) fn run_frequencies(
    dataset: &Dataset,
    request: &MethodRequest,
    cancelled: Option<&AtomicBool>,
) -> Result<(Vec<ResultBlock>, Vec<ResultWarning>), EngineError> {
    check_cancelled(cancelled)?;
    let variables = request.roles.get("variables").ok_or_else(|| {
        EngineError::InvalidRequest("required role variables is missing".to_owned())
    })?;
    if variables.is_empty() || variables.len() > MAX_FREQUENCY_VARIABLES {
        return Err(EngineError::InvalidRequest(format!(
            "frequencies requires between 1 and {MAX_FREQUENCY_VARIABLES} variables"
        )));
    }

    let weights = dataset_frequency_weights(dataset, cancelled)?;
    let mut blocks = Vec::new();
    blocks
        .try_reserve_exact(variables.len())
        .map_err(|_| EngineError::AllocationFailed)?;
    let mut warnings = Vec::new();

    for (variable_index, name) in variables.iter().enumerate() {
        check_cancelled(cancelled)?;
        let column = dataset
            .column(name)
            .ok_or_else(|| EngineError::ColumnNotFound(name.clone()))?;
        let (table, missing) = build_frequency_table(column, weights.as_deref(), cancelled)?;
        if missing > 0 {
            warnings.push(ResultWarning {
                code: "W_MISSING_OMITTED".to_owned(),
                message_id: format!("{missing} kasus hilang pada {name} dicatat terpisah."),
                message_en: format!("{missing} missing cases in {name} are reported separately."),
            });
        }
        blocks.push(ResultBlock::Table(TableBlock {
            id: format!("descriptives.frequencies.{}", variable_index + 1),
            title: format!("Frequency distribution: {name}"),
            columns: table.columns,
            rows: table.rows,
            notes: table.notes,
        }));
    }
    check_cancelled(cancelled)?;
    Ok((blocks, warnings))
}

fn build_frequency_table(
    column: &Column,
    weights: Option<&[Option<u64>]>,
    cancelled: Option<&AtomicBool>,
) -> Result<(FrequencyTable, u64), EngineError> {
    let mut observed = Vec::<(Value, u64)>::new();
    observed
        .try_reserve_exact(column.data().len())
        .map_err(|_| EngineError::AllocationFailed)?;
    let mut missing = 0_u64;
    let mut valid_total = 0_u64;
    let mut denominator = 0_u64;

    for row in 0..column.data().len() {
        if row & 1023 == 0 {
            check_cancelled(cancelled)?;
        }
        let weight = match weights {
            Some(weights) => match weights.get(row).copied().flatten() {
                Some(weight) => weight,
                None => continue,
            },
            None => 1,
        };
        if weight == 0 {
            continue;
        }
        let value = column_value_at(column, row);
        let is_user_missing = value
            .as_ref()
            .is_some_and(|value| column.user_missing().contains(value));
        if value.is_none() || is_user_missing {
            missing = missing.checked_add(weight).ok_or_else(|| {
                EngineError::InvalidRequest("missing frequency overflow".to_owned())
            })?;
            denominator = denominator.checked_add(weight).ok_or_else(|| {
                EngineError::InvalidRequest("total frequency overflow".to_owned())
            })?;
            continue;
        }
        let Some(value) = value else {
            return Err(EngineError::InvalidRequest(
                "internal frequency value classification failed".to_owned(),
            ));
        };
        valid_total = valid_total
            .checked_add(weight)
            .ok_or_else(|| EngineError::InvalidRequest("valid frequency overflow".to_owned()))?;
        denominator = denominator
            .checked_add(weight)
            .ok_or_else(|| EngineError::InvalidRequest("total frequency overflow".to_owned()))?;
        observed.push((value, weight));
    }

    if denominator == 0 {
        return Err(EngineError::EmptySample);
    }
    sort_values_cancellable(&mut observed, cancelled)?;

    let mut categories = Vec::<(Value, u64)>::new();
    categories
        .try_reserve_exact(observed.len())
        .map_err(|_| EngineError::AllocationFailed)?;
    for (value, weight) in observed {
        if let Some((previous, count)) = categories.last_mut() {
            if *previous == value {
                *count = count.checked_add(weight).ok_or_else(|| {
                    EngineError::InvalidRequest("category frequency overflow".to_owned())
                })?;
                continue;
            }
        }
        categories.push((value, weight));
    }

    let ordered = column.measure() != Measure::Nominal;
    let mut rows = Vec::new();
    rows.try_reserve_exact(
        categories
            .len()
            .saturating_add(if missing > 0 { 1 } else { 0 }),
    )
    .map_err(|_| EngineError::AllocationFailed)?;
    let mut cumulative = 0_u64;
    for (value, frequency) in categories {
        check_cancelled(cancelled)?;
        cumulative = cumulative.checked_add(frequency).ok_or_else(|| {
            EngineError::InvalidRequest("cumulative frequency overflow".to_owned())
        })?;
        rows.push(vec![
            TableCell::Text(display_value(column, &value)),
            TableCell::Integer(count_as_usize(frequency)?),
            TableCell::Number(Some(percentage(frequency, denominator))),
            TableCell::Number((valid_total > 0).then(|| percentage(frequency, valid_total))),
            TableCell::Number(
                (ordered && valid_total > 0).then(|| percentage(cumulative, valid_total)),
            ),
        ]);
    }
    if missing > 0 {
        rows.push(vec![
            TableCell::Text("Missing (system/user)".to_owned()),
            TableCell::Integer(count_as_usize(missing)?),
            TableCell::Number(Some(percentage(missing, denominator))),
            TableCell::Number(None),
            TableCell::Number(None),
        ]);
    }

    Ok((
        FrequencyTable {
            columns: vec![
                super::super::table_column("value", "Value", "text", 0),
                super::super::table_column("frequency", "Frequency", "int", 0),
                super::super::table_column("percent", "Percent", "num", 6),
                super::super::table_column("valid_percent", "Valid percent", "num", 6),
                super::super::table_column("cumulative_valid_percent", "Cumulative valid percent", "num", 6),
            ],
            rows,
            notes: vec![
                format!("N valid = {valid_total}; missing = {missing}; denominator for Percent = {denominator}."),
                if ordered {
                    "Cumulative valid percent follows ascending stored values; system- and user-missing cases are excluded.".to_owned()
                } else {
                    "Cumulative valid percent is undefined for nominal measurement and is reported as null.".to_owned()
                },
                "Active integer frequency weights are treated as replicated case counts; survey-design uncertainty is not estimated.".to_owned(),
            ],
        },
        missing,
    ))
}

struct FrequencyTable {
    columns: Vec<TableColumn>,
    rows: Vec<Vec<TableCell>>,
    notes: Vec<String>,
}

fn sort_values_cancellable(
    values: &mut Vec<(Value, u64)>,
    cancelled: Option<&AtomicBool>,
) -> Result<(), EngineError> {
    check_cancelled(cancelled)?;
    let len = values.len();
    if len < 2 {
        return check_cancelled(cancelled);
    }

    let mut source = Vec::new();
    source
        .try_reserve_exact(len)
        .map_err(|_| EngineError::AllocationFailed)?;
    for (index, value) in values.drain(..).enumerate() {
        if index & 1023 == 0 {
            check_cancelled(cancelled)?;
        }
        source.push(Some(value));
    }
    let mut target = Vec::new();
    target
        .try_reserve_exact(len)
        .map_err(|_| EngineError::AllocationFailed)?;
    target.resize_with(len, || None);

    let mut run_width = 1_usize;
    loop {
        let mut start = 0_usize;
        while start < len {
            check_cancelled(cancelled)?;
            let middle = start.saturating_add(run_width).min(len);
            let end = middle.saturating_add(run_width).min(len);
            let mut left = start;
            let mut right = middle;
            let mut output = start;
            while left < middle || right < end {
                if output & 1023 == 0 {
                    check_cancelled(cancelled)?;
                }
                let take_left = right >= end
                    || (left < middle
                        && compare_values(
                            &source[left]
                                .as_ref()
                                .ok_or(EngineError::NonFiniteIntermediate { index: left })?
                                .0,
                            &source[right]
                                .as_ref()
                                .ok_or(EngineError::NonFiniteIntermediate { index: right })?
                                .0,
                        ) != Ordering::Greater);
                let selected = if take_left {
                    let value = source[left]
                        .take()
                        .ok_or(EngineError::NonFiniteIntermediate { index: left })?;
                    left += 1;
                    value
                } else {
                    let value = source[right]
                        .take()
                        .ok_or(EngineError::NonFiniteIntermediate { index: right })?;
                    right += 1;
                    value
                };
                target[output] = Some(selected);
                output += 1;
            }
            start = end;
        }
        std::mem::swap(&mut source, &mut target);
        if run_width >= len - run_width {
            break;
        }
        run_width *= 2;
    }

    values.clear();
    for (index, value) in source.into_iter().enumerate() {
        if index & 1023 == 0 {
            check_cancelled(cancelled)?;
        }
        values.push(value.ok_or(EngineError::NonFiniteIntermediate { index })?);
    }
    check_cancelled(cancelled)
}

fn column_value_at(column: &Column, row: usize) -> Option<Value> {
    match column.data() {
        ColumnData::F64(values) => values.get(row).copied().flatten().map(Value::F64),
        ColumnData::I64(values) => values.get(row).copied().flatten().map(Value::I64),
        ColumnData::Str(values) => values
            .get(row)
            .and_then(|value| value.as_ref().map(|value| Value::Str(value.clone()))),
        ColumnData::Bool(values) => values.get(row).copied().flatten().map(Value::Bool),
        ColumnData::Date(values) => values.get(row).copied().flatten().map(Value::Date),
        ColumnData::DateTime(values) => values.get(row).copied().flatten().map(Value::DateTime),
    }
}

fn compare_values(left: &Value, right: &Value) -> Ordering {
    match (left, right) {
        (Value::F64(left), Value::F64(right)) => left.total_cmp(right),
        (Value::I64(left), Value::I64(right)) => left.cmp(right),
        (Value::Str(left), Value::Str(right)) => left.cmp(right),
        (Value::Bool(left), Value::Bool(right)) => left.cmp(right),
        (Value::Date(left), Value::Date(right)) => left.cmp(right),
        (Value::DateTime(left), Value::DateTime(right)) => left.cmp(right),
        (Value::F64(_), _) => Ordering::Less,
        (_, Value::F64(_)) => Ordering::Greater,
        (Value::I64(_), _) => Ordering::Less,
        (_, Value::I64(_)) => Ordering::Greater,
        (Value::Str(_), _) => Ordering::Less,
        (_, Value::Str(_)) => Ordering::Greater,
        (Value::Bool(_), _) => Ordering::Less,
        (_, Value::Bool(_)) => Ordering::Greater,
        (Value::Date(_), _) => Ordering::Less,
        (_, Value::Date(_)) => Ordering::Greater,
    }
}

fn display_value(column: &Column, value: &Value) -> String {
    let key = match value {
        Value::F64(value) if *value == 0.0 => "f64:0".to_owned(),
        Value::F64(value) => format!("f64:{:016x}", value.to_bits()),
        Value::I64(value) => format!("i64:{value}"),
        Value::Str(value) => format!("str:{value}"),
        Value::Bool(value) => format!("bool:{value}"),
        Value::Date(value) => format!("date:{value}"),
        Value::DateTime(value) => format!("datetime:{value}"),
    };
    if let Some(label) = column.value_labels().get(&key) {
        return label.clone();
    }
    match value {
        Value::F64(value) => value.to_string(),
        Value::I64(value) => value.to_string(),
        Value::Str(value) => value.clone(),
        Value::Bool(value) => value.to_string(),
        Value::Date(value) => value.to_string(),
        Value::DateTime(value) => value.to_string(),
    }
}

fn percentage(numerator: u64, denominator: u64) -> f64 {
    100.0 * numerator as f64 / denominator as f64
}

fn count_as_usize(count: u64) -> Result<usize, EngineError> {
    usize::try_from(count).map_err(|_| {
        EngineError::InvalidRequest(
            "frequency count exceeds this platform's integer range".to_owned(),
        )
    })
}

#[cfg(test)]
mod tests {
    use std::collections::BTreeMap;

    use stat_data::{
        Column, ColumnData, Dataset, DatasetHistory, DatasetOperation, Measure, Value,
    };

    use crate::{CompatibilityProfile, MethodRequest, ResultBlock, TableCell};

    use super::run_frequencies;

    fn request(dataset_id: &str, variables: &[&str]) -> MethodRequest {
        let mut request = MethodRequest::new(
            "general.descriptives.frequencies",
            dataset_id,
            CompatibilityProfile::Neutral,
        );
        request.roles.insert(
            "variables".to_owned(),
            variables.iter().map(|name| (*name).to_owned()).collect(),
        );
        request
    }

    fn table_cells(dataset: &Dataset, variable: &str) -> Vec<Vec<TableCell>> {
        let (blocks, warnings) =
            run_frequencies(dataset, &request(dataset.dataset_id(), &[variable]), None).unwrap();
        assert!(warnings.is_empty());
        match blocks.into_iter().next().unwrap() {
            ResultBlock::Table(table) => table.rows,
            _ => panic!("frequency method returned a non-table block"),
        }
    }

    #[test]
    fn frequencies_match_openstax_work_hours_reference_counts() {
        let values = vec![5, 6, 3, 3, 2, 4, 7, 5, 2, 3, 5, 6, 5, 4, 4, 3, 5, 2, 5, 3];
        let column = Column::new(
            "hours",
            ColumnData::I64(values.into_iter().map(Some).collect()),
        )
        .unwrap()
        .with_measure(Measure::Ordinal);
        let dataset =
            Dataset::new("freq.openstax", "OpenStax reference", 20, vec![column]).unwrap();
        let rows = table_cells(&dataset, "hours");
        let expected = [(2, 3), (3, 5), (4, 3), (5, 6), (6, 2), (7, 1)];
        assert_eq!(rows.len(), expected.len());
        for (row, (value, count)) in rows.iter().zip(expected) {
            assert_eq!(row[0], TableCell::Text(value.to_string()));
            assert_eq!(row[1], TableCell::Integer(count));
        }
        assert_eq!(rows[0][2], TableCell::Number(Some(15.0)));
        assert_eq!(rows[0][3], TableCell::Number(Some(15.0)));
        assert_eq!(rows[0][4], TableCell::Number(Some(15.0)));
        assert_eq!(rows.last().unwrap()[4], TableCell::Number(Some(100.0)));
    }

    #[test]
    fn frequencies_separate_system_and_user_missing_from_valid_percentages() {
        let column = Column::new(
            "response",
            ColumnData::Str(vec![
                Some("A".into()),
                Some("B".into()),
                None,
                Some("M".into()),
            ]),
        )
        .unwrap()
        .with_user_missing(vec![Value::Str("M".into())])
        .unwrap();
        let dataset = Dataset::new("freq.missing", "Missing reference", 4, vec![column]).unwrap();
        let (blocks, warnings) = run_frequencies(
            &dataset,
            &request(dataset.dataset_id(), &["response"]),
            None,
        )
        .unwrap();
        assert_eq!(warnings.len(), 1);
        let ResultBlock::Table(table) = &blocks[0] else {
            panic!("frequency method returned a non-table block");
        };
        assert_eq!(table.rows.len(), 3);
        assert_eq!(table.rows[0][0], TableCell::Text("A".into()));
        assert_eq!(table.rows[0][2], TableCell::Number(Some(25.0)));
        assert_eq!(table.rows[0][3], TableCell::Number(Some(50.0)));
        assert_eq!(table.rows[1][0], TableCell::Text("B".into()));
        assert_eq!(
            table.rows[2][0],
            TableCell::Text("Missing (system/user)".into())
        );
        assert_eq!(table.rows[2][1], TableCell::Integer(2));
        assert_eq!(table.rows[2][2], TableCell::Number(Some(50.0)));
        assert_eq!(table.rows[2][3], TableCell::Number(None));
        assert_eq!(table.rows[0][4], TableCell::Number(None));
    }

    #[test]
    fn frequencies_apply_active_integer_weights_without_expanding_rows() {
        let categories = Column::new(
            "arm",
            ColumnData::Str(vec![
                Some("A".into()),
                Some("B".into()),
                Some("A".into()),
                None,
            ]),
        )
        .unwrap();
        let weights = Column::new(
            "weight",
            ColumnData::I64(vec![Some(2), Some(1), Some(3), Some(4)]),
        )
        .unwrap();
        let dataset = Dataset::new(
            "freq.weights",
            "Weighted counts",
            4,
            vec![categories, weights],
        )
        .unwrap();
        let mut history = DatasetHistory::new(dataset);
        history
            .apply(DatasetOperation::SetWeightColumn {
                column: Some("weight".to_owned()),
            })
            .unwrap();
        let dataset = history.current_dataset();
        let (blocks, _) =
            run_frequencies(dataset, &request(dataset.dataset_id(), &["arm"]), None).unwrap();
        let ResultBlock::Table(table) = &blocks[0] else {
            panic!("frequency method returned a non-table block");
        };
        assert_eq!(table.rows[0][1], TableCell::Integer(5));
        assert_eq!(table.rows[0][2], TableCell::Number(Some(50.0)));
        assert_eq!(table.rows[0][3], TableCell::Number(Some(500.0 / 6.0)));
        assert_eq!(table.rows[1][1], TableCell::Integer(1));
        assert_eq!(table.rows[2][1], TableCell::Integer(4));
        assert_eq!(table.rows[2][2], TableCell::Number(Some(40.0)));
    }

    #[test]
    fn frequencies_return_cooperative_cancellation_without_partial_result() {
        let dataset = Dataset::new(
            "freq.cancel",
            "Cancellation",
            1,
            vec![Column::new("x", ColumnData::I64(vec![Some(1)])).unwrap()],
        )
        .unwrap();
        let cancelled = std::sync::atomic::AtomicBool::new(false);
        cancelled.store(true, std::sync::atomic::Ordering::Relaxed);
        assert!(run_frequencies(
            &dataset,
            &request(dataset.dataset_id(), &["x"]),
            Some(&cancelled)
        )
        .is_err());
    }

    #[test]
    fn frequencies_render_value_labels_and_nominal_cumulative_as_null() {
        let mut labels = BTreeMap::new();
        labels.insert("i64:1".to_owned(), "Control".to_owned());
        labels.insert("i64:2".to_owned(), "Treatment".to_owned());
        let column = Column::new("arm", ColumnData::I64(vec![Some(1), Some(2), Some(2)]))
            .unwrap()
            .with_measure(Measure::Nominal)
            .with_value_labels(labels);
        let dataset = Dataset::new("freq.labels", "Labels", 3, vec![column]).unwrap();
        let rows = table_cells(&dataset, "arm");
        assert_eq!(rows[0][0], TableCell::Text("Control".into()));
        assert_eq!(rows[1][0], TableCell::Text("Treatment".into()));
        assert_eq!(rows[1][4], TableCell::Number(None));
    }
}
