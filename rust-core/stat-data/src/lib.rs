//! Typed in-memory dataset primitives for the StatForge engine.
//!
//! This crate keeps missing system values distinct from user-defined missing
//! codes and supports bounded, column-selective row windows. RFC 4180-style
//! CSV and TSV import/export are dependency-free. `DatasetHistory` applies
//! typed mutations atomically and provides bounded undo/redo with monotonic
//! revisions; richer codecs and the remaining transformation operators are
//! separate follow-on work. The implemented single-key row sort and bounded
//! multi-key row sort keep system/user-missing values last and record one
//! reversible row permutation. Typed single-predicate and bounded AND/OR case
//! filters store reversible selection
//! masks; statistical jobs use a selected-row analysis view without deleting
//! or renumbering stored cases.
//! Split Group stores a reversible typed column selection and materializes one
//! deterministic group snapshot at a time for analysis. Frequency weights are
//! a reversible session setting and never expand or mutate stored cases.

use std::cmp::Ordering;
use std::collections::{BTreeMap, HashMap, HashSet};
use std::error::Error;
use std::fmt::{self, Display, Formatter};
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering as AtomicOrdering};

/// Storage type for a dataset column.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DataType {
    F64,
    I64,
    Str,
    Bool,
    Date,
    DateTime,
}

impl Display for DataType {
    fn fmt(&self, f: &mut Formatter<'_>) -> fmt::Result {
        f.write_str(match self {
            Self::F64 => "f64",
            Self::I64 => "i64",
            Self::Str => "str",
            Self::Bool => "bool",
            Self::Date => "date",
            Self::DateTime => "datetime",
        })
    }
}

/// Measurement level used by statistical variable-role validation.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Measure {
    Nominal,
    Ordinal,
    Scale,
}

/// Typed comparisons accepted by the bounded case-filter operation.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FilterComparison {
    Equal,
    NotEqual,
    Less,
    LessOrEqual,
    Greater,
    GreaterOrEqual,
    IsMissing,
    IsNotMissing,
}

/// Boolean connector used by one-level compound case filters.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FilterLogic {
    And,
    Or,
}

/// One typed comparison in a bounded compound case filter.
#[derive(Debug, Clone, PartialEq)]
pub struct FilterPredicate {
    pub column: String,
    pub comparison: FilterComparison,
    pub value: Option<Value>,
}

/// One typed key in a lexicographic multi-column row sort.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SortKey {
    pub column: String,
    pub descending: bool,
}

/// Maximum predicates accepted in a single compound case-filter operation.
pub const MAX_FILTER_PREDICATES: usize = 16;
/// Maximum sort keys accepted in a single multi-column sort operation.
pub const MAX_SORT_KEYS: usize = 8;

impl FilterComparison {
    fn requires_value(self) -> bool {
        !matches!(self, Self::IsMissing | Self::IsNotMissing)
    }

    fn matches_ordering(self, ordering: Ordering) -> bool {
        match self {
            Self::Equal => ordering == Ordering::Equal,
            Self::NotEqual => ordering != Ordering::Equal,
            Self::Less => ordering == Ordering::Less,
            Self::LessOrEqual => ordering != Ordering::Greater,
            Self::Greater => ordering == Ordering::Greater,
            Self::GreaterOrEqual => ordering != Ordering::Less,
            Self::IsMissing | Self::IsNotMissing => false,
        }
    }
}

/// A concrete non-missing cell value.
#[derive(Debug, Clone, PartialEq)]
pub enum Value {
    F64(f64),
    I64(i64),
    Str(String),
    Bool(bool),
    /// Days relative to the Unix epoch.
    Date(i32),
    /// Milliseconds relative to the Unix epoch.
    DateTime(i64),
}

impl Value {
    pub fn data_type(&self) -> DataType {
        match self {
            Self::F64(_) => DataType::F64,
            Self::I64(_) => DataType::I64,
            Self::Str(_) => DataType::Str,
            Self::Bool(_) => DataType::Bool,
            Self::Date(_) => DataType::Date,
            Self::DateTime(_) => DataType::DateTime,
        }
    }

    fn is_finite(&self) -> bool {
        match self {
            Self::F64(value) => value.is_finite(),
            _ => true,
        }
    }
}

/// Column-major typed storage; each `None` is a system-missing cell.
#[derive(Debug, Clone, PartialEq)]
pub enum ColumnData {
    F64(Vec<Option<f64>>),
    I64(Vec<Option<i64>>),
    Str(Vec<Option<String>>),
    Bool(Vec<Option<bool>>),
    Date(Vec<Option<i32>>),
    DateTime(Vec<Option<i64>>),
}

impl ColumnData {
    pub fn data_type(&self) -> DataType {
        match self {
            Self::F64(_) => DataType::F64,
            Self::I64(_) => DataType::I64,
            Self::Str(_) => DataType::Str,
            Self::Bool(_) => DataType::Bool,
            Self::Date(_) => DataType::Date,
            Self::DateTime(_) => DataType::DateTime,
        }
    }

    pub fn len(&self) -> usize {
        match self {
            Self::F64(values) => values.len(),
            Self::I64(values) => values.len(),
            Self::Str(values) => values.len(),
            Self::Bool(values) => values.len(),
            Self::Date(values) => values.len(),
            Self::DateTime(values) => values.len(),
        }
    }

    pub fn is_empty(&self) -> bool {
        self.len() == 0
    }

    fn validate(&self, column_name: &str) -> Result<(), DataError> {
        if let Self::F64(values) = self {
            for (row, value) in values.iter().enumerate() {
                if let Some(number) = value {
                    if !number.is_finite() {
                        return Err(DataError::NonFiniteNumber {
                            column: column_name.to_owned(),
                            row,
                        });
                    }
                }
            }
        }
        Ok(())
    }

    fn value_at(&self, row: usize) -> Option<Value> {
        match self {
            Self::F64(values) => values
                .get(row)
                .and_then(|value| value.as_ref().map(|number| Value::F64(*number))),
            Self::I64(values) => values
                .get(row)
                .and_then(|value| value.as_ref().map(|number| Value::I64(*number))),
            Self::Str(values) => values
                .get(row)
                .and_then(|value| value.as_ref().map(|text| Value::Str(text.clone()))),
            Self::Bool(values) => values
                .get(row)
                .and_then(|value| value.as_ref().map(|boolean| Value::Bool(*boolean))),
            Self::Date(values) => values
                .get(row)
                .and_then(|value| value.as_ref().map(|days| Value::Date(*days))),
            Self::DateTime(values) => values
                .get(row)
                .and_then(|value| value.as_ref().map(|millis| Value::DateTime(*millis))),
        }
    }

    fn is_system_missing(&self, row: usize) -> bool {
        match self {
            Self::F64(values) => !matches!(values.get(row), Some(Some(_))),
            Self::I64(values) => !matches!(values.get(row), Some(Some(_))),
            Self::Str(values) => !matches!(values.get(row), Some(Some(_))),
            Self::Bool(values) => !matches!(values.get(row), Some(Some(_))),
            Self::Date(values) => !matches!(values.get(row), Some(Some(_))),
            Self::DateTime(values) => !matches!(values.get(row), Some(Some(_))),
        }
    }

    fn matches_value(&self, row: usize, expected: &Value) -> bool {
        match (self, expected) {
            (Self::F64(values), Value::F64(expected)) => values
                .get(row)
                .and_then(Option::as_ref)
                .is_some_and(|actual| actual == expected),
            (Self::I64(values), Value::I64(expected)) => values
                .get(row)
                .and_then(Option::as_ref)
                .is_some_and(|actual| actual == expected),
            (Self::Str(values), Value::Str(expected)) => values
                .get(row)
                .and_then(Option::as_ref)
                .is_some_and(|actual| actual == expected),
            (Self::Bool(values), Value::Bool(expected)) => values
                .get(row)
                .and_then(Option::as_ref)
                .is_some_and(|actual| actual == expected),
            (Self::Date(values), Value::Date(expected)) => values
                .get(row)
                .and_then(Option::as_ref)
                .is_some_and(|actual| actual == expected),
            (Self::DateTime(values), Value::DateTime(expected)) => values
                .get(row)
                .and_then(Option::as_ref)
                .is_some_and(|actual| actual == expected),
            _ => false,
        }
    }

    fn compare_value(&self, row: usize, expected: &Value) -> Option<Ordering> {
        match (self, expected) {
            (Self::F64(values), Value::F64(expected)) => values
                .get(row)
                .and_then(Option::as_ref)
                .and_then(|actual| actual.partial_cmp(expected)),
            (Self::I64(values), Value::I64(expected)) => values
                .get(row)
                .and_then(Option::as_ref)
                .map(|actual| actual.cmp(expected)),
            (Self::Str(values), Value::Str(expected)) => values
                .get(row)
                .and_then(Option::as_ref)
                .map(|actual| actual.cmp(expected)),
            (Self::Bool(values), Value::Bool(expected)) => values
                .get(row)
                .and_then(Option::as_ref)
                .map(|actual| actual.cmp(expected)),
            (Self::Date(values), Value::Date(expected)) => values
                .get(row)
                .and_then(Option::as_ref)
                .map(|actual| actual.cmp(expected)),
            (Self::DateTime(values), Value::DateTime(expected)) => values
                .get(row)
                .and_then(Option::as_ref)
                .map(|actual| actual.cmp(expected)),
            _ => None,
        }
    }

    fn compare_observed_rows(&self, left: usize, right: usize) -> Ordering {
        match self {
            Self::F64(values) => match (
                values.get(left).and_then(Option::as_ref),
                values.get(right).and_then(Option::as_ref),
            ) {
                (Some(left), Some(right)) => left.partial_cmp(right).unwrap_or(Ordering::Equal),
                _ => Ordering::Equal,
            },
            Self::I64(values) => match (
                values.get(left).and_then(Option::as_ref),
                values.get(right).and_then(Option::as_ref),
            ) {
                (Some(left), Some(right)) => left.cmp(right),
                _ => Ordering::Equal,
            },
            Self::Str(values) => match (
                values.get(left).and_then(Option::as_ref),
                values.get(right).and_then(Option::as_ref),
            ) {
                (Some(left), Some(right)) => left.cmp(right),
                _ => Ordering::Equal,
            },
            Self::Bool(values) => match (
                values.get(left).and_then(Option::as_ref),
                values.get(right).and_then(Option::as_ref),
            ) {
                (Some(left), Some(right)) => left.cmp(right),
                _ => Ordering::Equal,
            },
            Self::Date(values) => match (
                values.get(left).and_then(Option::as_ref),
                values.get(right).and_then(Option::as_ref),
            ) {
                (Some(left), Some(right)) => left.cmp(right),
                _ => Ordering::Equal,
            },
            Self::DateTime(values) => match (
                values.get(left).and_then(Option::as_ref),
                values.get(right).and_then(Option::as_ref),
            ) {
                (Some(left), Some(right)) => left.cmp(right),
                _ => Ordering::Equal,
            },
        }
    }

    fn select_rows(&self, rows: &[usize]) -> Result<Self, DataError> {
        self.select_rows_cancellable(rows, None)
    }

    fn select_rows_cancellable(
        &self,
        rows: &[usize],
        cancelled: Option<&AtomicBool>,
    ) -> Result<Self, DataError> {
        Ok(match self {
            Self::F64(values) => Self::F64(select_optional_values(values, rows, cancelled)?),
            Self::I64(values) => Self::I64(select_optional_values(values, rows, cancelled)?),
            Self::Str(values) => Self::Str(select_optional_values(values, rows, cancelled)?),
            Self::Bool(values) => Self::Bool(select_optional_values(values, rows, cancelled)?),
            Self::Date(values) => Self::Date(select_optional_values(values, rows, cancelled)?),
            Self::DateTime(values) => {
                Self::DateTime(select_optional_values(values, rows, cancelled)?)
            }
        })
    }

    fn replace_value(
        &mut self,
        column: &str,
        row: usize,
        value: &Option<Value>,
    ) -> Result<Option<Value>, DataError> {
        let row_count = self.len();
        if row >= row_count {
            return Err(DataError::UnknownRow { row, row_count });
        }
        match self {
            Self::F64(values) => {
                let replacement = match value {
                    None => None,
                    Some(Value::F64(number)) if number.is_finite() => Some(*number),
                    Some(Value::F64(_)) => {
                        return Err(DataError::NonFiniteNumber {
                            column: column.to_owned(),
                            row,
                        });
                    }
                    Some(value) => {
                        return Err(DataError::ValueTypeMismatch {
                            column: column.to_owned(),
                            expected: DataType::F64,
                            actual: value.data_type(),
                        });
                    }
                };
                Ok(std::mem::replace(&mut values[row], replacement).map(Value::F64))
            }
            Self::I64(values) => {
                let replacement = match value {
                    None => None,
                    Some(Value::I64(number)) => Some(*number),
                    Some(value) => {
                        return Err(DataError::ValueTypeMismatch {
                            column: column.to_owned(),
                            expected: DataType::I64,
                            actual: value.data_type(),
                        });
                    }
                };
                Ok(std::mem::replace(&mut values[row], replacement).map(Value::I64))
            }
            Self::Str(values) => {
                let replacement = match value {
                    None => None,
                    Some(Value::Str(text)) => Some(text.clone()),
                    Some(value) => {
                        return Err(DataError::ValueTypeMismatch {
                            column: column.to_owned(),
                            expected: DataType::Str,
                            actual: value.data_type(),
                        });
                    }
                };
                Ok(std::mem::replace(&mut values[row], replacement).map(Value::Str))
            }
            Self::Bool(values) => {
                let replacement = match value {
                    None => None,
                    Some(Value::Bool(boolean)) => Some(*boolean),
                    Some(value) => {
                        return Err(DataError::ValueTypeMismatch {
                            column: column.to_owned(),
                            expected: DataType::Bool,
                            actual: value.data_type(),
                        });
                    }
                };
                Ok(std::mem::replace(&mut values[row], replacement).map(Value::Bool))
            }
            Self::Date(values) => {
                let replacement = match value {
                    None => None,
                    Some(Value::Date(days)) => Some(*days),
                    Some(value) => {
                        return Err(DataError::ValueTypeMismatch {
                            column: column.to_owned(),
                            expected: DataType::Date,
                            actual: value.data_type(),
                        });
                    }
                };
                Ok(std::mem::replace(&mut values[row], replacement).map(Value::Date))
            }
            Self::DateTime(values) => {
                let replacement = match value {
                    None => None,
                    Some(Value::DateTime(milliseconds)) => Some(*milliseconds),
                    Some(value) => {
                        return Err(DataError::ValueTypeMismatch {
                            column: column.to_owned(),
                            expected: DataType::DateTime,
                            actual: value.data_type(),
                        });
                    }
                };
                Ok(std::mem::replace(&mut values[row], replacement).map(Value::DateTime))
            }
        }
    }
}

fn select_optional_values<T: Clone>(
    values: &[Option<T>],
    rows: &[usize],
    cancelled: Option<&AtomicBool>,
) -> Result<Vec<Option<T>>, DataError> {
    let mut selected = Vec::new();
    selected
        .try_reserve_exact(rows.len())
        .map_err(|_| DataError::AllocationFailed)?;
    for (index, &row) in rows.iter().enumerate() {
        if index & 1023 == 0 {
            if let Some(cancelled) = cancelled {
                check_data_cancellation(cancelled)?;
            }
        }
        let value = values.get(row).ok_or(DataError::UnknownRow {
            row,
            row_count: values.len(),
        })?;
        selected.push(value.clone());
    }
    Ok(selected)
}

fn check_data_cancellation(cancelled: &AtomicBool) -> Result<(), DataError> {
    if cancelled.load(AtomicOrdering::Acquire) {
        Err(DataError::Cancelled)
    } else {
        Ok(())
    }
}

// Process-local identities let a lazy group snapshot reject a divergent clone
// even when its dataset ID, revision, row count, and split configuration match.
static NEXT_DATASET_SNAPSHOT_ID: AtomicU64 = AtomicU64::new(1);

fn next_dataset_snapshot_id() -> Result<u64, DataError> {
    NEXT_DATASET_SNAPSHOT_ID
        .try_update(
            AtomicOrdering::Relaxed,
            AtomicOrdering::Relaxed,
            |current| current.checked_add(1),
        )
        .map_err(|_| DataError::RevisionOverflow)
}

/// Column data plus metadata consumed by data views and statistical guards.
#[derive(Debug, Clone, PartialEq)]
pub struct Column {
    name: String,
    label: Option<String>,
    measure: Measure,
    value_labels: BTreeMap<String, String>,
    user_missing: Vec<Value>,
    data: ColumnData,
}

impl Column {
    pub fn new(name: impl Into<String>, data: ColumnData) -> Result<Self, DataError> {
        let name = name.into();
        if name.trim().is_empty() {
            return Err(DataError::EmptyColumnName);
        }
        data.validate(&name)?;
        let measure = match data.data_type() {
            DataType::F64 | DataType::I64 | DataType::Date | DataType::DateTime => Measure::Scale,
            DataType::Str | DataType::Bool => Measure::Nominal,
        };
        Ok(Self {
            name,
            label: None,
            measure,
            value_labels: BTreeMap::new(),
            user_missing: Vec::new(),
            data,
        })
    }

    pub fn with_label(mut self, label: impl Into<String>) -> Self {
        self.label = Some(label.into());
        self
    }

    pub fn with_measure(mut self, measure: Measure) -> Self {
        self.measure = measure;
        self
    }

    pub fn with_value_labels(mut self, labels: BTreeMap<String, String>) -> Self {
        self.value_labels = labels;
        self
    }

    pub fn with_user_missing(mut self, values: Vec<Value>) -> Result<Self, DataError> {
        self.replace_user_missing(values)?;
        Ok(self)
    }

    fn validate_user_missing(&self, values: &[Value]) -> Result<(), DataError> {
        let data_type = self.data.data_type();
        for value in values {
            if value.data_type() != data_type {
                return Err(DataError::UserMissingTypeMismatch {
                    column: self.name.clone(),
                    expected: data_type,
                    actual: value.data_type(),
                });
            }
            if !value.is_finite() {
                return Err(DataError::NonFiniteNumber {
                    column: self.name.clone(),
                    row: 0,
                });
            }
        }
        Ok(())
    }

    fn replace_user_missing(&mut self, values: Vec<Value>) -> Result<Vec<Value>, DataError> {
        self.validate_user_missing(&values)?;
        Ok(std::mem::replace(&mut self.user_missing, values))
    }

    fn replace_value(
        &mut self,
        row: usize,
        value: &Option<Value>,
    ) -> Result<Option<Value>, DataError> {
        self.data.replace_value(&self.name, row, value)
    }

    pub fn name(&self) -> &str {
        &self.name
    }

    pub fn label(&self) -> Option<&str> {
        self.label.as_deref()
    }

    pub fn measure(&self) -> Measure {
        self.measure
    }

    pub fn data_type(&self) -> DataType {
        self.data.data_type()
    }

    pub fn data(&self) -> &ColumnData {
        &self.data
    }

    pub fn value_labels(&self) -> &BTreeMap<String, String> {
        &self.value_labels
    }

    pub fn user_missing(&self) -> &[Value] {
        &self.user_missing
    }

    fn is_missing(&self, row: usize) -> bool {
        self.data.is_system_missing(row)
            || self
                .user_missing
                .iter()
                .any(|value| self.data.matches_value(row, value))
    }

    fn matches_filter(
        &self,
        row: usize,
        comparison: FilterComparison,
        value: Option<&Value>,
    ) -> bool {
        let missing = self.is_missing(row);
        match comparison {
            FilterComparison::IsMissing => missing,
            FilterComparison::IsNotMissing => !missing,
            _ if missing => false,
            _ => value
                .and_then(|expected| self.data.compare_value(row, expected))
                .is_some_and(|ordering| comparison.matches_ordering(ordering)),
        }
    }

    fn select_rows(&self, rows: &[usize]) -> Result<Self, DataError> {
        self.select_rows_cancellable(rows, None)
    }

    fn select_rows_cancellable(
        &self,
        rows: &[usize],
        cancelled: Option<&AtomicBool>,
    ) -> Result<Self, DataError> {
        if let Some(cancelled) = cancelled {
            check_data_cancellation(cancelled)?;
        }
        let data = match cancelled {
            Some(cancelled) => self.data.select_rows_cancellable(rows, Some(cancelled))?,
            None => self.data.select_rows(rows)?,
        };
        Ok(Self {
            name: self.name.clone(),
            label: self.label.clone(),
            measure: self.measure,
            value_labels: self.value_labels.clone(),
            user_missing: self.user_missing.clone(),
            data,
        })
    }

    fn compare_rows_for_sort(&self, left: usize, right: usize, descending: bool) -> Ordering {
        match (self.is_missing(left), self.is_missing(right)) {
            (true, true) => Ordering::Equal,
            (true, false) => Ordering::Greater,
            (false, true) => Ordering::Less,
            (false, false) => {
                let ordering = self.data.compare_observed_rows(left, right);
                if descending {
                    ordering.reverse()
                } else {
                    ordering
                }
            }
        }
    }
}

/// Maximum number of variables accepted in an active Split Group definition.
pub const MAX_SPLIT_COLUMNS: usize = 8;
/// Maximum number of distinct groups emitted by one analysis snapshot.
pub const MAX_SPLIT_GROUPS: usize = 1_024;
/// Frequency-weight totals stay within the exact integer range of `f64`.
pub const MAX_FREQUENCY_WEIGHT_TOTAL: u64 = 9_007_199_254_740_992;

/// A dataset held entirely in memory. Revisions start at zero; `DatasetHistory`
/// advances them monotonically for each committed mutation, undo, or redo.
#[derive(Debug, Clone)]
pub struct Dataset {
    dataset_id: String,
    name: String,
    row_count: usize,
    revision: u64,
    columns: Vec<Column>,
    filter_mask: Option<Vec<bool>>,
    weight_column: Option<u32>,
    split_columns: Vec<u32>,
    /// Internal identity regenerated on each successful history transition.
    snapshot_id: u64,
}

impl PartialEq for Dataset {
    fn eq(&self, other: &Self) -> bool {
        self.dataset_id == other.dataset_id
            && self.name == other.name
            && self.row_count == other.row_count
            && self.revision == other.revision
            && self.columns == other.columns
            && self.filter_mask == other.filter_mask
            && self.weight_column == other.weight_column
            && self.split_columns == other.split_columns
    }
}

/// Supported atomic operations for the JSON dataset-mutation facade.
#[derive(Debug, Clone, PartialEq)]
pub enum DatasetOperation {
    AddColumn {
        column: Column,
    },
    /// Appends a non-empty set of columns atomically as one history action.
    AddColumns {
        columns: Vec<Column>,
    },
    SetMeasure {
        column: String,
        measure: Measure,
    },
    SetValueLabels {
        column: String,
        labels: BTreeMap<String, String>,
    },
    SetUserMissing {
        column: String,
        values: Vec<Value>,
    },
    EditCell {
        column: String,
        row: usize,
        value: Option<Value>,
    },
    RenameColumn {
        column: String,
        new_name: String,
    },
    DropColumn {
        column: String,
    },
    SortRows {
        column: String,
        descending: bool,
    },
    SortRowsBy {
        keys: Vec<SortKey>,
    },
    SetFilter {
        column: String,
        comparison: FilterComparison,
        value: Option<Value>,
    },
    SetFilterGroup {
        logic: FilterLogic,
        predicates: Vec<FilterPredicate>,
    },
    ClearFilter,
    SetSplitColumns {
        columns: Vec<String>,
    },
    SetWeightColumn {
        column: Option<String>,
    },
}

fn validate_weight_column_type(column: &Column) -> Result<(), DataError> {
    if matches!(column.data_type(), DataType::F64 | DataType::I64) {
        Ok(())
    } else {
        Err(DataError::InvalidWeightColumnType {
            column: column.name.clone(),
            actual: column.data_type(),
        })
    }
}

fn frequency_weight_at(column: &Column, row: usize) -> Result<Option<u64>, DataError> {
    if column.is_missing(row) {
        return Ok(None);
    }
    let invalid = |reason| DataError::InvalidFrequencyWeight {
        column: column.name.clone(),
        row,
        reason,
    };
    let weight = match &column.data {
        ColumnData::F64(values) => {
            let value = values
                .get(row)
                .and_then(Option::as_ref)
                .ok_or(DataError::UnknownRow {
                    row,
                    row_count: column.data.len(),
                })?;
            if *value < 0.0 || value.fract() != 0.0 {
                return Err(invalid("weight must be a nonnegative integer"));
            }
            if *value > MAX_FREQUENCY_WEIGHT_TOTAL as f64 {
                return Err(invalid("weight exceeds the supported exact-integer limit"));
            }
            *value as u64
        }
        ColumnData::I64(values) => {
            let value = values
                .get(row)
                .and_then(Option::as_ref)
                .ok_or(DataError::UnknownRow {
                    row,
                    row_count: column.data.len(),
                })?;
            if *value < 0 {
                return Err(invalid("weight must be nonnegative"));
            }
            u64::try_from(*value)
                .map_err(|_| invalid("weight exceeds the supported exact-integer limit"))?
        }
        _ => {
            return Err(DataError::InvalidWeightColumnType {
                column: column.name.clone(),
                actual: column.data_type(),
            });
        }
    };
    Ok(Some(weight))
}

fn validate_frequency_weight_column(column: &Column) -> Result<(), DataError> {
    validate_weight_column_type(column)?;
    let mut total = 0_u64;
    for row in 0..column.data.len() {
        if let Some(weight) = frequency_weight_at(column, row)? {
            total = total
                .checked_add(weight)
                .filter(|total| *total <= MAX_FREQUENCY_WEIGHT_TOTAL)
                .ok_or(DataError::FrequencyWeightTotalExceeded {
                    limit: MAX_FREQUENCY_WEIGHT_TOTAL,
                })?;
        }
    }
    Ok(())
}

impl Dataset {
    pub fn new(
        dataset_id: impl Into<String>,
        name: impl Into<String>,
        row_count: usize,
        columns: Vec<Column>,
    ) -> Result<Self, DataError> {
        let dataset_id = dataset_id.into();
        let name = name.into();
        if dataset_id.trim().is_empty() {
            return Err(DataError::EmptyDatasetId);
        }
        if name.trim().is_empty() {
            return Err(DataError::EmptyDatasetName);
        }
        if columns.len() > u32::MAX as usize {
            return Err(DataError::TooManyColumns);
        }

        let mut names = HashSet::new();
        for column in &columns {
            if !names.insert(column.name.as_str()) {
                return Err(DataError::DuplicateColumnName(column.name.clone()));
            }
            if column.data.len() != row_count {
                return Err(DataError::InconsistentRowCount {
                    column: column.name.clone(),
                    expected: row_count,
                    actual: column.data.len(),
                });
            }
        }

        Ok(Self {
            dataset_id,
            name,
            row_count,
            revision: 0,
            columns,
            filter_mask: None,
            weight_column: None,
            split_columns: Vec::new(),
            snapshot_id: next_dataset_snapshot_id()?,
        })
    }

    pub fn dataset_id(&self) -> &str {
        &self.dataset_id
    }

    pub fn name(&self) -> &str {
        &self.name
    }

    pub fn row_count(&self) -> usize {
        self.row_count
    }

    pub fn revision(&self) -> u64 {
        self.revision
    }

    pub fn columns(&self) -> &[Column] {
        &self.columns
    }

    /// Builds dataset metadata without history context. `DatasetHistory::info`
    /// supplies the current undo/redo availability flags.
    pub fn info(&self) -> DatasetInfo {
        let columns = self
            .columns
            .iter()
            .enumerate()
            .map(|(index, column)| ColumnInfo {
                index: index as u32,
                name: column.name.clone(),
                label: column.label.clone(),
                data_type: column.data_type(),
                measure: column.measure,
                value_labels: column.value_labels.clone(),
                user_missing: column.user_missing.clone(),
                n_missing: (0..self.row_count)
                    .filter(|row| column.is_missing(*row))
                    .count(),
            })
            .collect();
        DatasetInfo {
            dataset_id: self.dataset_id.clone(),
            name: self.name.clone(),
            n_rows: self.row_count,
            n_cols: self.columns.len(),
            revision: self.revision,
            can_undo: false,
            can_redo: false,
            filter_active: self.filter_mask.is_some(),
            weight_col: self.weight_column,
            split_cols: self.split_columns.clone(),
            columns,
        }
    }

    pub fn column(&self, name: &str) -> Option<&Column> {
        self.columns.iter().find(|column| column.name == name)
    }

    pub fn column_index(&self, name: &str) -> Option<u32> {
        self.columns
            .iter()
            .position(|column| column.name == name)
            .and_then(|index| u32::try_from(index).ok())
    }

    /// Returns one optional integer frequency per row when case weighting is
    /// active. Missing weight values remain `None`; zero means exclude the row.
    pub fn frequency_weights(&self) -> Result<Option<Vec<Option<u64>>>, DataError> {
        self.frequency_weights_cancellable(&AtomicBool::new(false))
    }

    /// Cancellable frequency-weight extraction used by asynchronous analyses.
    pub fn frequency_weights_cancellable(
        &self,
        cancelled: &AtomicBool,
    ) -> Result<Option<Vec<Option<u64>>>, DataError> {
        check_data_cancellation(cancelled)?;
        let Some(index) = self.weight_column else {
            return Ok(None);
        };
        let column_index =
            usize::try_from(index).map_err(|_| DataError::InvalidWeightColumnIndex {
                index,
                column_count: self.columns.len(),
            })?;
        let column = self
            .columns
            .get(column_index)
            .ok_or(DataError::InvalidWeightColumnIndex {
                index,
                column_count: self.columns.len(),
            })?;
        validate_weight_column_type(column)?;
        let mut weights = Vec::new();
        weights
            .try_reserve_exact(self.row_count)
            .map_err(|_| DataError::AllocationFailed)?;
        let mut total = 0_u64;
        for row in 0..self.row_count {
            if row & 1023 == 0 {
                check_data_cancellation(cancelled)?;
            }
            let weight = frequency_weight_at(column, row)?;
            if let Some(weight) = weight {
                total = total
                    .checked_add(weight)
                    .filter(|total| *total <= MAX_FREQUENCY_WEIGHT_TOTAL)
                    .ok_or(DataError::FrequencyWeightTotalExceeded {
                        limit: MAX_FREQUENCY_WEIGHT_TOTAL,
                    })?;
            }
            weights.push(weight);
        }
        check_data_cancellation(cancelled)?;
        Ok(Some(weights))
    }

    /// Returns an analysis snapshot containing only cases selected by the
    /// current filter. The stored dataset and its row indices remain unchanged.
    pub fn analysis_view(&self) -> Result<Self, DataError> {
        let Some(filter_mask) = self.filter_mask.as_ref() else {
            return Ok(self.clone());
        };
        if filter_mask.len() != self.row_count {
            return Err(DataError::InvalidFilterMaskLength {
                row_count: self.row_count,
                mask_len: filter_mask.len(),
            });
        }
        if filter_mask.iter().all(|included| *included) {
            let mut view = self.clone();
            view.filter_mask = None;
            return Ok(view);
        }

        let selected_count = filter_mask.iter().filter(|included| **included).count();
        let mut selected_rows = Vec::new();
        selected_rows
            .try_reserve_exact(selected_count)
            .map_err(|_| DataError::AllocationFailed)?;
        selected_rows.extend(
            filter_mask
                .iter()
                .enumerate()
                .filter_map(|(row, included)| (*included).then_some(row)),
        );

        let mut columns = Vec::new();
        columns
            .try_reserve_exact(self.columns.len())
            .map_err(|_| DataError::AllocationFailed)?;
        for column in &self.columns {
            columns.push(column.select_rows(&selected_rows)?);
        }
        let mut view = Self::new(
            self.dataset_id.clone(),
            self.name.clone(),
            selected_rows.len(),
            columns,
        )?;
        view.revision = self.revision;
        view.weight_column = self.weight_column;
        view.split_columns = self.split_columns.clone();
        Ok(view)
    }

    /// Partitions the current selected-row view into deterministic split groups.
    /// A system-missing or user-missing value is one shared missing key.
    pub fn split_groups(&self) -> Result<DatasetSplitGroups, DataError> {
        self.split_groups_cancellable(&AtomicBool::new(false))
    }

    /// Cancellable variant used by asynchronous method execution. Group order
    /// is ascending by the typed key tuple, with missing keys last.
    pub fn split_groups_cancellable(
        &self,
        cancelled: &AtomicBool,
    ) -> Result<DatasetSplitGroups, DataError> {
        check_data_cancellation(cancelled)?;
        if let Some(mask) = &self.filter_mask {
            if mask.len() != self.row_count {
                return Err(DataError::InvalidFilterMaskLength {
                    row_count: self.row_count,
                    mask_len: mask.len(),
                });
            }
        }
        if self.split_columns.is_empty() {
            return Ok(DatasetSplitGroups {
                columns: Vec::new(),
                groups: Vec::new(),
                source_dataset_id: try_clone_string(&self.dataset_id)?,
                source_revision: self.revision,
                source_row_count: self.row_count,
                split_columns: Vec::new(),
                snapshot_id: self.snapshot_id,
            });
        }

        let mut split_names = Vec::new();
        split_names
            .try_reserve_exact(self.split_columns.len())
            .map_err(|_| DataError::AllocationFailed)?;
        let mut split_columns = Vec::new();
        split_columns
            .try_reserve_exact(self.split_columns.len())
            .map_err(|_| DataError::AllocationFailed)?;
        for &index in &self.split_columns {
            let index_usize = usize::try_from(index).map_err(|_| DataError::UnknownColumn {
                index,
                column_count: self.columns.len(),
            })?;
            let column = self
                .columns
                .get(index_usize)
                .ok_or(DataError::UnknownColumn {
                    index,
                    column_count: self.columns.len(),
                })?;
            split_names.push(try_clone_string(&column.name)?);
            split_columns.push(column);
        }

        let mut groups: Vec<SplitGroupRows> = Vec::new();
        groups
            .try_reserve(self.row_count.min(MAX_SPLIT_GROUPS))
            .map_err(|_| DataError::AllocationFailed)?;
        let mut group_positions: HashMap<Vec<SplitValueKey<'_>>, usize> = HashMap::new();
        group_positions
            .try_reserve(self.row_count.min(MAX_SPLIT_GROUPS))
            .map_err(|_| DataError::AllocationFailed)?;
        let mut key = Vec::new();
        key.try_reserve_exact(split_columns.len())
            .map_err(|_| DataError::AllocationFailed)?;

        for row in 0..self.row_count {
            if row & 1023 == 0 {
                check_data_cancellation(cancelled)?;
            }
            if self.filter_mask.as_ref().is_some_and(|mask| !mask[row]) {
                continue;
            }
            key.clear();
            for column in &split_columns {
                key.push(split_value_key_at_row(column, row)?);
            }
            if let Some(group_index) = group_positions.get(&key).copied() {
                groups[group_index]
                    .rows
                    .try_reserve(1)
                    .map_err(|_| DataError::AllocationFailed)?;
                groups[group_index].rows.push(row);
            } else {
                if groups.len() == MAX_SPLIT_GROUPS {
                    return Err(DataError::TooManySplitGroups {
                        limit: MAX_SPLIT_GROUPS,
                    });
                }
                let group_index = groups.len();
                let values = split_values_at_row(&split_columns, row)?;
                let mut stored_key = Vec::new();
                stored_key
                    .try_reserve_exact(key.len())
                    .map_err(|_| DataError::AllocationFailed)?;
                stored_key.extend_from_slice(&key);
                let mut rows = Vec::new();
                rows.try_reserve(1)
                    .map_err(|_| DataError::AllocationFailed)?;
                rows.push(row);
                groups
                    .try_reserve(1)
                    .map_err(|_| DataError::AllocationFailed)?;
                group_positions
                    .try_reserve(1)
                    .map_err(|_| DataError::AllocationFailed)?;
                group_positions.entry(stored_key).or_insert(group_index);
                groups.push(SplitGroupRows { values, rows });
            }
        }

        check_data_cancellation(cancelled)?;
        drop(group_positions);
        drop(key);
        groups.sort_unstable_by(|left, right| compare_split_values(&left.values, &right.values));
        check_data_cancellation(cancelled)?;
        let mut split_groups = Vec::new();
        split_groups
            .try_reserve_exact(groups.len())
            .map_err(|_| DataError::AllocationFailed)?;
        for (group_index, group) in groups.into_iter().enumerate() {
            if group_index & 31 == 0 {
                check_data_cancellation(cancelled)?;
            }
            split_groups.push(DatasetSplitGroup {
                values: group.values,
                rows: group.rows,
            });
        }

        Ok(DatasetSplitGroups {
            columns: split_names,
            groups: split_groups,
            source_dataset_id: try_clone_string(&self.dataset_id)?,
            source_revision: self.revision,
            source_row_count: self.row_count,
            split_columns: try_clone_u32s(&self.split_columns)?,
            snapshot_id: self.snapshot_id,
        })
    }

    /// Materializes one group snapshot at a time so grouped execution does not
    /// retain a second full copy of every dataset column in memory.
    pub fn materialize_split_group(
        &self,
        split_groups: &DatasetSplitGroups,
        group_index: usize,
        cancelled: &AtomicBool,
    ) -> Result<Self, DataError> {
        check_data_cancellation(cancelled)?;
        if split_groups.snapshot_id != self.snapshot_id
            || split_groups.source_dataset_id.as_str() != self.dataset_id()
            || split_groups.source_revision != self.revision
            || split_groups.source_row_count != self.row_count
            || split_groups.split_columns.as_slice() != self.split_columns.as_slice()
            || split_groups.columns.len() != self.split_columns.len()
        {
            return Err(DataError::SplitGroupSnapshotMismatch);
        }
        for (position, &column_index) in self.split_columns.iter().enumerate() {
            let index =
                usize::try_from(column_index).map_err(|_| DataError::InvalidSplitColumnIndex {
                    index: column_index,
                    column_count: self.columns.len(),
                })?;
            let column = self
                .columns
                .get(index)
                .ok_or(DataError::InvalidSplitColumnIndex {
                    index: column_index,
                    column_count: self.columns.len(),
                })?;
            if split_groups.columns[position].as_str() != column.name() {
                return Err(DataError::SplitGroupSnapshotMismatch);
            }
        }
        let group =
            split_groups
                .groups
                .get(group_index)
                .ok_or(DataError::InvalidSplitGroupIndex {
                    index: group_index,
                    group_count: split_groups.groups.len(),
                })?;
        let mut columns = Vec::new();
        columns
            .try_reserve_exact(self.columns.len())
            .map_err(|_| DataError::AllocationFailed)?;
        for column in &self.columns {
            columns.push(column.select_rows_cancellable(&group.rows, Some(cancelled))?);
        }
        let mut dataset = Self::new(
            self.dataset_id.clone(),
            self.name.clone(),
            group.rows.len(),
            columns,
        )?;
        dataset.revision = self.revision;
        dataset.weight_column = self.weight_column;
        Ok(dataset)
    }

    fn sorted_row_permutation(
        &self,
        column_name: &str,
        descending: bool,
    ) -> Result<Vec<usize>, DataError> {
        let column = self
            .column(column_name)
            .ok_or_else(|| DataError::UnknownColumnName(column_name.to_owned()))?;
        let mut permutation = Vec::new();
        permutation
            .try_reserve_exact(self.row_count)
            .map_err(|_| DataError::AllocationFailed)?;
        permutation.extend(0..self.row_count);
        permutation.sort_unstable_by(|left, right| {
            column
                .compare_rows_for_sort(*left, *right, descending)
                .then_with(|| left.cmp(right))
        });
        Ok(permutation)
    }

    fn sorted_row_permutation_by(&self, keys: &[SortKey]) -> Result<Vec<usize>, DataError> {
        if !(2..=MAX_SORT_KEYS).contains(&keys.len()) {
            return Err(DataError::InvalidSortKeyCount {
                count: keys.len(),
                min: 2,
                max: MAX_SORT_KEYS,
            });
        }
        let mut seen = HashSet::new();
        seen.try_reserve(keys.len())
            .map_err(|_| DataError::AllocationFailed)?;
        let mut sort_columns = Vec::new();
        sort_columns
            .try_reserve_exact(keys.len())
            .map_err(|_| DataError::AllocationFailed)?;
        for key in keys {
            let index = self.named_column_index(&key.column)?;
            if !seen.insert(index) {
                return Err(DataError::DuplicateSortKey(key.column.clone()));
            }
            sort_columns.push((&self.columns[index], key.descending));
        }

        let mut permutation = Vec::new();
        permutation
            .try_reserve_exact(self.row_count)
            .map_err(|_| DataError::AllocationFailed)?;
        permutation.extend(0..self.row_count);
        permutation.sort_unstable_by(|left, right| {
            for (column, descending) in &sort_columns {
                let ordering = column.compare_rows_for_sort(*left, *right, *descending);
                if ordering != Ordering::Equal {
                    return ordering;
                }
            }
            left.cmp(right)
        });
        Ok(permutation)
    }

    fn apply_row_permutation(&mut self, permutation: &[usize]) -> Result<(), DataError> {
        if permutation.len() != self.row_count {
            return Err(DataError::InvalidRowPermutation {
                row_count: self.row_count,
                reason: "length does not match row count",
            });
        }
        let mut visited = Vec::new();
        visited
            .try_reserve_exact(self.row_count)
            .map_err(|_| DataError::AllocationFailed)?;
        visited.resize(self.row_count, false);
        for &source_row in permutation {
            if source_row >= self.row_count {
                return Err(DataError::InvalidRowPermutation {
                    row_count: self.row_count,
                    reason: "row index is out of range",
                });
            }
            if visited[source_row] {
                return Err(DataError::InvalidRowPermutation {
                    row_count: self.row_count,
                    reason: "row index is duplicated",
                });
            }
            visited[source_row] = true;
        }

        for column in &mut self.columns {
            visited.fill(false);
            match &mut column.data {
                ColumnData::F64(values) => {
                    apply_permutation_to_slice(values, permutation, &mut visited)
                }
                ColumnData::I64(values) => {
                    apply_permutation_to_slice(values, permutation, &mut visited)
                }
                ColumnData::Str(values) => {
                    apply_permutation_to_slice(values, permutation, &mut visited)
                }
                ColumnData::Bool(values) => {
                    apply_permutation_to_slice(values, permutation, &mut visited)
                }
                ColumnData::Date(values) => {
                    apply_permutation_to_slice(values, permutation, &mut visited)
                }
                ColumnData::DateTime(values) => {
                    apply_permutation_to_slice(values, permutation, &mut visited)
                }
            }
        }
        if let Some(filter_mask) = &mut self.filter_mask {
            visited.fill(false);
            apply_permutation_to_slice(filter_mask, permutation, &mut visited);
        }
        Ok(())
    }

    pub fn value(&self, column: &str, row: usize) -> Option<Value> {
        self.column(column)?.data.value_at(row)
    }

    /// Returns a bounded row window. An empty `selected_columns` slice means
    /// all columns; an offset beyond the end returns an empty window at EOF.
    pub fn window(
        &self,
        offset: u64,
        limit: u32,
        selected_columns: &[u32],
    ) -> Result<RowsWindow, DataError> {
        let offset = usize::try_from(offset).map_err(|_| DataError::OffsetTooLarge)?;
        let limit = usize::try_from(limit).map_err(|_| DataError::LimitTooLarge)?;
        let start = offset.min(self.row_count);
        let end = start.saturating_add(limit).min(self.row_count);
        let columns = if selected_columns.is_empty() {
            (0..self.columns.len()).collect::<Vec<_>>()
        } else {
            let mut seen = HashSet::new();
            let mut indexes = Vec::new();
            indexes
                .try_reserve_exact(selected_columns.len())
                .map_err(|_| DataError::AllocationFailed)?;
            for selected in selected_columns {
                if !seen.insert(*selected) {
                    return Err(DataError::DuplicateColumnSelection(*selected));
                }
                let index = usize::try_from(*selected).map_err(|_| DataError::UnknownColumn {
                    index: *selected,
                    column_count: self.columns.len(),
                })?;
                if index >= self.columns.len() {
                    return Err(DataError::UnknownColumn {
                        index: *selected,
                        column_count: self.columns.len(),
                    });
                }
                indexes.push(index);
            }
            indexes
        };

        let mut window_columns = Vec::new();
        window_columns
            .try_reserve_exact(columns.len())
            .map_err(|_| DataError::AllocationFailed)?;
        for index in columns {
            let column = &self.columns[index];
            let mut values = Vec::new();
            let mut user_missing_flags = Vec::new();
            values
                .try_reserve_exact(end - start)
                .map_err(|_| DataError::AllocationFailed)?;
            user_missing_flags
                .try_reserve_exact(end - start)
                .map_err(|_| DataError::AllocationFailed)?;
            for row in start..end {
                let value = column.data.value_at(row);
                let is_user_missing = value
                    .as_ref()
                    .is_some_and(|value| column.user_missing.contains(value));
                values.push(value);
                user_missing_flags.push(is_user_missing);
            }
            window_columns.push(WindowColumn {
                index: index as u32,
                name: column.name.clone(),
                data_type: column.data_type(),
                values,
                user_missing_flags,
            });
        }

        Ok(RowsWindow {
            dataset_id: self.dataset_id.clone(),
            revision: self.revision,
            offset: u64::try_from(start).map_err(|_| DataError::OffsetTooLarge)?,
            row_count: end - start,
            columns: window_columns,
        })
    }

    /// Imports UTF-8 CSV or TSV text with an optional header row. Empty
    /// unquoted fields represent system missing; quoted empty strings remain
    /// concrete empty text values. Numeric-looking identifiers with leading
    /// zeroes stay text to avoid silently changing codes such as `0012`.
    pub fn from_delimited_text(
        dataset_id: impl Into<String>,
        name: impl Into<String>,
        input: &str,
        delimiter: char,
        has_header: bool,
    ) -> Result<Self, DataError> {
        let delimiter = match delimiter {
            ',' => b',',
            '\t' => b'\t',
            other => return Err(DataError::InvalidDelimitedDelimiter(other)),
        };
        let input = input.strip_prefix('\u{feff}').unwrap_or(input);
        let records = parse_delimited_records(input, delimiter)?;
        if records.is_empty() {
            return Err(DataError::EmptyDelimitedInput);
        }

        let data_start = if has_header { 1 } else { 0 };
        let names = if has_header {
            records[0]
                .iter()
                .map(|field| field.value.clone())
                .collect::<Vec<_>>()
        } else {
            (0..records[0].len())
                .map(|index| format!("column_{}", index + 1))
                .collect::<Vec<_>>()
        };
        if names.is_empty() {
            return Err(DataError::NoDelimitedColumns);
        }

        let row_count = records.len() - data_start;
        for (offset, record) in records[data_start..].iter().enumerate() {
            if record.len() != names.len() {
                return Err(DataError::InconsistentDelimitedRecord {
                    record: data_start + offset + 1,
                    expected: names.len(),
                    actual: record.len(),
                });
            }
        }

        let mut column_fields = Vec::new();
        column_fields
            .try_reserve_exact(names.len())
            .map_err(|_| DataError::AllocationFailed)?;
        for _ in &names {
            let mut fields = Vec::new();
            fields
                .try_reserve_exact(row_count)
                .map_err(|_| DataError::AllocationFailed)?;
            column_fields.push(fields);
        }
        for record in records.into_iter().skip(data_start) {
            for (column, field) in column_fields.iter_mut().zip(record) {
                column.push(field);
            }
        }

        let mut columns = Vec::new();
        columns
            .try_reserve_exact(names.len())
            .map_err(|_| DataError::AllocationFailed)?;
        for (name, fields) in names.into_iter().zip(column_fields) {
            columns.push(infer_delimited_column(name, fields)?);
        }

        Self::new(dataset_id, name, row_count, columns)
    }

    /// Serializes a dataset as UTF-8 CSV or TSV with CRLF record separators.
    /// CSV cannot preserve variable labels, measures, or date storage types;
    /// callers that require those metadata should use a richer project codec.
    pub fn to_delimited_text(&self, delimiter: char) -> Result<String, DataError> {
        let delimiter = match delimiter {
            ',' => b',',
            '\t' => b'\t',
            other => return Err(DataError::InvalidDelimitedDelimiter(other)),
        };
        if self.columns.is_empty() {
            return Err(DataError::NoDelimitedColumns);
        }

        let mut output = String::new();
        for (index, column) in self.columns.iter().enumerate() {
            if index > 0 {
                output.push(char::from(delimiter));
            }
            append_delimited_field(&mut output, column.name(), delimiter);
        }
        output.push_str("\r\n");

        for row in 0..self.row_count {
            for (index, column) in self.columns.iter().enumerate() {
                if index > 0 {
                    output.push(char::from(delimiter));
                }
                if let Some(value) = column.data.value_at(row) {
                    let text = delimited_value_text(&value);
                    append_delimited_field(&mut output, &text, delimiter);
                }
            }
            output.push_str("\r\n");
        }
        Ok(output)
    }
}

fn try_clone_u32s(values: &[u32]) -> Result<Vec<u32>, DataError> {
    let mut cloned = Vec::new();
    cloned
        .try_reserve_exact(values.len())
        .map_err(|_| DataError::AllocationFailed)?;
    cloned.extend_from_slice(values);
    Ok(cloned)
}

fn validate_split_column_indexes(columns: &[u32], column_count: usize) -> Result<(), DataError> {
    if columns.len() > MAX_SPLIT_COLUMNS {
        return Err(DataError::TooManySplitColumns {
            limit: MAX_SPLIT_COLUMNS,
        });
    }
    let mut seen = HashSet::new();
    seen.try_reserve(columns.len())
        .map_err(|_| DataError::AllocationFailed)?;
    for &index in columns {
        let index_usize =
            usize::try_from(index).map_err(|_| DataError::InvalidSplitColumnIndex {
                index,
                column_count,
            })?;
        if index_usize >= column_count {
            return Err(DataError::InvalidSplitColumnIndex {
                index,
                column_count,
            });
        }
        if !seen.insert(index) {
            return Err(DataError::DuplicateSplitColumnIndex(index));
        }
    }
    Ok(())
}

fn validate_weight_column_in_restored_columns(
    current_columns: &[Column],
    index: usize,
    restored_columns: &[Column],
    weight_column: Option<u32>,
    resulting_column_count: usize,
) -> Result<(), DataError> {
    let Some(weight_index) = weight_column else {
        return Ok(());
    };
    let weight_index_usize =
        usize::try_from(weight_index).map_err(|_| DataError::InvalidWeightColumnIndex {
            index: weight_index,
            column_count: resulting_column_count,
        })?;
    if weight_index_usize >= resulting_column_count {
        return Err(DataError::InvalidWeightColumnIndex {
            index: weight_index,
            column_count: resulting_column_count,
        });
    }
    let restored_end = index
        .checked_add(restored_columns.len())
        .ok_or(DataError::TooManyColumns)?;
    let column = if weight_index_usize < index {
        current_columns.get(weight_index_usize)
    } else if weight_index_usize < restored_end {
        restored_columns.get(weight_index_usize - index)
    } else {
        current_columns.get(weight_index_usize - restored_columns.len())
    }
    .ok_or(DataError::InvalidWeightColumnIndex {
        index: weight_index,
        column_count: resulting_column_count,
    })?;
    validate_frequency_weight_column(column)
}

fn apply_permutation_to_slice<T>(values: &mut [T], permutation: &[usize], visited: &mut [bool]) {
    for start in 0..permutation.len() {
        if visited[start] {
            continue;
        }
        let mut current = start;
        loop {
            visited[current] = true;
            let next = permutation[current];
            if next == start {
                break;
            }
            values.swap(current, next);
            current = next;
        }
    }
}

fn invert_row_permutation(
    permutation: &[usize],
    row_count: usize,
) -> Result<Vec<usize>, DataError> {
    if permutation.len() != row_count {
        return Err(DataError::InvalidRowPermutation {
            row_count,
            reason: "length does not match row count",
        });
    }
    let mut inverse = Vec::new();
    inverse
        .try_reserve_exact(row_count)
        .map_err(|_| DataError::AllocationFailed)?;
    inverse.resize(row_count, usize::MAX);
    for (new_row, &old_row) in permutation.iter().enumerate() {
        if old_row >= row_count {
            return Err(DataError::InvalidRowPermutation {
                row_count,
                reason: "row index is out of range",
            });
        }
        if inverse[old_row] != usize::MAX {
            return Err(DataError::InvalidRowPermutation {
                row_count,
                reason: "row index is duplicated",
            });
        }
        inverse[old_row] = new_row;
    }
    Ok(inverse)
}

#[derive(Debug)]
enum HistoryPatch {
    SetMeasure {
        column: String,
        measure: Measure,
    },
    SetValueLabels {
        column: String,
        labels: BTreeMap<String, String>,
    },
    SetUserMissing {
        column: String,
        values: Vec<Value>,
    },
    EditCell {
        column: String,
        row: usize,
        value: Option<Value>,
    },
    RenameColumn {
        column: String,
        new_name: String,
    },
    RestoreColumn {
        index: usize,
        column: Column,
        split_columns: Vec<u32>,
        weight_column: Option<u32>,
    },
    RestoreColumns {
        index: usize,
        columns: Vec<Column>,
        split_columns: Vec<u32>,
        weight_column: Option<u32>,
    },
    DropColumnAt {
        index: usize,
    },
    DropColumnsAt {
        index: usize,
        count: usize,
    },
    ReorderRows {
        permutation: Vec<usize>,
    },
    SetFilter {
        mask: Option<Vec<bool>>,
    },
    SetSplitColumns {
        columns: Vec<u32>,
    },
    SetWeightColumn {
        column: Option<u32>,
    },
}

impl Dataset {
    fn next_revision(&self) -> Result<u64, DataError> {
        self.revision
            .checked_add(1)
            .ok_or(DataError::RevisionOverflow)
    }

    fn named_column_index(&self, name: &str) -> Result<usize, DataError> {
        self.columns
            .iter()
            .position(|column| column.name == name)
            .ok_or_else(|| DataError::UnknownColumnName(name.to_owned()))
    }

    fn split_columns_after_drop(&self, index: usize, count: usize) -> Result<Vec<u32>, DataError> {
        let end = index.checked_add(count).ok_or(DataError::TooManyColumns)?;
        if count == 0 || end > self.columns.len() {
            return Err(DataError::InvalidColumnPosition {
                index: end,
                column_count: self.columns.len(),
            });
        }
        let mut split_columns = Vec::new();
        split_columns
            .try_reserve_exact(self.split_columns.len())
            .map_err(|_| DataError::AllocationFailed)?;
        for &split_index in &self.split_columns {
            let split_index_usize =
                usize::try_from(split_index).map_err(|_| DataError::InvalidSplitColumnIndex {
                    index: split_index,
                    column_count: self.columns.len(),
                })?;
            if split_index_usize < index {
                split_columns.push(split_index);
            } else if split_index_usize >= end {
                let adjusted = split_index_usize - count;
                split_columns.push(u32::try_from(adjusted).map_err(|_| DataError::TooManyColumns)?);
            }
        }
        Ok(split_columns)
    }

    fn filter_group_mask(
        &self,
        logic: FilterLogic,
        predicates: &[FilterPredicate],
    ) -> Result<Vec<bool>, DataError> {
        if !(2..=MAX_FILTER_PREDICATES).contains(&predicates.len()) {
            return Err(DataError::InvalidFilterPredicateCount {
                count: predicates.len(),
                min: 2,
                max: MAX_FILTER_PREDICATES,
            });
        }

        let mut columns = Vec::new();
        columns
            .try_reserve_exact(predicates.len())
            .map_err(|_| DataError::AllocationFailed)?;
        for predicate in predicates {
            let column = self
                .column(&predicate.column)
                .ok_or_else(|| DataError::UnknownColumnName(predicate.column.clone()))?;
            if predicate.comparison.requires_value() != predicate.value.is_some() {
                return Err(DataError::InvalidFilterValue {
                    column: predicate.column.clone(),
                    reason: if predicate.comparison.requires_value() {
                        "comparison requires a typed value"
                    } else {
                        "missingness comparison does not accept a value"
                    },
                });
            }
            if let Some(value) = &predicate.value {
                if value.data_type() != column.data_type() {
                    return Err(DataError::ValueTypeMismatch {
                        column: predicate.column.clone(),
                        expected: column.data_type(),
                        actual: value.data_type(),
                    });
                }
                if !value.is_finite() {
                    return Err(DataError::NonFiniteNumber {
                        column: predicate.column.clone(),
                        row: 0,
                    });
                }
            }
            columns.push((column, predicate));
        }

        let mut mask = Vec::new();
        mask.try_reserve_exact(self.row_count)
            .map_err(|_| DataError::AllocationFailed)?;
        for row in 0..self.row_count {
            let selected = match logic {
                FilterLogic::And => columns.iter().all(|(column, predicate)| {
                    column.matches_filter(row, predicate.comparison, predicate.value.as_ref())
                }),
                FilterLogic::Or => columns.iter().any(|(column, predicate)| {
                    column.matches_filter(row, predicate.comparison, predicate.value.as_ref())
                }),
            };
            mask.push(selected);
        }
        Ok(mask)
    }

    fn weight_column_after_drop(
        &self,
        index: usize,
        count: usize,
    ) -> Result<Option<u32>, DataError> {
        let end = index.checked_add(count).ok_or(DataError::TooManyColumns)?;
        if count == 0 || end > self.columns.len() {
            return Err(DataError::InvalidColumnPosition {
                index: end,
                column_count: self.columns.len(),
            });
        }
        let Some(weight_column) = self.weight_column else {
            return Ok(None);
        };
        let weight_index =
            usize::try_from(weight_column).map_err(|_| DataError::InvalidWeightColumnIndex {
                index: weight_column,
                column_count: self.columns.len(),
            })?;
        if weight_index >= self.columns.len() {
            return Err(DataError::InvalidWeightColumnIndex {
                index: weight_column,
                column_count: self.columns.len(),
            });
        }
        if weight_index < index {
            Ok(Some(weight_column))
        } else if weight_index >= end {
            let adjusted = weight_index - count;
            Ok(Some(
                u32::try_from(adjusted).map_err(|_| DataError::TooManyColumns)?,
            ))
        } else {
            Ok(None)
        }
    }

    fn apply_operation(&mut self, operation: DatasetOperation) -> Result<HistoryPatch, DataError> {
        match operation {
            DatasetOperation::AddColumn { column } => {
                if column.data.len() != self.row_count {
                    return Err(DataError::InconsistentRowCount {
                        column: column.name.clone(),
                        expected: self.row_count,
                        actual: column.data.len(),
                    });
                }
                if self
                    .columns
                    .iter()
                    .any(|existing| existing.name == column.name)
                {
                    return Err(DataError::DuplicateColumnName(column.name));
                }
                if self.columns.len() >= u32::MAX as usize {
                    return Err(DataError::TooManyColumns);
                }
                self.columns
                    .try_reserve(1)
                    .map_err(|_| DataError::AllocationFailed)?;
                let index = self.columns.len();
                self.columns.push(column);
                Ok(HistoryPatch::DropColumnAt { index })
            }
            DatasetOperation::AddColumns { columns } => {
                if columns.is_empty() {
                    return Err(DataError::EmptyColumnBatch);
                }
                let resulting_count = self
                    .columns
                    .len()
                    .checked_add(columns.len())
                    .ok_or(DataError::TooManyColumns)?;
                if resulting_count > u32::MAX as usize {
                    return Err(DataError::TooManyColumns);
                }
                {
                    let mut names = HashSet::new();
                    names
                        .try_reserve(resulting_count)
                        .map_err(|_| DataError::AllocationFailed)?;
                    for existing in &self.columns {
                        names.insert(existing.name.as_str());
                    }
                    for column in &columns {
                        if column.data.len() != self.row_count {
                            return Err(DataError::InconsistentRowCount {
                                column: column.name.clone(),
                                expected: self.row_count,
                                actual: column.data.len(),
                            });
                        }
                        if !names.insert(column.name.as_str()) {
                            return Err(DataError::DuplicateColumnName(column.name.clone()));
                        }
                    }
                }
                self.columns
                    .try_reserve_exact(columns.len())
                    .map_err(|_| DataError::AllocationFailed)?;
                let index = self.columns.len();
                let count = columns.len();
                self.columns.extend(columns);
                Ok(HistoryPatch::DropColumnsAt { index, count })
            }
            DatasetOperation::SetMeasure { column, measure } => {
                let index = self.named_column_index(&column)?;
                let previous = std::mem::replace(&mut self.columns[index].measure, measure);
                Ok(HistoryPatch::SetMeasure {
                    column,
                    measure: previous,
                })
            }
            DatasetOperation::SetValueLabels { column, labels } => {
                let index = self.named_column_index(&column)?;
                let previous = std::mem::replace(&mut self.columns[index].value_labels, labels);
                Ok(HistoryPatch::SetValueLabels {
                    column,
                    labels: previous,
                })
            }
            DatasetOperation::SetUserMissing { column, values } => {
                let index = self.named_column_index(&column)?;
                let previous = self.columns[index].replace_user_missing(values)?;
                if self.weight_column == u32::try_from(index).ok() {
                    if let Err(error) = validate_frequency_weight_column(&self.columns[index]) {
                        self.columns[index].user_missing = previous;
                        return Err(error);
                    }
                }
                Ok(HistoryPatch::SetUserMissing {
                    column,
                    values: previous,
                })
            }
            DatasetOperation::EditCell { column, row, value } => {
                let index = self.named_column_index(&column)?;
                let previous = self.columns[index].replace_value(row, &value)?;
                if self.weight_column == u32::try_from(index).ok() {
                    if let Err(error) = validate_frequency_weight_column(&self.columns[index]) {
                        self.columns[index].replace_value(row, &previous)?;
                        return Err(error);
                    }
                }
                Ok(HistoryPatch::EditCell {
                    column,
                    row,
                    value: previous,
                })
            }
            DatasetOperation::RenameColumn { column, new_name } => {
                if new_name.trim().is_empty() {
                    return Err(DataError::EmptyColumnName);
                }
                let index = self.named_column_index(&column)?;
                if self
                    .columns
                    .iter()
                    .enumerate()
                    .any(|(candidate, item)| candidate != index && item.name == new_name)
                {
                    return Err(DataError::DuplicateColumnName(new_name));
                }
                let inverse_column = new_name.clone();
                let previous = std::mem::replace(&mut self.columns[index].name, new_name);
                Ok(HistoryPatch::RenameColumn {
                    column: inverse_column,
                    new_name: previous,
                })
            }
            DatasetOperation::DropColumn { column } => {
                let index = self.named_column_index(&column)?;
                let previous_split_columns = try_clone_u32s(&self.split_columns)?;
                let next_split_columns = self.split_columns_after_drop(index, 1)?;
                let previous_weight_column = self.weight_column;
                let next_weight_column = self.weight_column_after_drop(index, 1)?;
                let removed = self.columns.remove(index);
                self.split_columns = next_split_columns;
                self.weight_column = next_weight_column;
                Ok(HistoryPatch::RestoreColumn {
                    index,
                    column: removed,
                    split_columns: previous_split_columns,
                    weight_column: previous_weight_column,
                })
            }
            DatasetOperation::SortRows { column, descending } => {
                let permutation = self.sorted_row_permutation(&column, descending)?;
                let inverse = invert_row_permutation(&permutation, self.row_count)?;
                self.apply_row_permutation(&permutation)?;
                Ok(HistoryPatch::ReorderRows {
                    permutation: inverse,
                })
            }
            DatasetOperation::SortRowsBy { keys } => {
                let permutation = self.sorted_row_permutation_by(&keys)?;
                let inverse = invert_row_permutation(&permutation, self.row_count)?;
                self.apply_row_permutation(&permutation)?;
                Ok(HistoryPatch::ReorderRows {
                    permutation: inverse,
                })
            }
            DatasetOperation::SetFilter {
                column,
                comparison,
                value,
            } => {
                let index = self.named_column_index(&column)?;
                let mask = {
                    let source = &self.columns[index];
                    if comparison.requires_value() != value.is_some() {
                        return Err(DataError::InvalidFilterValue {
                            column,
                            reason: if comparison.requires_value() {
                                "comparison requires a typed value"
                            } else {
                                "missingness comparison does not accept a value"
                            },
                        });
                    }
                    if let Some(value) = &value {
                        if value.data_type() != source.data_type() {
                            return Err(DataError::ValueTypeMismatch {
                                column,
                                expected: source.data_type(),
                                actual: value.data_type(),
                            });
                        }
                        if !value.is_finite() {
                            return Err(DataError::NonFiniteNumber { column, row: 0 });
                        }
                    }
                    let mut mask = Vec::new();
                    mask.try_reserve_exact(self.row_count)
                        .map_err(|_| DataError::AllocationFailed)?;
                    for row in 0..self.row_count {
                        mask.push(source.matches_filter(row, comparison, value.as_ref()));
                    }
                    mask
                };
                let previous = self.filter_mask.replace(mask);
                Ok(HistoryPatch::SetFilter { mask: previous })
            }
            DatasetOperation::SetFilterGroup { logic, predicates } => {
                let mask = self.filter_group_mask(logic, &predicates)?;
                let previous = self.filter_mask.replace(mask);
                Ok(HistoryPatch::SetFilter { mask: previous })
            }
            DatasetOperation::ClearFilter => {
                let previous = self.filter_mask.take().ok_or(DataError::NoActiveFilter)?;
                Ok(HistoryPatch::SetFilter {
                    mask: Some(previous),
                })
            }
            DatasetOperation::SetSplitColumns { columns } => {
                if columns.len() > MAX_SPLIT_COLUMNS {
                    return Err(DataError::TooManySplitColumns {
                        limit: MAX_SPLIT_COLUMNS,
                    });
                }
                let mut indexes = Vec::new();
                indexes
                    .try_reserve_exact(columns.len())
                    .map_err(|_| DataError::AllocationFailed)?;
                let mut seen = HashSet::new();
                seen.try_reserve(columns.len())
                    .map_err(|_| DataError::AllocationFailed)?;
                for name in &columns {
                    let index = self.named_column_index(name)?;
                    if !seen.insert(index) {
                        return Err(DataError::DuplicateSplitColumn(name.clone()));
                    }
                    indexes.push(u32::try_from(index).map_err(|_| DataError::TooManyColumns)?);
                }
                let previous = std::mem::replace(&mut self.split_columns, indexes);
                Ok(HistoryPatch::SetSplitColumns { columns: previous })
            }
            DatasetOperation::SetWeightColumn { column } => {
                let index = match column {
                    Some(name) => {
                        if name.trim().is_empty() {
                            return Err(DataError::EmptyColumnName);
                        }
                        let index = self.named_column_index(&name)?;
                        validate_frequency_weight_column(&self.columns[index])?;
                        Some(u32::try_from(index).map_err(|_| DataError::TooManyColumns)?)
                    }
                    None => None,
                };
                let previous = std::mem::replace(&mut self.weight_column, index);
                Ok(HistoryPatch::SetWeightColumn { column: previous })
            }
        }
    }

    fn apply_history_patch(
        &mut self,
        patch: HistoryPatch,
    ) -> Result<HistoryPatch, (Box<HistoryPatch>, DataError)> {
        match patch {
            HistoryPatch::SetMeasure { column, measure } => {
                let index = match self.columns.iter().position(|item| item.name == column) {
                    Some(index) => index,
                    None => {
                        let error = DataError::UnknownColumnName(column.clone());
                        return Err((
                            Box::new(HistoryPatch::SetMeasure { column, measure }),
                            error,
                        ));
                    }
                };
                let previous = std::mem::replace(&mut self.columns[index].measure, measure);
                Ok(HistoryPatch::SetMeasure {
                    column,
                    measure: previous,
                })
            }
            HistoryPatch::SetValueLabels { column, labels } => {
                let index = match self.columns.iter().position(|item| item.name == column) {
                    Some(index) => index,
                    None => {
                        let error = DataError::UnknownColumnName(column.clone());
                        return Err((
                            Box::new(HistoryPatch::SetValueLabels { column, labels }),
                            error,
                        ));
                    }
                };
                let previous = std::mem::replace(&mut self.columns[index].value_labels, labels);
                Ok(HistoryPatch::SetValueLabels {
                    column,
                    labels: previous,
                })
            }
            HistoryPatch::SetUserMissing { column, values } => {
                let index = match self.columns.iter().position(|item| item.name == column) {
                    Some(index) => index,
                    None => {
                        let error = DataError::UnknownColumnName(column.clone());
                        return Err((
                            Box::new(HistoryPatch::SetUserMissing { column, values }),
                            error,
                        ));
                    }
                };
                if let Err(error) = self.columns[index].validate_user_missing(&values) {
                    return Err((
                        Box::new(HistoryPatch::SetUserMissing { column, values }),
                        error,
                    ));
                }
                let previous = std::mem::replace(&mut self.columns[index].user_missing, values);
                if self.weight_column == u32::try_from(index).ok() {
                    if let Err(error) = validate_frequency_weight_column(&self.columns[index]) {
                        let rejected_values =
                            std::mem::replace(&mut self.columns[index].user_missing, previous);
                        return Err((
                            Box::new(HistoryPatch::SetUserMissing {
                                column,
                                values: rejected_values,
                            }),
                            error,
                        ));
                    }
                }
                Ok(HistoryPatch::SetUserMissing {
                    column,
                    values: previous,
                })
            }
            HistoryPatch::EditCell { column, row, value } => {
                let index = match self.columns.iter().position(|item| item.name == column) {
                    Some(index) => index,
                    None => {
                        let error = DataError::UnknownColumnName(column.clone());
                        return Err((
                            Box::new(HistoryPatch::EditCell { column, row, value }),
                            error,
                        ));
                    }
                };
                let previous = match self.columns[index].replace_value(row, &value) {
                    Ok(previous) => previous,
                    Err(error) => {
                        return Err((
                            Box::new(HistoryPatch::EditCell { column, row, value }),
                            error,
                        ))
                    }
                };
                if self.weight_column == u32::try_from(index).ok() {
                    if let Err(error) = validate_frequency_weight_column(&self.columns[index]) {
                        let rejected_value = self.columns[index]
                            .replace_value(row, &previous)
                            .expect("restoring a valid prior cell must succeed");
                        return Err((
                            Box::new(HistoryPatch::EditCell {
                                column,
                                row,
                                value: rejected_value,
                            }),
                            error,
                        ));
                    }
                }
                Ok(HistoryPatch::EditCell {
                    column,
                    row,
                    value: previous,
                })
            }
            HistoryPatch::RenameColumn { column, new_name } => {
                if new_name.trim().is_empty() {
                    return Err((
                        Box::new(HistoryPatch::RenameColumn { column, new_name }),
                        DataError::EmptyColumnName,
                    ));
                }
                let index = match self.columns.iter().position(|item| item.name == column) {
                    Some(index) => index,
                    None => {
                        let error = DataError::UnknownColumnName(column.clone());
                        return Err((
                            Box::new(HistoryPatch::RenameColumn { column, new_name }),
                            error,
                        ));
                    }
                };
                if self
                    .columns
                    .iter()
                    .enumerate()
                    .any(|(candidate, item)| candidate != index && item.name == new_name)
                {
                    let error = DataError::DuplicateColumnName(new_name.clone());
                    return Err((
                        Box::new(HistoryPatch::RenameColumn { column, new_name }),
                        error,
                    ));
                }
                let inverse_column = new_name.clone();
                let previous = std::mem::replace(&mut self.columns[index].name, new_name);
                Ok(HistoryPatch::RenameColumn {
                    column: inverse_column,
                    new_name: previous,
                })
            }
            HistoryPatch::RestoreColumn {
                index,
                column,
                split_columns,
                weight_column,
            } => {
                if index > self.columns.len() {
                    let error = DataError::InvalidColumnPosition {
                        index,
                        column_count: self.columns.len(),
                    };
                    return Err((
                        Box::new(HistoryPatch::RestoreColumn {
                            index,
                            column,
                            split_columns,
                            weight_column,
                        }),
                        error,
                    ));
                }
                if self
                    .columns
                    .iter()
                    .any(|existing| existing.name == column.name)
                {
                    let error = DataError::DuplicateColumnName(column.name.clone());
                    return Err((
                        Box::new(HistoryPatch::RestoreColumn {
                            index,
                            column,
                            split_columns,
                            weight_column,
                        }),
                        error,
                    ));
                }
                let resulting_count = match self.columns.len().checked_add(1) {
                    Some(count) if count <= u32::MAX as usize => count,
                    _ => {
                        return Err((
                            Box::new(HistoryPatch::RestoreColumn {
                                index,
                                column,
                                split_columns,
                                weight_column,
                            }),
                            DataError::TooManyColumns,
                        ));
                    }
                };
                if let Err(error) = validate_split_column_indexes(&split_columns, resulting_count) {
                    return Err((
                        Box::new(HistoryPatch::RestoreColumn {
                            index,
                            column,
                            split_columns,
                            weight_column,
                        }),
                        error,
                    ));
                }
                if let Err(error) = validate_weight_column_in_restored_columns(
                    &self.columns,
                    index,
                    std::slice::from_ref(&column),
                    weight_column,
                    resulting_count,
                ) {
                    return Err((
                        Box::new(HistoryPatch::RestoreColumn {
                            index,
                            column,
                            split_columns,
                            weight_column,
                        }),
                        error,
                    ));
                }
                if column.data.len() != self.row_count {
                    let error = DataError::InconsistentRowCount {
                        column: column.name.clone(),
                        expected: self.row_count,
                        actual: column.data.len(),
                    };
                    return Err((
                        Box::new(HistoryPatch::RestoreColumn {
                            index,
                            column,
                            split_columns,
                            weight_column,
                        }),
                        error,
                    ));
                }
                if self.columns.try_reserve(1).is_err() {
                    return Err((
                        Box::new(HistoryPatch::RestoreColumn {
                            index,
                            column,
                            split_columns,
                            weight_column,
                        }),
                        DataError::AllocationFailed,
                    ));
                }
                self.columns.insert(index, column);
                self.split_columns = split_columns;
                self.weight_column = weight_column;
                Ok(HistoryPatch::DropColumnAt { index })
            }
            HistoryPatch::RestoreColumns {
                index,
                columns,
                split_columns,
                weight_column,
            } => {
                if index > self.columns.len() {
                    let error = DataError::InvalidColumnPosition {
                        index,
                        column_count: self.columns.len(),
                    };
                    return Err((
                        Box::new(HistoryPatch::RestoreColumns {
                            index,
                            columns,
                            split_columns,
                            weight_column,
                        }),
                        error,
                    ));
                }
                if columns.is_empty() {
                    return Err((
                        Box::new(HistoryPatch::RestoreColumns {
                            index,
                            columns,
                            split_columns,
                            weight_column,
                        }),
                        DataError::EmptyColumnBatch,
                    ));
                }
                let resulting_count = match self.columns.len().checked_add(columns.len()) {
                    Some(count) if count <= u32::MAX as usize => count,
                    _ => {
                        return Err((
                            Box::new(HistoryPatch::RestoreColumns {
                                index,
                                columns,
                                split_columns,
                                weight_column,
                            }),
                            DataError::TooManyColumns,
                        ));
                    }
                };
                let validation = (|| {
                    validate_split_column_indexes(&split_columns, resulting_count)?;
                    validate_weight_column_in_restored_columns(
                        &self.columns,
                        index,
                        &columns,
                        weight_column,
                        resulting_count,
                    )?;
                    let mut names = HashSet::new();
                    names
                        .try_reserve(resulting_count)
                        .map_err(|_| DataError::AllocationFailed)?;
                    for existing in &self.columns {
                        names.insert(existing.name.as_str());
                    }
                    for column in &columns {
                        if column.data.len() != self.row_count {
                            return Err(DataError::InconsistentRowCount {
                                column: column.name.clone(),
                                expected: self.row_count,
                                actual: column.data.len(),
                            });
                        }
                        if !names.insert(column.name.as_str()) {
                            return Err(DataError::DuplicateColumnName(column.name.clone()));
                        }
                    }
                    Ok(())
                })();
                if let Err(error) = validation {
                    return Err((
                        Box::new(HistoryPatch::RestoreColumns {
                            index,
                            columns,
                            split_columns,
                            weight_column,
                        }),
                        error,
                    ));
                }
                if self.columns.try_reserve_exact(columns.len()).is_err() {
                    return Err((
                        Box::new(HistoryPatch::RestoreColumns {
                            index,
                            columns,
                            split_columns,
                            weight_column,
                        }),
                        DataError::AllocationFailed,
                    ));
                }
                let count = columns.len();
                for (offset, column) in columns.into_iter().enumerate() {
                    self.columns.insert(index + offset, column);
                }
                self.split_columns = split_columns;
                self.weight_column = weight_column;
                Ok(HistoryPatch::DropColumnsAt { index, count })
            }
            HistoryPatch::DropColumnsAt { index, count } => {
                let Some(end) = index.checked_add(count) else {
                    return Err((
                        Box::new(HistoryPatch::DropColumnsAt { index, count }),
                        DataError::TooManyColumns,
                    ));
                };
                if count == 0 {
                    return Err((
                        Box::new(HistoryPatch::DropColumnsAt { index, count }),
                        DataError::EmptyColumnBatch,
                    ));
                }
                if end > self.columns.len() {
                    let error = DataError::InvalidColumnPosition {
                        index: end,
                        column_count: self.columns.len(),
                    };
                    return Err((
                        Box::new(HistoryPatch::DropColumnsAt { index, count }),
                        error,
                    ));
                }
                let previous_split_columns = match try_clone_u32s(&self.split_columns) {
                    Ok(columns) => columns,
                    Err(error) => {
                        return Err((
                            Box::new(HistoryPatch::DropColumnsAt { index, count }),
                            error,
                        ));
                    }
                };
                let next_split_columns = match self.split_columns_after_drop(index, count) {
                    Ok(columns) => columns,
                    Err(error) => {
                        return Err((
                            Box::new(HistoryPatch::DropColumnsAt { index, count }),
                            error,
                        ));
                    }
                };
                let next_weight_column = match self.weight_column_after_drop(index, count) {
                    Ok(column) => column,
                    Err(error) => {
                        return Err((
                            Box::new(HistoryPatch::DropColumnsAt { index, count }),
                            error,
                        ));
                    }
                };
                let previous_weight_column = self.weight_column;
                let mut columns = Vec::new();
                if columns.try_reserve_exact(count).is_err() {
                    return Err((
                        Box::new(HistoryPatch::DropColumnsAt { index, count }),
                        DataError::AllocationFailed,
                    ));
                }
                columns.extend(self.columns.drain(index..end));
                self.split_columns = next_split_columns;
                self.weight_column = next_weight_column;
                Ok(HistoryPatch::RestoreColumns {
                    index,
                    columns,
                    split_columns: previous_split_columns,
                    weight_column: previous_weight_column,
                })
            }
            HistoryPatch::DropColumnAt { index } => {
                if index >= self.columns.len() {
                    let error = DataError::InvalidColumnPosition {
                        index,
                        column_count: self.columns.len(),
                    };
                    return Err((Box::new(HistoryPatch::DropColumnAt { index }), error));
                }
                let previous_split_columns = match try_clone_u32s(&self.split_columns) {
                    Ok(columns) => columns,
                    Err(error) => {
                        return Err((Box::new(HistoryPatch::DropColumnAt { index }), error));
                    }
                };
                let next_split_columns = match self.split_columns_after_drop(index, 1) {
                    Ok(columns) => columns,
                    Err(error) => {
                        return Err((Box::new(HistoryPatch::DropColumnAt { index }), error));
                    }
                };
                let next_weight_column = match self.weight_column_after_drop(index, 1) {
                    Ok(column) => column,
                    Err(error) => {
                        return Err((Box::new(HistoryPatch::DropColumnAt { index }), error));
                    }
                };
                let previous_weight_column = self.weight_column;
                let column = self.columns.remove(index);
                self.split_columns = next_split_columns;
                self.weight_column = next_weight_column;
                Ok(HistoryPatch::RestoreColumn {
                    index,
                    column,
                    split_columns: previous_split_columns,
                    weight_column: previous_weight_column,
                })
            }
            HistoryPatch::ReorderRows { permutation } => {
                let inverse = match invert_row_permutation(&permutation, self.row_count) {
                    Ok(inverse) => inverse,
                    Err(error) => {
                        return Err((Box::new(HistoryPatch::ReorderRows { permutation }), error));
                    }
                };
                if let Err(error) = self.apply_row_permutation(&permutation) {
                    return Err((Box::new(HistoryPatch::ReorderRows { permutation }), error));
                }
                Ok(HistoryPatch::ReorderRows {
                    permutation: inverse,
                })
            }
            HistoryPatch::SetFilter { mask } => {
                if let Some(mask_len) = mask
                    .as_ref()
                    .map(|mask| mask.len())
                    .filter(|mask_len| *mask_len != self.row_count)
                {
                    return Err((
                        Box::new(HistoryPatch::SetFilter { mask }),
                        DataError::InvalidFilterMaskLength {
                            row_count: self.row_count,
                            mask_len,
                        },
                    ));
                }
                let previous = std::mem::replace(&mut self.filter_mask, mask);
                Ok(HistoryPatch::SetFilter { mask: previous })
            }
            HistoryPatch::SetSplitColumns { columns } => {
                if let Err(error) = validate_split_column_indexes(&columns, self.columns.len()) {
                    return Err((Box::new(HistoryPatch::SetSplitColumns { columns }), error));
                }
                let previous = std::mem::replace(&mut self.split_columns, columns);
                Ok(HistoryPatch::SetSplitColumns { columns: previous })
            }
            HistoryPatch::SetWeightColumn { column } => {
                if let Some(index) = column {
                    let index_usize = match usize::try_from(index) {
                        Ok(index) if index < self.columns.len() => index,
                        _ => {
                            return Err((
                                Box::new(HistoryPatch::SetWeightColumn { column }),
                                DataError::InvalidWeightColumnIndex {
                                    index,
                                    column_count: self.columns.len(),
                                },
                            ));
                        }
                    };
                    if let Err(error) = validate_frequency_weight_column(&self.columns[index_usize])
                    {
                        return Err((Box::new(HistoryPatch::SetWeightColumn { column }), error));
                    }
                }
                let previous = std::mem::replace(&mut self.weight_column, column);
                Ok(HistoryPatch::SetWeightColumn { column: previous })
            }
        }
    }
}

/// A dataset plus a bounded, reversible history of supported mutation operations.
/// Every committed apply/undo/redo advances the visible revision monotonically.
#[derive(Debug)]
pub struct DatasetHistory {
    current: Dataset,
    undo: Vec<HistoryPatch>,
    redo: Vec<HistoryPatch>,
}

impl DatasetHistory {
    const MAX_HISTORY_DEPTH: usize = 32;

    pub fn new(dataset: Dataset) -> Self {
        Self {
            current: dataset,
            undo: Vec::new(),
            redo: Vec::new(),
        }
    }

    pub fn current_dataset(&self) -> &Dataset {
        &self.current
    }

    pub fn info(&self) -> DatasetInfo {
        let mut info = self.current.info();
        info.can_undo = !self.undo.is_empty();
        info.can_redo = !self.redo.is_empty();
        info
    }

    pub fn apply(&mut self, operation: DatasetOperation) -> Result<DatasetInfo, DataError> {
        let next_revision = self.current.next_revision()?;
        if self.undo.len() < Self::MAX_HISTORY_DEPTH {
            self.undo
                .try_reserve(1)
                .map_err(|_| DataError::AllocationFailed)?;
        }
        let next_snapshot_id = next_dataset_snapshot_id()?;
        let inverse = self.current.apply_operation(operation)?;
        self.current.revision = next_revision;
        self.current.snapshot_id = next_snapshot_id;
        if self.undo.len() == Self::MAX_HISTORY_DEPTH {
            self.undo.remove(0);
        }
        self.undo.push(inverse);
        self.redo.clear();
        Ok(self.info())
    }

    pub fn undo(&mut self) -> Result<DatasetInfo, DataError> {
        if self.undo.is_empty() {
            return Err(DataError::NoUndoAvailable);
        }
        let next_revision = self.current.next_revision()?;
        self.redo
            .try_reserve(1)
            .map_err(|_| DataError::AllocationFailed)?;
        let next_snapshot_id = next_dataset_snapshot_id()?;
        let patch = self.undo.pop().expect("checked non-empty undo history");
        match self.current.apply_history_patch(patch) {
            Ok(reverse) => {
                self.current.revision = next_revision;
                self.current.snapshot_id = next_snapshot_id;
                self.redo.push(reverse);
                Ok(self.info())
            }
            Err((patch, error)) => {
                self.undo.push(*patch);
                Err(error)
            }
        }
    }

    pub fn redo(&mut self) -> Result<DatasetInfo, DataError> {
        if self.redo.is_empty() {
            return Err(DataError::NoRedoAvailable);
        }
        let next_revision = self.current.next_revision()?;
        self.undo
            .try_reserve(1)
            .map_err(|_| DataError::AllocationFailed)?;
        let next_snapshot_id = next_dataset_snapshot_id()?;
        let patch = self.redo.pop().expect("checked non-empty redo history");
        match self.current.apply_history_patch(patch) {
            Ok(reverse) => {
                self.current.revision = next_revision;
                self.current.snapshot_id = next_snapshot_id;
                if self.undo.len() == Self::MAX_HISTORY_DEPTH {
                    self.undo.remove(0);
                }
                self.undo.push(reverse);
                Ok(self.info())
            }
            Err((patch, error)) => {
                self.redo.push(*patch);
                Err(error)
            }
        }
    }
}

#[derive(Debug, Clone, PartialEq)]
pub struct DatasetSplitGroups {
    /// Active split-variable names in request order.
    pub columns: Vec<String>,
    /// Groups sorted by their typed key tuple; source row order is kept inside each group.
    pub groups: Vec<DatasetSplitGroup>,
    source_dataset_id: String,
    source_revision: u64,
    source_row_count: usize,
    split_columns: Vec<u32>,
    /// Process-local guard against applying these row indices to a divergent clone.
    snapshot_id: u64,
}

#[derive(Debug, Clone, PartialEq)]
pub struct DatasetSplitGroup {
    /// One key per `DatasetSplitGroups::columns`; `None` represents system or user missing.
    values: Vec<Option<Value>>,
    /// Source row indices selected for this group, kept private and materialized on demand.
    rows: Vec<usize>,
}

impl DatasetSplitGroup {
    pub fn values(&self) -> &[Option<Value>] {
        &self.values
    }

    pub fn row_count(&self) -> usize {
        self.rows.len()
    }
}

#[derive(Debug, Clone, PartialEq)]
pub struct DatasetInfo {
    pub dataset_id: String,
    pub name: String,
    pub n_rows: usize,
    pub n_cols: usize,
    pub revision: u64,
    pub can_undo: bool,
    pub can_redo: bool,
    pub filter_active: bool,
    pub weight_col: Option<u32>,
    pub split_cols: Vec<u32>,
    pub columns: Vec<ColumnInfo>,
}

#[derive(Debug, Clone)]
struct SplitGroupRows {
    values: Vec<Option<Value>>,
    rows: Vec<usize>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
enum SplitValueKey<'a> {
    Missing,
    F64(u64),
    I64(i64),
    Str(&'a str),
    Bool(bool),
    Date(i32),
    DateTime(i64),
}

fn split_value_key_at_row<'a>(
    column: &'a Column,
    row: usize,
) -> Result<SplitValueKey<'a>, DataError> {
    if column.is_missing(row) {
        return Ok(SplitValueKey::Missing);
    }
    let row_count = column.data.len();
    let key = match &column.data {
        ColumnData::F64(values) => {
            let value = values
                .get(row)
                .and_then(Option::as_ref)
                .ok_or(DataError::UnknownRow { row, row_count })?;
            let bits = if *value == 0.0 {
                0.0_f64.to_bits()
            } else {
                value.to_bits()
            };
            SplitValueKey::F64(bits)
        }
        ColumnData::I64(values) => SplitValueKey::I64(
            *values
                .get(row)
                .and_then(Option::as_ref)
                .ok_or(DataError::UnknownRow { row, row_count })?,
        ),
        ColumnData::Str(values) => SplitValueKey::Str(
            values
                .get(row)
                .and_then(Option::as_ref)
                .ok_or(DataError::UnknownRow { row, row_count })?
                .as_str(),
        ),
        ColumnData::Bool(values) => SplitValueKey::Bool(
            *values
                .get(row)
                .and_then(Option::as_ref)
                .ok_or(DataError::UnknownRow { row, row_count })?,
        ),
        ColumnData::Date(values) => SplitValueKey::Date(
            *values
                .get(row)
                .and_then(Option::as_ref)
                .ok_or(DataError::UnknownRow { row, row_count })?,
        ),
        ColumnData::DateTime(values) => SplitValueKey::DateTime(
            *values
                .get(row)
                .and_then(Option::as_ref)
                .ok_or(DataError::UnknownRow { row, row_count })?,
        ),
    };
    Ok(key)
}

fn split_values_at_row(columns: &[&Column], row: usize) -> Result<Vec<Option<Value>>, DataError> {
    let mut values = Vec::new();
    values
        .try_reserve_exact(columns.len())
        .map_err(|_| DataError::AllocationFailed)?;
    for column in columns {
        if column.is_missing(row) {
            values.push(None);
            continue;
        }
        let row_count = column.data.len();
        let value = match &column.data {
            ColumnData::F64(values) => values.get(row).and_then(|value| *value).map(Value::F64),
            ColumnData::I64(values) => values.get(row).and_then(|value| *value).map(Value::I64),
            ColumnData::Str(values) => match values.get(row) {
                Some(Some(value)) => Some(Value::Str(try_clone_string(value)?)),
                _ => None,
            },
            ColumnData::Bool(values) => values.get(row).and_then(|value| *value).map(Value::Bool),
            ColumnData::Date(values) => values.get(row).and_then(|value| *value).map(Value::Date),
            ColumnData::DateTime(values) => values
                .get(row)
                .and_then(|value| *value)
                .map(Value::DateTime),
        }
        .ok_or(DataError::UnknownRow { row, row_count })?;
        values.push(Some(match value {
            Value::F64(number) if number.to_bits() == (-0.0_f64).to_bits() => Value::F64(0.0),
            value => value,
        }));
    }
    Ok(values)
}

fn try_clone_string(value: &str) -> Result<String, DataError> {
    let mut cloned = String::new();
    cloned
        .try_reserve_exact(value.len())
        .map_err(|_| DataError::AllocationFailed)?;
    cloned.push_str(value);
    Ok(cloned)
}

fn compare_split_values(left: &[Option<Value>], right: &[Option<Value>]) -> Ordering {
    for (left, right) in left.iter().zip(right) {
        let ordering = match (left, right) {
            (None, None) => Ordering::Equal,
            (None, Some(_)) => Ordering::Greater,
            (Some(_), None) => Ordering::Less,
            (Some(Value::F64(left)), Some(Value::F64(right))) => left.total_cmp(right),
            (Some(Value::I64(left)), Some(Value::I64(right))) => left.cmp(right),
            (Some(Value::Str(left)), Some(Value::Str(right))) => left.cmp(right),
            (Some(Value::Bool(left)), Some(Value::Bool(right))) => left.cmp(right),
            (Some(Value::Date(left)), Some(Value::Date(right))) => left.cmp(right),
            (Some(Value::DateTime(left)), Some(Value::DateTime(right))) => left.cmp(right),
            _ => Ordering::Equal,
        };
        if ordering != Ordering::Equal {
            return ordering;
        }
    }
    left.len().cmp(&right.len())
}

#[derive(Debug, Clone, PartialEq)]
pub struct ColumnInfo {
    pub index: u32,
    pub name: String,
    pub label: Option<String>,
    pub data_type: DataType,
    pub measure: Measure,
    pub value_labels: BTreeMap<String, String>,
    pub user_missing: Vec<Value>,
    pub n_missing: usize,
}

#[derive(Debug, Clone, PartialEq)]
pub struct RowsWindow {
    pub dataset_id: String,
    pub revision: u64,
    pub offset: u64,
    pub row_count: usize,
    pub columns: Vec<WindowColumn>,
}

#[derive(Debug, Clone, PartialEq)]
pub struct WindowColumn {
    pub index: u32,
    pub name: String,
    pub data_type: DataType,
    pub values: Vec<Option<Value>>,
    pub user_missing_flags: Vec<bool>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum DataError {
    EmptyDatasetId,
    EmptyDatasetName,
    EmptyColumnName,
    DuplicateColumnName(String),
    InconsistentRowCount {
        column: String,
        expected: usize,
        actual: usize,
    },
    UserMissingTypeMismatch {
        column: String,
        expected: DataType,
        actual: DataType,
    },
    NonFiniteNumber {
        column: String,
        row: usize,
    },
    UnknownColumn {
        index: u32,
        column_count: usize,
    },
    UnknownColumnName(String),
    UnknownRow {
        row: usize,
        row_count: usize,
    },
    ValueTypeMismatch {
        column: String,
        expected: DataType,
        actual: DataType,
    },
    InvalidColumnPosition {
        index: usize,
        column_count: usize,
    },
    NoUndoAvailable,
    NoRedoAvailable,
    NoActiveFilter,
    DuplicateSplitColumn(String),
    DuplicateSplitColumnIndex(u32),
    InvalidSplitColumnIndex {
        index: u32,
        column_count: usize,
    },
    TooManySplitColumns {
        limit: usize,
    },
    TooManySplitGroups {
        limit: usize,
    },
    InvalidSplitGroupIndex {
        index: usize,
        group_count: usize,
    },
    SplitGroupSnapshotMismatch,
    InvalidWeightColumnIndex {
        index: u32,
        column_count: usize,
    },
    InvalidWeightColumnType {
        column: String,
        actual: DataType,
    },
    InvalidFrequencyWeight {
        column: String,
        row: usize,
        reason: &'static str,
    },
    FrequencyWeightTotalExceeded {
        limit: u64,
    },
    Cancelled,
    InvalidFilterValue {
        column: String,
        reason: &'static str,
    },
    InvalidFilterMaskLength {
        row_count: usize,
        mask_len: usize,
    },
    InvalidFilterPredicateCount {
        count: usize,
        min: usize,
        max: usize,
    },
    InvalidSortKeyCount {
        count: usize,
        min: usize,
        max: usize,
    },
    DuplicateSortKey(String),
    RevisionOverflow,
    DuplicateColumnSelection(u32),
    InvalidRowPermutation {
        row_count: usize,
        reason: &'static str,
    },
    TooManyColumns,
    EmptyColumnBatch,
    OffsetTooLarge,
    LimitTooLarge,
    EmptyDelimitedInput,
    InvalidDelimitedDelimiter(char),
    MalformedDelimited {
        record: usize,
        field: usize,
        reason: &'static str,
    },
    InvalidDelimitedUtf8 {
        record: usize,
        field: usize,
    },
    InconsistentDelimitedRecord {
        record: usize,
        expected: usize,
        actual: usize,
    },
    NoDelimitedColumns,
    AllocationFailed,
}

impl Display for DataError {
    fn fmt(&self, f: &mut Formatter<'_>) -> fmt::Result {
        match self {
            Self::EmptyDatasetId => f.write_str("dataset id must not be empty"),
            Self::EmptyDatasetName => f.write_str("dataset name must not be empty"),
            Self::EmptyColumnName => f.write_str("column name must not be empty"),
            Self::DuplicateColumnName(name) => write!(f, "duplicate column name: {name}"),
            Self::InconsistentRowCount {
                column,
                expected,
                actual,
            } => write!(f, "column {column} has {actual} rows; expected {expected}"),
            Self::UserMissingTypeMismatch {
                column,
                expected,
                actual,
            } => write!(
                f,
                "user-missing value for {column} is {actual}; expected {expected}"
            ),
            Self::NonFiniteNumber { column, row } => {
                write!(f, "non-finite number in column {column} at row {row}")
            }
            Self::UnknownColumn {
                index,
                column_count,
            } => write!(
                f,
                "column index {index} is outside the {column_count} available columns"
            ),
            Self::UnknownColumnName(name) => write!(f, "column was not found: {name}"),
            Self::UnknownRow { row, row_count } => {
                write!(f, "row index {row} is outside the {row_count} dataset rows")
            }
            Self::ValueTypeMismatch {
                column,
                expected,
                actual,
            } => write!(
                f,
                "value for column {column} is {actual}; expected {expected}"
            ),
            Self::InvalidColumnPosition {
                index,
                column_count,
            } => write!(
                f,
                "column position {index} is outside the {column_count} available columns"
            ),
            Self::NoUndoAvailable => f.write_str("there is no dataset operation to undo"),
            Self::NoRedoAvailable => f.write_str("there is no dataset operation to redo"),
            Self::NoActiveFilter => f.write_str("there is no active case filter to clear"),
            Self::DuplicateSplitColumn(name) => {
                write!(f, "split column was selected more than once: {name}")
            }
            Self::DuplicateSplitColumnIndex(index) => {
                write!(f, "split column index {index} was selected more than once")
            }
            Self::InvalidSplitColumnIndex {
                index,
                column_count,
            } => write!(
                f,
                "split column index {index} is outside the {column_count} available columns"
            ),
            Self::TooManySplitColumns { limit } => {
                write!(f, "Split Group accepts at most {limit} columns")
            }
            Self::TooManySplitGroups { limit } => {
                write!(f, "Split Group emits at most {limit} groups per analysis")
            }
            Self::InvalidSplitGroupIndex { index, group_count } => write!(
                f,
                "split group index {index} is outside the {group_count} available groups"
            ),
            Self::SplitGroupSnapshotMismatch => {
                f.write_str("split groups do not belong to this dataset snapshot")
            }
            Self::InvalidWeightColumnIndex {
                index,
                column_count,
            } => write!(
                f,
                "weight column index {index} is outside the {column_count} available columns"
            ),
            Self::InvalidWeightColumnType { column, actual } => write!(
                f,
                "frequency weight column {column} is {actual}; expected f64 or i64"
            ),
            Self::InvalidFrequencyWeight {
                column,
                row,
                reason,
            } => write!(
                f,
                "invalid frequency weight in column {column} at row {row}: {reason}"
            ),
            Self::FrequencyWeightTotalExceeded { limit } => write!(
                f,
                "frequency weight total exceeds the supported exact-integer limit {limit}"
            ),
            Self::Cancelled => f.write_str("dataset operation was cancelled"),
            Self::InvalidFilterValue { column, reason } => {
                write!(f, "invalid filter for column {column}: {reason}")
            }
            Self::InvalidFilterMaskLength {
                row_count,
                mask_len,
            } => write!(
                f,
                "filter mask has {mask_len} entries; expected {row_count}"
            ),
            Self::InvalidFilterPredicateCount { count, min, max } => write!(
                f,
                "compound filter has {count} predicates; expected {min} through {max}"
            ),
            Self::InvalidSortKeyCount { count, min, max } => write!(
                f,
                "multi-column sort has {count} keys; expected {min} through {max}"
            ),
            Self::DuplicateSortKey(column) => {
                write!(f, "sort column was selected more than once: {column}")
            }
            Self::RevisionOverflow => f.write_str("dataset revision counter is exhausted"),
            Self::DuplicateColumnSelection(index) => {
                write!(f, "column index {index} was selected more than once")
            }
            Self::InvalidRowPermutation { row_count, reason } => {
                write!(f, "invalid row permutation for {row_count} rows: {reason}")
            }
            Self::TooManyColumns => f.write_str("column count exceeds the v1 index range"),
            Self::EmptyColumnBatch => f.write_str("an atomic column batch must not be empty"),
            Self::OffsetTooLarge => f.write_str("row-window offset exceeds platform range"),
            Self::LimitTooLarge => f.write_str("row-window limit exceeds platform range"),
            Self::EmptyDelimitedInput => f.write_str("delimited input is empty"),
            Self::InvalidDelimitedDelimiter(delimiter) => {
                write!(f, "unsupported delimited-text separator: {delimiter:?}")
            }
            Self::MalformedDelimited {
                record,
                field,
                reason,
            } => write!(
                f,
                "malformed delimited input at record {record}, field {field}: {reason}"
            ),
            Self::InvalidDelimitedUtf8 { record, field } => {
                write!(f, "invalid UTF-8 at record {record}, field {field}")
            }
            Self::InconsistentDelimitedRecord {
                record,
                expected,
                actual,
            } => write!(
                f,
                "record {record} has {actual} fields; expected {expected}"
            ),
            Self::NoDelimitedColumns => {
                f.write_str("delimited input or output must contain at least one column")
            }
            Self::AllocationFailed => f.write_str("unable to allocate dataset storage"),
        }
    }
}

impl Error for DataError {}

#[derive(Debug, Clone)]
struct DelimitedField {
    value: String,
    quoted: bool,
}

fn parse_delimited_records(
    input: &str,
    delimiter: u8,
) -> Result<Vec<Vec<DelimitedField>>, DataError> {
    let bytes = input.as_bytes();
    let mut records = Vec::new();
    let mut row = Vec::new();
    let mut field = Vec::new();
    let mut field_quoted = false;
    let mut in_quotes = false;
    let mut after_quote = false;
    let mut record_open = false;
    let mut index = 0;

    while index < bytes.len() {
        let byte = bytes[index];
        if in_quotes {
            if byte == b'"' {
                if bytes.get(index + 1) == Some(&b'"') {
                    field.push(b'"');
                    index += 2;
                } else {
                    in_quotes = false;
                    after_quote = true;
                    index += 1;
                }
            } else {
                field.push(byte);
                index += 1;
            }
            continue;
        }

        let record_number = records.len() + 1;
        let field_number = row.len() + 1;
        match byte {
            b'"' if field.is_empty() && !field_quoted && !after_quote => {
                in_quotes = true;
                field_quoted = true;
                record_open = true;
                index += 1;
            }
            b'"' => {
                return Err(DataError::MalformedDelimited {
                    record: record_number,
                    field: field_number,
                    reason: "quote must enclose the complete field",
                });
            }
            value if value == delimiter => {
                push_delimited_field(
                    &mut row,
                    &mut field,
                    &mut field_quoted,
                    record_number,
                    field_number,
                )?;
                after_quote = false;
                record_open = true;
                index += 1;
            }
            b'\r' | b'\n' => {
                push_delimited_field(
                    &mut row,
                    &mut field,
                    &mut field_quoted,
                    record_number,
                    field_number,
                )?;
                records
                    .try_reserve(1)
                    .map_err(|_| DataError::AllocationFailed)?;
                records.push(row);
                row = Vec::new();
                after_quote = false;
                record_open = false;
                if byte == b'\r' && bytes.get(index + 1) == Some(&b'\n') {
                    index += 2;
                } else {
                    index += 1;
                }
            }
            _ if after_quote => {
                return Err(DataError::MalformedDelimited {
                    record: record_number,
                    field: field_number,
                    reason: "unexpected character after closing quote",
                });
            }
            _ => {
                field.push(byte);
                record_open = true;
                index += 1;
            }
        }
    }

    if in_quotes {
        return Err(DataError::MalformedDelimited {
            record: records.len() + 1,
            field: row.len() + 1,
            reason: "quoted field is not terminated",
        });
    }
    if record_open || !row.is_empty() || !field.is_empty() || field_quoted || after_quote {
        let record_number = records.len() + 1;
        let field_number = row.len() + 1;
        push_delimited_field(
            &mut row,
            &mut field,
            &mut field_quoted,
            record_number,
            field_number,
        )?;
        records
            .try_reserve(1)
            .map_err(|_| DataError::AllocationFailed)?;
        records.push(row);
    }
    Ok(records)
}

fn push_delimited_field(
    row: &mut Vec<DelimitedField>,
    field: &mut Vec<u8>,
    quoted: &mut bool,
    record: usize,
    field_number: usize,
) -> Result<(), DataError> {
    row.try_reserve(1)
        .map_err(|_| DataError::AllocationFailed)?;
    let value =
        String::from_utf8(std::mem::take(field)).map_err(|_| DataError::InvalidDelimitedUtf8 {
            record,
            field: field_number,
        })?;
    row.push(DelimitedField {
        value,
        quoted: *quoted,
    });
    *quoted = false;
    Ok(())
}

fn infer_delimited_column(name: String, fields: Vec<DelimitedField>) -> Result<Column, DataError> {
    let quoted_empty = fields
        .iter()
        .any(|field| field.quoted && field.value.is_empty());
    let has_values = fields.iter().any(|field| !is_delimited_missing(field));
    let all_boolean = has_values
        && !quoted_empty
        && fields.iter().all(|field| {
            is_delimited_missing(field)
                || field.value.eq_ignore_ascii_case("true")
                || field.value.eq_ignore_ascii_case("false")
        });
    let all_integer = has_values
        && !quoted_empty
        && fields.iter().all(|field| {
            is_delimited_missing(field)
                || (!has_numeric_leading_zero(&field.value)
                    && field.value.trim().parse::<i64>().is_ok())
        });
    let all_float = has_values
        && !quoted_empty
        && fields.iter().all(|field| {
            is_delimited_missing(field)
                || (!has_numeric_leading_zero(&field.value)
                    && field.value.trim().parse::<f64>().is_ok())
        });

    if all_boolean {
        let mut values = Vec::new();
        values
            .try_reserve_exact(fields.len())
            .map_err(|_| DataError::AllocationFailed)?;
        for field in &fields {
            if is_delimited_missing(field) {
                values.push(None);
            } else {
                values.push(Some(field.value.eq_ignore_ascii_case("true")));
            }
        }
        return Column::new(name, ColumnData::Bool(values));
    }
    if all_integer {
        let mut values = Vec::new();
        values
            .try_reserve_exact(fields.len())
            .map_err(|_| DataError::AllocationFailed)?;
        for (row, field) in fields.iter().enumerate() {
            if is_delimited_missing(field) {
                values.push(None);
            } else {
                let value = field.value.trim().parse::<i64>().map_err(|_| {
                    DataError::MalformedDelimited {
                        record: row + 1,
                        field: 1,
                        reason: "integer conversion failed after type inference",
                    }
                })?;
                values.push(Some(value));
            }
        }
        return Column::new(name, ColumnData::I64(values));
    }
    if all_float {
        let mut values = Vec::new();
        values
            .try_reserve_exact(fields.len())
            .map_err(|_| DataError::AllocationFailed)?;
        for (row, field) in fields.iter().enumerate() {
            if is_delimited_missing(field) {
                values.push(None);
            } else {
                let value = field.value.trim().parse::<f64>().map_err(|_| {
                    DataError::MalformedDelimited {
                        record: row + 1,
                        field: 1,
                        reason: "number conversion failed after type inference",
                    }
                })?;
                values.push(Some(value));
            }
        }
        return Column::new(name, ColumnData::F64(values));
    }

    let mut values = Vec::new();
    values
        .try_reserve_exact(fields.len())
        .map_err(|_| DataError::AllocationFailed)?;
    for field in fields {
        if is_delimited_missing(&field) {
            values.push(None);
        } else {
            values.push(Some(field.value));
        }
    }
    Column::new(name, ColumnData::Str(values))
}

fn is_delimited_missing(field: &DelimitedField) -> bool {
    field.value.is_empty() && !field.quoted
}

fn has_numeric_leading_zero(value: &str) -> bool {
    let value = value.trim();
    let unsigned = value
        .strip_prefix('-')
        .or_else(|| value.strip_prefix('+'))
        .unwrap_or(value);
    let integer_part = unsigned.split(['.', 'e', 'E']).next().unwrap_or_default();
    integer_part.len() > 1 && integer_part.starts_with('0')
}

fn delimited_value_text(value: &Value) -> String {
    match value {
        Value::F64(number) => {
            let mut text = number.to_string();
            if !text.contains('.') && !text.contains('e') && !text.contains('E') {
                text.push_str(".0");
            }
            text
        }
        Value::I64(number) | Value::DateTime(number) => number.to_string(),
        Value::Str(text) => text.clone(),
        Value::Bool(value) => value.to_string(),
        Value::Date(days) => days.to_string(),
    }
}

fn append_delimited_field(output: &mut String, field: &str, delimiter: u8) {
    let must_quote = field.is_empty()
        || field.contains(char::from(delimiter))
        || field.contains('"')
        || field.contains('\r')
        || field.contains('\n')
        || field.trim() != field;
    if !must_quote {
        output.push_str(field);
        return;
    }

    output.push('"');
    for character in field.chars() {
        if character == '"' {
            output.push('"');
        }
        output.push(character);
    }
    output.push('"');
}

#[cfg(test)]
mod tests {
    use std::cmp::Ordering;
    use std::collections::BTreeMap;
    use std::sync::atomic::AtomicBool;

    use proptest::prelude::*;

    use super::{
        Column, ColumnData, DataError, Dataset, DatasetHistory, DatasetOperation, FilterComparison,
        FilterLogic, FilterPredicate, Measure, SortKey, Value, MAX_FILTER_PREDICATES,
        MAX_FREQUENCY_WEIGHT_TOTAL, MAX_SORT_KEYS, MAX_SPLIT_COLUMNS, MAX_SPLIT_GROUPS,
    };

    fn sample_dataset() -> Dataset {
        let score = Column::new(
            "score",
            ColumnData::F64(vec![Some(1.0), None, Some(99.0), Some(4.0)]),
        )
        .unwrap()
        .with_label("Survey score")
        .with_measure(Measure::Scale)
        .with_user_missing(vec![Value::F64(99.0)])
        .unwrap();
        let group = Column::new(
            "group",
            ColumnData::Str(vec![
                Some("A".to_owned()),
                Some("A".to_owned()),
                Some("B".to_owned()),
                None,
            ]),
        )
        .unwrap();
        Dataset::new("sample.test", "Test dataset", 4, vec![score, group]).unwrap()
    }

    fn optional_sort_cell_strategy() -> impl Strategy<Value = Option<i64>> {
        prop_oneof![
            4 => (-5_i64..=5).prop_map(Some),
            1 => Just(None),
            1 => Just(Some(99_i64)),
        ]
    }

    fn compare_sort_cell(left: Option<i64>, right: Option<i64>, descending: bool) -> Ordering {
        let left = left.filter(|value| *value != 99);
        let right = right.filter(|value| *value != 99);
        match (left, right) {
            (Some(left), Some(right)) if descending => right.cmp(&left),
            (Some(left), Some(right)) => left.cmp(&right),
            (Some(_), None) => Ordering::Less,
            (None, Some(_)) => Ordering::Greater,
            (None, None) => Ordering::Equal,
        }
    }

    #[test]
    fn paginates_selected_columns_and_preserves_missing_flags() {
        let dataset = sample_dataset();
        let window = dataset.window(1, 2, &[0]).unwrap();
        assert_eq!(window.dataset_id, "sample.test");
        assert_eq!(window.offset, 1);
        assert_eq!(window.row_count, 2);
        assert_eq!(window.columns.len(), 1);
        assert_eq!(window.columns[0].name, "score");
        assert_eq!(window.columns[0].values, vec![None, Some(Value::F64(99.0))]);
        assert_eq!(window.columns[0].user_missing_flags, vec![false, true]);
    }

    #[test]
    fn empty_selection_means_all_columns_and_offsets_clamp_at_eof() {
        let dataset = sample_dataset();
        let window = dataset.window(100, 10, &[]).unwrap();
        assert_eq!(window.offset, 4);
        assert_eq!(window.row_count, 0);
        assert_eq!(window.columns.len(), 2);
    }

    #[test]
    fn info_counts_system_and_user_missing_values() {
        let dataset = sample_dataset();
        let info = dataset.info();
        assert_eq!(info.n_rows, 4);
        assert_eq!(info.n_cols, 2);
        assert_eq!(info.revision, 0);
        assert_eq!(info.columns[0].n_missing, 2);
        assert_eq!(info.columns[1].n_missing, 1);
    }

    #[test]
    fn storage_prerequisite_keeps_system_missing_user_missing_and_empty_text_distinct() {
        let response = Column::new("response", ColumnData::I64(vec![None, Some(-9), Some(7)]))
            .unwrap()
            .with_label("Response code")
            .with_measure(Measure::Ordinal)
            .with_value_labels(BTreeMap::from([
                ("-9".to_owned(), "No response".to_owned()),
                ("7".to_owned(), "Observed".to_owned()),
            ]))
            .with_user_missing(vec![Value::I64(-9)])
            .unwrap();
        let note = Column::new(
            "note",
            ColumnData::Str(vec![None, Some(String::new()), Some("ok".to_owned())]),
        )
        .unwrap();
        let dataset = Dataset::new(
            "storage.prerequisite",
            "Storage prerequisite",
            3,
            vec![response, note],
        )
        .unwrap();

        let info = dataset.info();
        assert_eq!(info.columns[0].n_missing, 2);
        assert_eq!(info.columns[0].label.as_deref(), Some("Response code"));
        assert_eq!(info.columns[0].measure, Measure::Ordinal);
        assert_eq!(
            info.columns[0].value_labels,
            BTreeMap::from([
                ("-9".to_owned(), "No response".to_owned()),
                ("7".to_owned(), "Observed".to_owned()),
            ])
        );
        assert_eq!(info.columns[0].user_missing, vec![Value::I64(-9)]);
        assert_eq!(info.columns[1].n_missing, 1);

        let window = dataset.window(0, 3, &[]).unwrap();
        assert_eq!(
            window.columns[0].values,
            vec![None, Some(Value::I64(-9)), Some(Value::I64(7))]
        );
        assert_eq!(
            window.columns[0].user_missing_flags,
            vec![false, true, false]
        );
        assert_eq!(
            window.columns[1].values,
            vec![
                None,
                Some(Value::Str(String::new())),
                Some(Value::Str("ok".to_owned())),
            ]
        );
        assert_eq!(window.columns[1].user_missing_flags, vec![false; 3]);
    }

    #[test]
    fn rejects_invalid_columns_and_non_finite_values() {
        assert!(matches!(
            Column::new("bad", ColumnData::F64(vec![Some(f64::INFINITY)])),
            Err(DataError::NonFiniteNumber { .. })
        ));
        assert!(matches!(
            Dataset::new(
                "d",
                "Duplicate",
                1,
                vec![
                    Column::new("x", ColumnData::I64(vec![Some(1)])).unwrap(),
                    Column::new("x", ColumnData::I64(vec![Some(2)])).unwrap(),
                ],
            ),
            Err(DataError::DuplicateColumnName(_))
        ));
        assert!(matches!(
            Dataset::new(
                "d",
                "Mismatched",
                2,
                vec![Column::new("x", ColumnData::Bool(vec![Some(true)])).unwrap()],
            ),
            Err(DataError::InconsistentRowCount { .. })
        ));
    }

    #[test]
    fn rejects_user_missing_values_with_the_wrong_type() {
        let column = Column::new("x", ColumnData::I64(vec![Some(1)])).unwrap();
        assert!(matches!(
            column.with_user_missing(vec![Value::Str("missing".to_owned())]),
            Err(DataError::UserMissingTypeMismatch { .. })
        ));
    }

    #[test]
    fn imports_and_exports_csv_with_quotes_missing_values_and_conservative_inference() {
        let source = "\u{feff}id,score,note,enabled,empty\r\n0012,1.5,\"a, \"\"quoted\"\" value\",true,\"\"\r\n0003,,\"line 1\nline 2\",false,\"\"\r\n";
        let dataset =
            Dataset::from_delimited_text("loaded", "Roundtrip", source, ',', true).unwrap();
        assert_eq!(dataset.row_count(), 2);
        assert_eq!(dataset.columns()[0].name(), "id");
        assert_eq!(
            dataset.columns()[0].data(),
            &ColumnData::Str(vec![Some("0012".to_owned()), Some("0003".to_owned())])
        );
        assert_eq!(
            dataset.columns()[1].data(),
            &ColumnData::F64(vec![Some(1.5), None])
        );
        assert_eq!(
            dataset.columns()[2].data(),
            &ColumnData::Str(vec![
                Some("a, \"quoted\" value".to_owned()),
                Some("line 1\nline 2".to_owned())
            ])
        );
        assert_eq!(
            dataset.columns()[3].data(),
            &ColumnData::Bool(vec![Some(true), Some(false)])
        );
        assert_eq!(
            dataset.columns()[4].data(),
            &ColumnData::Str(vec![Some(String::new()), Some(String::new())])
        );

        let serialized = dataset.to_delimited_text(',').unwrap();
        assert!(serialized.starts_with("id,score,note,enabled,empty\r\n"));
        assert!(serialized.contains("\"a, \"\"quoted\"\" value\""));
        let roundtrip =
            Dataset::from_delimited_text("reloaded", "Roundtrip", &serialized, ',', true).unwrap();
        assert_eq!(roundtrip.row_count(), dataset.row_count());
        for (actual, expected) in roundtrip.columns().iter().zip(dataset.columns()) {
            assert_eq!(actual.name(), expected.name());
            assert_eq!(actual.data(), expected.data());
        }
    }

    #[test]
    fn imports_headerless_tsv_and_generates_stable_column_names() {
        let dataset =
            Dataset::from_delimited_text("loaded", "Headerless", "1\t2.5\r\n3\t4.0", '\t', false)
                .unwrap();
        assert_eq!(dataset.row_count(), 2);
        assert_eq!(dataset.columns()[0].name(), "column_1");
        assert_eq!(dataset.columns()[1].name(), "column_2");
        assert_eq!(
            dataset.columns()[0].data(),
            &ColumnData::I64(vec![Some(1), Some(3)])
        );
        assert_eq!(
            dataset.columns()[1].data(),
            &ColumnData::F64(vec![Some(2.5), Some(4.0)])
        );
    }

    #[test]
    fn rejects_malformed_or_ambiguous_delimited_records() {
        assert!(matches!(
            Dataset::from_delimited_text("d", "D", "a,b\n1,\"unterminated", ',', true),
            Err(DataError::MalformedDelimited {
                record: 2,
                field: 2,
                reason: "quoted field is not terminated"
            })
        ));
        assert!(matches!(
            Dataset::from_delimited_text("d", "D", "a,b\n1,2,3", ',', true),
            Err(DataError::InconsistentDelimitedRecord {
                record: 2,
                expected: 2,
                actual: 3
            })
        ));
        assert!(matches!(
            Dataset::from_delimited_text("d", "D", "a,a\n1,2", ',', true),
            Err(DataError::DuplicateColumnName(_))
        ));
        assert!(matches!(
            Dataset::from_delimited_text("d", "D", "a\nNaN", ',', true),
            Err(DataError::NonFiniteNumber { .. })
        ));
        assert!(matches!(
            Dataset::from_delimited_text("d", "D", "", ',', true),
            Err(DataError::EmptyDelimitedInput)
        ));
        assert!(matches!(
            Dataset::from_delimited_text("d", "D", "a", ';', true),
            Err(DataError::InvalidDelimitedDelimiter(';'))
        ));
    }

    #[test]
    fn add_column_is_atomic_and_round_trips_through_undo_redo() {
        let mut history = DatasetHistory::new(sample_dataset());
        let added_column = Column::new(
            "computed",
            ColumnData::F64(vec![Some(2.0), None, Some(198.0), Some(8.0)]),
        )
        .unwrap();
        let added = history
            .apply(DatasetOperation::AddColumn {
                column: added_column.clone(),
            })
            .unwrap();
        assert_eq!(added.revision, 1);
        assert_eq!(added.n_rows, 4);
        assert_eq!(added.n_cols, 3);
        assert!(added.can_undo);
        assert_eq!(
            history.current_dataset().column("computed").unwrap().data(),
            added_column.data()
        );

        let undone = history.undo().unwrap();
        assert_eq!(undone.revision, 2);
        assert_eq!(undone.n_cols, 2);
        assert!(undone.can_redo);
        assert!(history.current_dataset().column("computed").is_none());

        let redone = history.redo().unwrap();
        assert_eq!(redone.revision, 3);
        assert_eq!(redone.n_cols, 3);
        assert_eq!(
            history.current_dataset().column("computed").unwrap().data(),
            added_column.data()
        );

        let before_invalid = history.info();
        assert!(matches!(
            history.apply(DatasetOperation::AddColumn {
                column: Column::new("score", ColumnData::F64(vec![Some(1.0); 4])).unwrap(),
            }),
            Err(DataError::DuplicateColumnName(_))
        ));
        assert_eq!(history.info(), before_invalid);
        assert!(matches!(
            history.apply(DatasetOperation::AddColumn {
                column: Column::new("short", ColumnData::F64(vec![Some(1.0); 3])).unwrap(),
            }),
            Err(DataError::InconsistentRowCount { .. })
        ));
        assert_eq!(history.info(), before_invalid);
        assert!(history.current_dataset().column("short").is_none());
    }

    #[test]
    fn add_columns_is_atomic_as_one_history_entry_and_round_trips_in_order() {
        let mut history = DatasetHistory::new(sample_dataset());
        let added_columns = vec![
            Column::new(
                "flag",
                ColumnData::Bool(vec![Some(true), Some(false), None, Some(true)]),
            )
            .unwrap(),
            Column::new(
                "code",
                ColumnData::I64(vec![Some(1), Some(2), Some(3), None]),
            )
            .unwrap(),
        ];
        let added = history
            .apply(DatasetOperation::AddColumns {
                columns: added_columns.clone(),
            })
            .unwrap();
        assert_eq!(added.revision, 1);
        assert_eq!(added.n_cols, 4);
        assert!(added.can_undo);
        assert_eq!(history.current_dataset().columns()[2], added_columns[0]);
        assert_eq!(history.current_dataset().columns()[3], added_columns[1]);

        let undone = history.undo().unwrap();
        assert_eq!(undone.revision, 2);
        assert_eq!(undone.n_cols, 2);
        assert!(undone.can_redo);
        assert!(history.current_dataset().column("flag").is_none());
        assert!(history.current_dataset().column("code").is_none());

        let redone = history.redo().unwrap();
        assert_eq!(redone.revision, 3);
        assert_eq!(redone.n_cols, 4);
        assert_eq!(history.current_dataset().columns()[2], added_columns[0]);
        assert_eq!(history.current_dataset().columns()[3], added_columns[1]);

        let before_invalid = history.info();
        assert!(matches!(
            history.apply(DatasetOperation::AddColumns {
                columns: vec![
                    Column::new("would_be_added", ColumnData::Bool(vec![Some(true); 4])).unwrap(),
                    Column::new("score", ColumnData::Bool(vec![Some(false); 4])).unwrap(),
                ],
            }),
            Err(DataError::DuplicateColumnName(_))
        ));
        assert_eq!(history.info(), before_invalid);
        assert!(history.current_dataset().column("would_be_added").is_none());

        assert!(matches!(
            history.apply(DatasetOperation::AddColumns {
                columns: vec![
                    Column::new("valid_first", ColumnData::Bool(vec![Some(true); 4])).unwrap(),
                    Column::new("short", ColumnData::Bool(vec![Some(false); 3])).unwrap(),
                ],
            }),
            Err(DataError::InconsistentRowCount { .. })
        ));
        assert_eq!(history.info(), before_invalid);
        assert!(history.current_dataset().column("valid_first").is_none());

        assert!(matches!(
            history.apply(DatasetOperation::AddColumns {
                columns: Vec::new(),
            }),
            Err(DataError::EmptyColumnBatch)
        ));
        assert_eq!(history.info(), before_invalid);
    }

    #[test]
    fn mutation_history_applies_atomically_and_advances_revision_on_apply_undo_redo() {
        let mut history = DatasetHistory::new(sample_dataset());
        let initial = history.info();
        assert_eq!(initial.revision, 0);
        assert!(!initial.can_undo);
        assert!(!initial.can_redo);
        assert!(matches!(history.undo(), Err(DataError::NoUndoAvailable)));

        let measured = history
            .apply(DatasetOperation::SetMeasure {
                column: "group".to_owned(),
                measure: Measure::Ordinal,
            })
            .unwrap();
        assert_eq!(measured.revision, 1);
        assert!(measured.can_undo);
        assert!(!measured.can_redo);
        assert_eq!(measured.columns[1].measure, Measure::Ordinal);

        let mut labels = BTreeMap::new();
        labels.insert("A".to_owned(), "Control".to_owned());
        let labeled = history
            .apply(DatasetOperation::SetValueLabels {
                column: "group".to_owned(),
                labels: labels.clone(),
            })
            .unwrap();
        assert_eq!(labeled.revision, 2);
        assert_eq!(labeled.columns[1].value_labels, labels);

        let with_missing = history
            .apply(DatasetOperation::SetUserMissing {
                column: "score".to_owned(),
                values: vec![Value::F64(99.0)],
            })
            .unwrap();
        assert_eq!(with_missing.revision, 3);
        assert_eq!(with_missing.columns[0].n_missing, 2);

        let edited = history
            .apply(DatasetOperation::EditCell {
                column: "score".to_owned(),
                row: 0,
                value: Some(Value::F64(5.0)),
            })
            .unwrap();
        assert_eq!(edited.revision, 4);
        assert_eq!(
            history.current_dataset().value("score", 0),
            Some(Value::F64(5.0))
        );

        let renamed = history
            .apply(DatasetOperation::RenameColumn {
                column: "group".to_owned(),
                new_name: "cohort".to_owned(),
            })
            .unwrap();
        assert_eq!(renamed.revision, 5);
        assert_eq!(history.current_dataset().columns()[1].name(), "cohort");

        let dropped = history
            .apply(DatasetOperation::DropColumn {
                column: "cohort".to_owned(),
            })
            .unwrap();
        assert_eq!(dropped.revision, 6);
        assert_eq!(dropped.n_cols, 1);
        assert!(dropped.can_undo);

        let restored = history.undo().unwrap();
        assert_eq!(restored.revision, 7);
        assert_eq!(restored.n_cols, 2);
        assert_eq!(restored.columns[1].name, "cohort");
        assert!(restored.can_redo);

        let dropped_again = history.redo().unwrap();
        assert_eq!(dropped_again.revision, 8);
        assert_eq!(dropped_again.n_cols, 1);
        assert!(dropped_again.can_undo);
        assert!(!dropped_again.can_redo);

        let restored_again = history.undo().unwrap();
        assert_eq!(restored_again.revision, 9);
        let unrenamed = history.undo().unwrap();
        assert_eq!(unrenamed.revision, 10);
        assert_eq!(history.current_dataset().columns()[1].name(), "group");
        assert_eq!(
            history.current_dataset().columns()[1].measure(),
            Measure::Ordinal
        );
        assert_eq!(
            history.current_dataset().columns()[1]
                .value_labels()
                .get("A")
                .map(String::as_str),
            Some("Control")
        );

        history
            .apply(DatasetOperation::SetMeasure {
                column: "group".to_owned(),
                measure: Measure::Nominal,
            })
            .unwrap();
        assert!(!history.info().can_redo);
    }

    #[test]
    fn row_sort_is_stable_missing_last_and_reversible_with_column_alignment() {
        let score = Column::new(
            "score",
            ColumnData::F64(vec![Some(2.0), Some(99.0), Some(1.0), None, Some(2.0)]),
        )
        .unwrap()
        .with_label("Survey score")
        .with_measure(Measure::Scale)
        .with_user_missing(vec![Value::F64(99.0)])
        .unwrap();
        let marker = Column::new(
            "marker",
            ColumnData::Str(vec![
                Some("first-two".to_owned()),
                Some("user-missing".to_owned()),
                Some("one".to_owned()),
                Some("system-missing".to_owned()),
                Some("last-two".to_owned()),
            ]),
        )
        .unwrap();
        let dataset = Dataset::new("sort.test", "Sort test", 5, vec![score, marker]).unwrap();
        let original_columns = dataset.columns().to_vec();
        let mut history = DatasetHistory::new(dataset);

        let ascending = history
            .apply(DatasetOperation::SortRows {
                column: "score".to_owned(),
                descending: false,
            })
            .unwrap();
        assert_eq!(ascending.revision, 1);
        assert_eq!(ascending.columns[0].n_missing, 2);
        assert_eq!(
            history.current_dataset().columns()[0].data(),
            &ColumnData::F64(vec![Some(1.0), Some(2.0), Some(2.0), Some(99.0), None])
        );
        assert_eq!(
            history.current_dataset().columns()[1].data(),
            &ColumnData::Str(vec![
                Some("one".to_owned()),
                Some("first-two".to_owned()),
                Some("last-two".to_owned()),
                Some("user-missing".to_owned()),
                Some("system-missing".to_owned()),
            ])
        );
        assert_eq!(
            history.current_dataset().columns()[0].label(),
            Some("Survey score")
        );
        assert_eq!(
            history.current_dataset().columns()[0].user_missing(),
            &[Value::F64(99.0)]
        );

        let undone = history.undo().unwrap();
        assert_eq!(undone.revision, 2);
        assert_eq!(
            history.current_dataset().columns(),
            original_columns.as_slice()
        );

        let redone = history.redo().unwrap();
        assert_eq!(redone.revision, 3);
        assert_eq!(
            history.current_dataset().columns()[0].data(),
            &ColumnData::F64(vec![Some(1.0), Some(2.0), Some(2.0), Some(99.0), None])
        );

        let descending = history
            .apply(DatasetOperation::SortRows {
                column: "score".to_owned(),
                descending: true,
            })
            .unwrap();
        assert_eq!(descending.revision, 4);
        assert_eq!(
            history.current_dataset().columns()[0].data(),
            &ColumnData::F64(vec![Some(2.0), Some(2.0), Some(1.0), Some(99.0), None])
        );
        assert_eq!(
            history.current_dataset().columns()[1].data(),
            &ColumnData::Str(vec![
                Some("first-two".to_owned()),
                Some("last-two".to_owned()),
                Some("one".to_owned()),
                Some("user-missing".to_owned()),
                Some("system-missing".to_owned()),
            ])
        );
    }

    #[test]
    fn row_sort_orders_every_storage_type_without_coercion() {
        let cases = vec![
            (
                ColumnData::I64(vec![Some(2), Some(-1), Some(1)]),
                ColumnData::I64(vec![Some(-1), Some(1), Some(2)]),
            ),
            (
                ColumnData::Str(vec![
                    Some("z".to_owned()),
                    Some("a".to_owned()),
                    Some("m".to_owned()),
                ]),
                ColumnData::Str(vec![
                    Some("a".to_owned()),
                    Some("m".to_owned()),
                    Some("z".to_owned()),
                ]),
            ),
            (
                ColumnData::Bool(vec![Some(true), Some(false), Some(true)]),
                ColumnData::Bool(vec![Some(false), Some(true), Some(true)]),
            ),
            (
                ColumnData::Date(vec![Some(2), Some(-1), Some(1)]),
                ColumnData::Date(vec![Some(-1), Some(1), Some(2)]),
            ),
            (
                ColumnData::DateTime(vec![Some(2), Some(-1), Some(1)]),
                ColumnData::DateTime(vec![Some(-1), Some(1), Some(2)]),
            ),
        ];
        for (index, (data, expected)) in cases.into_iter().enumerate() {
            let row_count = data.len();
            let key = Column::new("key", data).unwrap();
            let mut dataset = Dataset::new(
                format!("sort.type.{index}"),
                "Sort type test",
                row_count,
                vec![key],
            )
            .unwrap();
            let permutation = dataset.sorted_row_permutation("key", false).unwrap();
            dataset.apply_row_permutation(&permutation).unwrap();
            assert_eq!(dataset.columns()[0].data(), &expected);
        }
    }

    #[test]
    fn multi_key_sort_is_lexicographic_stable_missing_last_and_reversible() {
        let group = Column::new(
            "group",
            ColumnData::Str(vec![
                Some("B".to_owned()),
                Some("A".to_owned()),
                Some("A".to_owned()),
                Some("A".to_owned()),
                Some("B".to_owned()),
                Some("A".to_owned()),
                Some("Z".to_owned()),
                Some("A".to_owned()),
                Some("A".to_owned()),
            ]),
        )
        .unwrap()
        .with_user_missing(vec![Value::Str("Z".to_owned())])
        .unwrap();
        let score = Column::new(
            "score",
            ColumnData::F64(vec![
                Some(5.0),
                Some(1.0),
                Some(3.0),
                Some(2.0),
                None,
                Some(99.0),
                Some(7.0),
                None,
                Some(3.0),
            ]),
        )
        .unwrap()
        .with_user_missing(vec![Value::F64(99.0)])
        .unwrap();
        let marker = Column::new("row", ColumnData::I64((0..9).map(Some).collect())).unwrap();
        let weight = Column::new("weight", ColumnData::I64((10..19).map(Some).collect())).unwrap();
        let dataset = Dataset::new(
            "sort.multi",
            "Multi-key sort",
            9,
            vec![group, score, marker, weight],
        )
        .unwrap();
        let original_columns = dataset.columns().to_vec();
        let mut history = DatasetHistory::new(dataset);
        history
            .apply(DatasetOperation::SetFilter {
                column: "group".to_owned(),
                comparison: FilterComparison::Equal,
                value: Some(Value::Str("A".to_owned())),
            })
            .unwrap();
        history
            .apply(DatasetOperation::SetWeightColumn {
                column: Some("weight".to_owned()),
            })
            .unwrap();

        let sorted = history
            .apply(DatasetOperation::SortRowsBy {
                keys: vec![
                    SortKey {
                        column: "group".to_owned(),
                        descending: false,
                    },
                    SortKey {
                        column: "score".to_owned(),
                        descending: true,
                    },
                ],
            })
            .unwrap();
        assert_eq!(sorted.revision, 3);
        assert!(sorted.filter_active);
        assert_eq!(sorted.weight_col, Some(3));
        let columns = history.current_dataset().columns();
        assert_eq!(
            columns[2].data(),
            &ColumnData::I64(vec![
                Some(2),
                Some(8),
                Some(3),
                Some(1),
                Some(5),
                Some(7),
                Some(0),
                Some(4),
                Some(6),
            ])
        );
        assert_eq!(
            columns[1].data(),
            &ColumnData::F64(vec![
                Some(3.0),
                Some(3.0),
                Some(2.0),
                Some(1.0),
                Some(99.0),
                None,
                Some(5.0),
                None,
                Some(7.0),
            ])
        );
        assert_eq!(
            columns[3].data(),
            &ColumnData::I64(vec![
                Some(12),
                Some(18),
                Some(13),
                Some(11),
                Some(15),
                Some(17),
                Some(10),
                Some(14),
                Some(16),
            ])
        );
        assert_eq!(
            history.current_dataset().filter_mask.as_deref(),
            Some(&[true, true, true, true, true, true, false, false, false,][..])
        );
        assert_eq!(
            history.current_dataset().analysis_view().unwrap().columns()[2].data(),
            &ColumnData::I64(vec![Some(2), Some(8), Some(3), Some(1), Some(5), Some(7),])
        );

        let undone = history.undo().unwrap();
        assert_eq!(undone.revision, 4);
        assert_eq!(
            history.current_dataset().columns(),
            original_columns.as_slice()
        );
        assert_eq!(
            history.current_dataset().filter_mask.as_deref(),
            Some(&[false, true, true, true, false, true, false, true, true,][..])
        );
        assert_eq!(undone.weight_col, Some(3));

        let redone = history.redo().unwrap();
        assert_eq!(redone.revision, 5);
        assert_eq!(
            history.current_dataset().columns()[2].data(),
            &ColumnData::I64(vec![
                Some(2),
                Some(8),
                Some(3),
                Some(1),
                Some(5),
                Some(7),
                Some(0),
                Some(4),
                Some(6),
            ])
        );
    }

    proptest! {
        #![proptest_config(ProptestConfig {
            cases: 128,
            failure_persistence: None,
            rng_seed: proptest::test_runner::RngSeed::Fixed(20_261_216),
            ..ProptestConfig::default()
        })]

        #[test]
        fn multi_key_sort_preserves_alignment_and_history_for_generated_rows(
            key_values in prop::collection::vec(
                (optional_sort_cell_strategy(), optional_sort_cell_strategy()),
                1..64
            )
        ) {
            let row_count = key_values.len();
            let primary = Column::new(
                "primary",
                ColumnData::I64(key_values.iter().map(|(value, _)| *value).collect()),
            )
            .unwrap()
            .with_user_missing(vec![Value::I64(99)])
            .unwrap();
            let secondary = Column::new(
                "secondary",
                ColumnData::I64(key_values.iter().map(|(_, value)| *value).collect()),
            )
            .unwrap()
            .with_user_missing(vec![Value::I64(99)])
            .unwrap();
            let selected = Column::new(
                "selected",
                ColumnData::Bool((0..row_count).map(|row| Some(row % 2 == 0)).collect()),
            )
            .unwrap();
            let weight = Column::new(
                "weight",
                ColumnData::I64((0..row_count).map(|row| Some((row + 1) as i64)).collect()),
            )
            .unwrap();
            let row_id = Column::new(
                "row_id",
                ColumnData::I64((0..row_count).map(|row| Some(row as i64)).collect()),
            )
            .unwrap();
            let dataset = Dataset::new(
                "sort.property",
                "Property-generated multi-key sort",
                row_count,
                vec![primary, secondary, selected, weight, row_id],
            )
            .unwrap();
            let mut history = DatasetHistory::new(dataset);
            history
                .apply(DatasetOperation::SetFilter {
                    column: "selected".to_owned(),
                    comparison: FilterComparison::Equal,
                    value: Some(Value::Bool(true)),
                })
                .unwrap();
            history
                .apply(DatasetOperation::SetWeightColumn {
                    column: Some("weight".to_owned()),
                })
                .unwrap();
            history
                .apply(DatasetOperation::SetSplitColumns {
                    columns: vec!["primary".to_owned()],
                })
                .unwrap();

            let before_revision = history.current_dataset().revision();
            let before_columns = history.current_dataset().columns().to_vec();
            let before_filter = history.current_dataset().filter_mask.clone().unwrap();
            let before_weight = history.current_dataset().weight_column;
            let before_split = history.current_dataset().split_columns.clone();
            let mut expected_ids = (0..row_count).collect::<Vec<_>>();
            expected_ids.sort_by(|&left, &right| {
                compare_sort_cell(key_values[left].0, key_values[right].0, false).then_with(|| {
                    compare_sort_cell(key_values[left].1, key_values[right].1, true)
                })
            });

            let sorted_info = history
                .apply(DatasetOperation::SortRowsBy {
                    keys: vec![
                        SortKey {
                            column: "primary".to_owned(),
                            descending: false,
                        },
                        SortKey {
                            column: "secondary".to_owned(),
                            descending: true,
                        },
                    ],
                })
                .unwrap();
            prop_assert_eq!(sorted_info.revision, before_revision + 1);
            prop_assert!(sorted_info.filter_active);
            let sorted_columns = history.current_dataset().columns().to_vec();
            let sorted_filter = history.current_dataset().filter_mask.clone().unwrap();
            let actual_ids = match sorted_columns[4].data() {
                ColumnData::I64(values) => values
                    .iter()
                    .map(|value| usize::try_from(*value.as_ref().unwrap()).unwrap())
                    .collect::<Vec<_>>(),
                _ => unreachable!("the generated row ID column is i64"),
            };
            prop_assert_eq!(&actual_ids, &expected_ids);
            let expected_filter = expected_ids
                .iter()
                .map(|row| row % 2 == 0)
                .collect::<Vec<_>>();
            prop_assert_eq!(&sorted_filter, &expected_filter);

            let ColumnData::I64(primary_values) = sorted_columns[0].data() else {
                unreachable!("the primary sort key is i64");
            };
            let ColumnData::I64(secondary_values) = sorted_columns[1].data() else {
                unreachable!("the secondary sort key is i64");
            };
            let ColumnData::Bool(selected_values) = sorted_columns[2].data() else {
                unreachable!("the selection marker is bool");
            };
            let ColumnData::I64(weight_values) = sorted_columns[3].data() else {
                unreachable!("the weight marker is i64");
            };
            for (sorted_row, original_row) in actual_ids.iter().copied().enumerate() {
                prop_assert_eq!(primary_values[sorted_row], key_values[original_row].0);
                prop_assert_eq!(secondary_values[sorted_row], key_values[original_row].1);
                prop_assert_eq!(selected_values[sorted_row], Some(original_row % 2 == 0));
                prop_assert_eq!(weight_values[sorted_row], Some((original_row + 1) as i64));
            }
            prop_assert_eq!(history.current_dataset().weight_column, before_weight);
            prop_assert_eq!(
                &history.current_dataset().split_columns,
                &before_split
            );

            let undone = history.undo().unwrap();
            prop_assert_eq!(undone.revision, before_revision + 2);
            prop_assert_eq!(history.current_dataset().columns(), before_columns.as_slice());
            prop_assert_eq!(history.current_dataset().filter_mask.as_ref(), Some(&before_filter));
            prop_assert_eq!(history.current_dataset().weight_column, before_weight);
            prop_assert_eq!(
                &history.current_dataset().split_columns,
                &before_split
            );

            let redone = history.redo().unwrap();
            prop_assert_eq!(redone.revision, before_revision + 3);
            prop_assert_eq!(history.current_dataset().columns(), sorted_columns.as_slice());
            prop_assert_eq!(history.current_dataset().filter_mask.as_ref(), Some(&expected_filter));
            prop_assert_eq!(history.current_dataset().weight_column, before_weight);
            prop_assert_eq!(
                &history.current_dataset().split_columns,
                &before_split
            );
        }
    }

    #[test]
    fn multi_key_sort_bounds_key_count_rejects_duplicates_and_is_atomic() {
        let dataset = Dataset::new(
            "sort.multi.invalid",
            "Invalid multi-key sort",
            2,
            vec![
                Column::new("a", ColumnData::I64(vec![Some(2), Some(1)])).unwrap(),
                Column::new("b", ColumnData::I64(vec![Some(1), Some(2)])).unwrap(),
            ],
        )
        .unwrap();
        let original_columns = dataset.columns().to_vec();
        let mut history = DatasetHistory::new(dataset);
        let original_info = history.info();
        let invalid_cases = [
            (
                Vec::new(),
                DataError::InvalidSortKeyCount {
                    count: 0,
                    min: 2,
                    max: MAX_SORT_KEYS,
                },
            ),
            (
                vec![SortKey {
                    column: "a".to_owned(),
                    descending: false,
                }],
                DataError::InvalidSortKeyCount {
                    count: 1,
                    min: 2,
                    max: MAX_SORT_KEYS,
                },
            ),
            (
                (0..=MAX_SORT_KEYS)
                    .map(|index| SortKey {
                        column: format!("unused_{index}"),
                        descending: false,
                    })
                    .collect(),
                DataError::InvalidSortKeyCount {
                    count: MAX_SORT_KEYS + 1,
                    min: 2,
                    max: MAX_SORT_KEYS,
                },
            ),
            (
                vec![
                    SortKey {
                        column: "a".to_owned(),
                        descending: false,
                    },
                    SortKey {
                        column: "a".to_owned(),
                        descending: true,
                    },
                ],
                DataError::DuplicateSortKey("a".to_owned()),
            ),
            (
                vec![
                    SortKey {
                        column: "missing".to_owned(),
                        descending: false,
                    },
                    SortKey {
                        column: "b".to_owned(),
                        descending: false,
                    },
                ],
                DataError::UnknownColumnName("missing".to_owned()),
            ),
        ];
        for (keys, expected_error) in invalid_cases {
            assert_eq!(
                history
                    .apply(DatasetOperation::SortRowsBy { keys })
                    .unwrap_err(),
                expected_error
            );
            assert_eq!(history.info(), original_info);
            assert_eq!(
                history.current_dataset().columns(),
                original_columns.as_slice()
            );
        }
    }

    #[test]
    fn multi_key_sort_accepts_the_maximum_number_of_distinct_keys() {
        let columns = (0..MAX_SORT_KEYS)
            .map(|index| {
                Column::new(
                    format!("key_{index}"),
                    ColumnData::I64(vec![Some(3), Some(1), Some(2)]),
                )
                .unwrap()
            })
            .collect();
        let dataset = Dataset::new("sort.multi.max", "Maximum sort keys", 3, columns).unwrap();
        let mut history = DatasetHistory::new(dataset);
        let keys = (0..MAX_SORT_KEYS)
            .map(|index| SortKey {
                column: format!("key_{index}"),
                descending: false,
            })
            .collect();
        history
            .apply(DatasetOperation::SortRowsBy { keys })
            .unwrap();
        assert_eq!(
            history.current_dataset().columns()[0].data(),
            &ColumnData::I64(vec![Some(1), Some(2), Some(3)])
        );
    }

    #[test]
    fn case_filter_uses_typed_ordering_for_all_storage_types() {
        let cases = vec![
            (
                "f64",
                ColumnData::F64(vec![Some(1.0), Some(2.0), Some(3.0)]),
                Value::F64(2.0),
                Value::F64(3.0),
            ),
            (
                "i64",
                ColumnData::I64(vec![Some(-1), Some(0), Some(1)]),
                Value::I64(0),
                Value::I64(1),
            ),
            (
                "str",
                ColumnData::Str(vec![
                    Some("a".to_owned()),
                    Some("b".to_owned()),
                    Some("c".to_owned()),
                ]),
                Value::Str("b".to_owned()),
                Value::Str("c".to_owned()),
            ),
            (
                "bool",
                ColumnData::Bool(vec![Some(false), Some(true), None]),
                Value::Bool(false),
                Value::Bool(true),
            ),
            (
                "date",
                ColumnData::Date(vec![Some(-1), Some(0), Some(1)]),
                Value::Date(0),
                Value::Date(1),
            ),
            (
                "datetime",
                ColumnData::DateTime(vec![Some(-1), Some(0), Some(1)]),
                Value::DateTime(0),
                Value::DateTime(1),
            ),
        ];

        for (name, data, threshold, expected) in cases {
            let row_count = data.len();
            let column = Column::new("key", data).unwrap();
            let dataset = Dataset::new(
                format!("filter.{name}"),
                "Filter type test",
                row_count,
                vec![column],
            )
            .unwrap();
            let mut history = DatasetHistory::new(dataset);
            let info = history
                .apply(DatasetOperation::SetFilter {
                    column: "key".to_owned(),
                    comparison: FilterComparison::Greater,
                    value: Some(threshold),
                })
                .unwrap();
            assert!(info.filter_active, "filter state missing for {name}");
            assert_eq!(
                info.n_rows, row_count,
                "filter changed stored rows for {name}"
            );
            let view = history.current_dataset().analysis_view().unwrap();
            assert_eq!(view.row_count(), 1, "wrong selected row count for {name}");
            assert_eq!(view.value("key", 0), Some(expected), "wrong row for {name}");
            assert!(!view.info().filter_active);
        }
    }

    #[test]
    fn case_filter_comparisons_use_observed_values_and_explicit_missing_rules() {
        let cases = [
            (
                FilterComparison::Equal,
                Some(Value::F64(2.0)),
                vec![Some(Value::F64(2.0))],
            ),
            (
                FilterComparison::NotEqual,
                Some(Value::F64(2.0)),
                vec![Some(Value::F64(1.0))],
            ),
            (
                FilterComparison::Less,
                Some(Value::F64(2.0)),
                vec![Some(Value::F64(1.0))],
            ),
            (
                FilterComparison::LessOrEqual,
                Some(Value::F64(2.0)),
                vec![Some(Value::F64(1.0)), Some(Value::F64(2.0))],
            ),
            (
                FilterComparison::Greater,
                Some(Value::F64(1.0)),
                vec![Some(Value::F64(2.0))],
            ),
            (
                FilterComparison::GreaterOrEqual,
                Some(Value::F64(2.0)),
                vec![Some(Value::F64(2.0))],
            ),
            (
                FilterComparison::IsMissing,
                None,
                vec![Some(Value::F64(3.0)), None],
            ),
            (
                FilterComparison::IsNotMissing,
                None,
                vec![Some(Value::F64(1.0)), Some(Value::F64(2.0))],
            ),
            (
                FilterComparison::Greater,
                Some(Value::F64(99.0)),
                Vec::new(),
            ),
        ];

        for (comparison, value, expected) in cases {
            let score = Column::new(
                "score",
                ColumnData::F64(vec![Some(1.0), Some(2.0), Some(3.0), None]),
            )
            .unwrap()
            .with_user_missing(vec![Value::F64(3.0)])
            .unwrap();
            let dataset = Dataset::new("filter.comparison", "Filter", 4, vec![score]).unwrap();
            let mut history = DatasetHistory::new(dataset);
            history
                .apply(DatasetOperation::SetFilter {
                    column: "score".to_owned(),
                    comparison,
                    value,
                })
                .unwrap();
            let view = history.current_dataset().analysis_view().unwrap();
            let values = match view.columns()[0].data() {
                ColumnData::F64(values) => values
                    .iter()
                    .copied()
                    .map(|value| value.map(Value::F64))
                    .collect::<Vec<_>>(),
                _ => panic!("filter changed the column storage type"),
            };
            assert_eq!(values, expected, "wrong rows for {comparison:?}");
        }
    }

    #[test]
    fn case_filter_replacement_undo_and_redo_restore_selection_masks() {
        let mut history = DatasetHistory::new(sample_dataset());
        let first = history
            .apply(DatasetOperation::SetFilter {
                column: "score".to_owned(),
                comparison: FilterComparison::Greater,
                value: Some(Value::F64(1.0)),
            })
            .unwrap();
        assert_eq!(first.revision, 1);
        assert_eq!(
            history.current_dataset().analysis_view().unwrap().columns()[0].data(),
            &ColumnData::F64(vec![Some(4.0)])
        );

        let replacement = history
            .apply(DatasetOperation::SetFilter {
                column: "score".to_owned(),
                comparison: FilterComparison::Equal,
                value: Some(Value::F64(1.0)),
            })
            .unwrap();
        assert_eq!(replacement.revision, 2);
        assert_eq!(
            history.current_dataset().analysis_view().unwrap().columns()[0].data(),
            &ColumnData::F64(vec![Some(1.0)])
        );

        let undone = history.undo().unwrap();
        assert_eq!(undone.revision, 3);
        assert!(undone.filter_active);
        assert_eq!(
            history.current_dataset().analysis_view().unwrap().columns()[0].data(),
            &ColumnData::F64(vec![Some(4.0)])
        );
        let redone = history.redo().unwrap();
        assert_eq!(redone.revision, 4);
        assert!(redone.filter_active);
        assert_eq!(
            history.current_dataset().analysis_view().unwrap().columns()[0].data(),
            &ColumnData::F64(vec![Some(1.0)])
        );
    }

    #[test]
    fn case_filter_mask_is_not_recomputed_by_cell_or_missing_metadata_edits() {
        let mut history = DatasetHistory::new(sample_dataset());
        history
            .apply(DatasetOperation::SetFilter {
                column: "score".to_owned(),
                comparison: FilterComparison::Greater,
                value: Some(Value::F64(1.0)),
            })
            .unwrap();
        history
            .apply(DatasetOperation::SetUserMissing {
                column: "score".to_owned(),
                values: vec![Value::F64(99.0), Value::F64(4.0)],
            })
            .unwrap();
        let after_missing_metadata_edit = history.current_dataset().analysis_view().unwrap();
        assert_eq!(
            after_missing_metadata_edit.columns()[0].data(),
            &ColumnData::F64(vec![Some(4.0)])
        );
        assert_eq!(after_missing_metadata_edit.info().columns[0].n_missing, 1);

        history
            .apply(DatasetOperation::EditCell {
                column: "score".to_owned(),
                row: 3,
                value: Some(Value::F64(0.5)),
            })
            .unwrap();
        let after_cell_edit = history.current_dataset().analysis_view().unwrap();
        assert_eq!(
            after_cell_edit.columns()[0].data(),
            &ColumnData::F64(vec![Some(0.5)])
        );
        assert_eq!(after_cell_edit.info().columns[0].n_missing, 0);
        assert!(history.info().filter_active);
    }

    #[test]
    fn case_filter_treats_signed_zero_as_equal() {
        let score = Column::new(
            "score",
            ColumnData::F64(vec![Some(-0.0), Some(0.0), Some(-1.0), Some(1.0)]),
        )
        .unwrap();
        let dataset = Dataset::new("filter.zero", "Filter signed zero", 4, vec![score]).unwrap();
        let mut history = DatasetHistory::new(dataset);
        history
            .apply(DatasetOperation::SetFilter {
                column: "score".to_owned(),
                comparison: FilterComparison::Equal,
                value: Some(Value::F64(0.0)),
            })
            .unwrap();
        assert_eq!(
            history.current_dataset().analysis_view().unwrap().columns()[0].data(),
            &ColumnData::F64(vec![Some(-0.0), Some(0.0)])
        );
    }

    #[test]
    fn case_filter_missingness_includes_user_and_system_missing_and_tracks_sort() {
        let mut history = DatasetHistory::new(sample_dataset());
        let filtered = history
            .apply(DatasetOperation::SetFilter {
                column: "score".to_owned(),
                comparison: FilterComparison::IsMissing,
                value: None,
            })
            .unwrap();
        assert_eq!(filtered.revision, 1);
        assert!(filtered.filter_active);
        assert_eq!(filtered.n_rows, 4);
        assert_eq!(
            history.current_dataset().analysis_view().unwrap().columns()[0].data(),
            &ColumnData::F64(vec![None, Some(99.0)])
        );

        let sorted = history
            .apply(DatasetOperation::SortRows {
                column: "score".to_owned(),
                descending: false,
            })
            .unwrap();
        assert_eq!(sorted.revision, 2);
        assert!(sorted.filter_active);
        assert_eq!(
            history.current_dataset().analysis_view().unwrap().columns()[0].data(),
            &ColumnData::F64(vec![None, Some(99.0)])
        );
        assert_eq!(history.undo().unwrap().revision, 3);
        assert_eq!(
            history.current_dataset().analysis_view().unwrap().columns()[0].data(),
            &ColumnData::F64(vec![None, Some(99.0)])
        );

        let cleared = history.apply(DatasetOperation::ClearFilter).unwrap();
        assert_eq!(cleared.revision, 4);
        assert!(!cleared.filter_active);
        assert_eq!(
            history
                .current_dataset()
                .analysis_view()
                .unwrap()
                .row_count(),
            4
        );
        let restored_filter = history.undo().unwrap();
        assert_eq!(restored_filter.revision, 5);
        assert!(restored_filter.filter_active);
        assert_eq!(
            history
                .current_dataset()
                .analysis_view()
                .unwrap()
                .row_count(),
            2
        );
        let cleared_again = history.redo().unwrap();
        assert_eq!(cleared_again.revision, 6);
        assert!(!cleared_again.filter_active);
        assert!(matches!(
            history.apply(DatasetOperation::ClearFilter),
            Err(DataError::NoActiveFilter)
        ));
        assert_eq!(history.info().revision, 6);
    }

    #[test]
    fn invalid_filter_values_leave_revision_and_selection_unchanged() {
        let mut history = DatasetHistory::new(sample_dataset());
        assert!(matches!(
            history.apply(DatasetOperation::SetFilter {
                column: "score".to_owned(),
                comparison: FilterComparison::Equal,
                value: None,
            }),
            Err(DataError::InvalidFilterValue { .. })
        ));
        assert!(matches!(
            history.apply(DatasetOperation::SetFilter {
                column: "score".to_owned(),
                comparison: FilterComparison::Equal,
                value: Some(Value::Str("1".to_owned())),
            }),
            Err(DataError::ValueTypeMismatch { .. })
        ));
        assert!(matches!(
            history.apply(DatasetOperation::SetFilter {
                column: "score".to_owned(),
                comparison: FilterComparison::IsMissing,
                value: Some(Value::F64(1.0)),
            }),
            Err(DataError::InvalidFilterValue { .. })
        ));
        assert_eq!(history.info().revision, 0);
        assert!(!history.info().filter_active);
        assert!(!history.info().can_undo);
    }

    #[test]
    fn compound_case_filter_supports_and_or_missingness_and_reversible_history() {
        let mut history = DatasetHistory::new(sample_dataset());
        let and_filter = history
            .apply(DatasetOperation::SetFilterGroup {
                logic: FilterLogic::And,
                predicates: vec![
                    FilterPredicate {
                        column: "score".to_owned(),
                        comparison: FilterComparison::Greater,
                        value: Some(Value::F64(1.0)),
                    },
                    FilterPredicate {
                        column: "group".to_owned(),
                        comparison: FilterComparison::IsMissing,
                        value: None,
                    },
                ],
            })
            .unwrap();
        assert_eq!(and_filter.revision, 1);
        let and_view = history.current_dataset().analysis_view().unwrap();
        assert_eq!(and_view.row_count(), 1);
        assert_eq!(
            and_view.columns()[0].data(),
            &ColumnData::F64(vec![Some(4.0)])
        );
        assert_eq!(and_view.columns()[1].data(), &ColumnData::Str(vec![None]));

        let or_filter = history
            .apply(DatasetOperation::SetFilterGroup {
                logic: FilterLogic::Or,
                predicates: vec![
                    FilterPredicate {
                        column: "score".to_owned(),
                        comparison: FilterComparison::IsMissing,
                        value: None,
                    },
                    FilterPredicate {
                        column: "group".to_owned(),
                        comparison: FilterComparison::Equal,
                        value: Some(Value::Str("B".to_owned())),
                    },
                ],
            })
            .unwrap();
        assert_eq!(or_filter.revision, 2);
        let or_view = history.current_dataset().analysis_view().unwrap();
        assert_eq!(or_view.row_count(), 2);
        assert_eq!(
            or_view.columns()[0].data(),
            &ColumnData::F64(vec![None, Some(99.0)]),
            "system-missing and user-missing rows satisfy is_missing"
        );

        assert_eq!(history.undo().unwrap().revision, 3);
        assert_eq!(
            history.current_dataset().analysis_view().unwrap().columns()[0].data(),
            &ColumnData::F64(vec![Some(4.0)])
        );
        assert_eq!(history.redo().unwrap().revision, 4);
        assert_eq!(
            history.current_dataset().analysis_view().unwrap().columns()[0].data(),
            &ColumnData::F64(vec![None, Some(99.0)])
        );

        let before_invalid = history.info();
        assert!(matches!(
            history.apply(DatasetOperation::SetFilterGroup {
                logic: FilterLogic::And,
                predicates: vec![FilterPredicate {
                    column: "score".to_owned(),
                    comparison: FilterComparison::Equal,
                    value: Some(Value::F64(1.0)),
                }],
            }),
            Err(DataError::InvalidFilterPredicateCount {
                count: 1,
                min: 2,
                max: MAX_FILTER_PREDICATES,
            })
        ));
        let too_many = vec![
            FilterPredicate {
                column: "score".to_owned(),
                comparison: FilterComparison::Equal,
                value: Some(Value::F64(1.0)),
            };
            MAX_FILTER_PREDICATES + 1
        ];
        assert!(matches!(
            history.apply(DatasetOperation::SetFilterGroup {
                logic: FilterLogic::Or,
                predicates: too_many,
            }),
            Err(DataError::InvalidFilterPredicateCount { .. })
        ));
        assert!(matches!(
            history.apply(DatasetOperation::SetFilterGroup {
                logic: FilterLogic::And,
                predicates: vec![
                    FilterPredicate {
                        column: "score".to_owned(),
                        comparison: FilterComparison::Greater,
                        value: Some(Value::F64(1.0)),
                    },
                    FilterPredicate {
                        column: "group".to_owned(),
                        comparison: FilterComparison::Equal,
                        value: Some(Value::F64(2.0)),
                    },
                ],
            }),
            Err(DataError::ValueTypeMismatch { .. })
        ));
        assert_eq!(history.info(), before_invalid);
        assert_eq!(
            history.current_dataset().analysis_view().unwrap().columns()[0].data(),
            &ColumnData::F64(vec![None, Some(99.0)])
        );
    }

    #[test]
    fn split_groups_use_native_order_for_all_storage_types_and_merge_signed_zero() {
        let cases = vec![
            (
                "f64",
                Column::new(
                    "key",
                    ColumnData::F64(vec![Some(-0.0), Some(0.0), Some(1.0), None]),
                )
                .unwrap(),
                vec![Some(Value::F64(0.0)), Some(Value::F64(1.0)), None],
            ),
            (
                "i64",
                Column::new(
                    "key",
                    ColumnData::I64(vec![Some(2), Some(-1), None, Some(2)]),
                )
                .unwrap(),
                vec![Some(Value::I64(-1)), Some(Value::I64(2)), None],
            ),
            (
                "str",
                Column::new(
                    "key",
                    ColumnData::Str(vec![
                        Some("z".to_owned()),
                        Some("a".to_owned()),
                        None,
                        Some("z".to_owned()),
                    ]),
                )
                .unwrap(),
                vec![
                    Some(Value::Str("a".to_owned())),
                    Some(Value::Str("z".to_owned())),
                    None,
                ],
            ),
            (
                "bool",
                Column::new(
                    "key",
                    ColumnData::Bool(vec![Some(true), Some(false), None, Some(true)]),
                )
                .unwrap(),
                vec![Some(Value::Bool(false)), Some(Value::Bool(true)), None],
            ),
            (
                "date",
                Column::new(
                    "key",
                    ColumnData::Date(vec![Some(2), Some(-1), None, Some(2)]),
                )
                .unwrap(),
                vec![Some(Value::Date(-1)), Some(Value::Date(2)), None],
            ),
            (
                "datetime",
                Column::new(
                    "key",
                    ColumnData::DateTime(vec![Some(20), Some(-10), None, Some(20)]),
                )
                .unwrap(),
                vec![Some(Value::DateTime(-10)), Some(Value::DateTime(20)), None],
            ),
        ];

        for (name, column, expected_keys) in cases {
            let dataset = Dataset::new(
                format!("split.{name}"),
                format!("{name} groups"),
                4,
                vec![column],
            )
            .unwrap();
            let mut history = DatasetHistory::new(dataset);
            history
                .apply(DatasetOperation::SetSplitColumns {
                    columns: vec!["key".to_owned()],
                })
                .unwrap();
            let split = history.current_dataset().split_groups().unwrap();
            assert_eq!(split.columns, vec!["key"]);
            assert_eq!(
                split
                    .groups
                    .iter()
                    .map(|group| group.values()[0].clone())
                    .collect::<Vec<_>>(),
                expected_keys,
                "wrong sorted keys for {name}"
            );
            let mut grouped_row_count = 0;
            for (group_index, group) in split.groups.iter().enumerate() {
                assert!(group.row_count() > 0);
                grouped_row_count += group.row_count();
                let grouped_dataset = history
                    .current_dataset()
                    .materialize_split_group(&split, group_index, &AtomicBool::new(false))
                    .unwrap();
                assert_eq!(grouped_dataset.row_count(), group.row_count());
                assert!(grouped_dataset.info().split_cols.is_empty());
            }
            assert_eq!(grouped_row_count, 4);
        }
    }

    #[test]
    fn split_group_snapshots_are_bound_to_their_mutated_dataset_copy() {
        let dataset = Dataset::new(
            "split.clone_snapshot",
            "Split snapshot copy",
            3,
            vec![
                Column::new("key", ColumnData::I64(vec![Some(1), Some(1), Some(2)])).unwrap(),
                Column::new("score", ColumnData::I64(vec![Some(10), Some(20), Some(30)])).unwrap(),
            ],
        )
        .unwrap();
        let mut split_source = DatasetHistory::new(dataset.clone());
        let mut diverged_copy = DatasetHistory::new(dataset);

        split_source
            .apply(DatasetOperation::SetSplitColumns {
                columns: vec!["key".to_owned()],
            })
            .unwrap();
        split_source
            .apply(DatasetOperation::SetMeasure {
                column: "key".to_owned(),
                measure: Measure::Nominal,
            })
            .unwrap();
        diverged_copy
            .apply(DatasetOperation::EditCell {
                column: "key".to_owned(),
                row: 1,
                value: Some(Value::I64(2)),
            })
            .unwrap();
        diverged_copy
            .apply(DatasetOperation::SetSplitColumns {
                columns: vec!["key".to_owned()],
            })
            .unwrap();

        assert_eq!(split_source.info().revision, diverged_copy.info().revision);
        assert_eq!(
            split_source.info().split_cols,
            diverged_copy.info().split_cols
        );
        let groups = split_source.current_dataset().split_groups().unwrap();
        let source_clone = split_source.current_dataset().clone();
        assert!(source_clone
            .materialize_split_group(&groups, 0, &AtomicBool::new(false))
            .is_ok());
        assert_eq!(
            diverged_copy.current_dataset().materialize_split_group(
                &groups,
                0,
                &AtomicBool::new(false),
            ),
            Err(DataError::SplitGroupSnapshotMismatch)
        );
    }

    #[test]
    fn split_columns_history_tracks_indices_across_rename_and_drop() {
        let mut history = DatasetHistory::new(sample_dataset());
        let split = history
            .apply(DatasetOperation::SetSplitColumns {
                columns: vec!["group".to_owned(), "score".to_owned()],
            })
            .unwrap();
        assert_eq!(split.revision, 1);
        assert_eq!(split.split_cols, vec![1, 0]);

        let renamed = history
            .apply(DatasetOperation::RenameColumn {
                column: "group".to_owned(),
                new_name: "cohort".to_owned(),
            })
            .unwrap();
        assert_eq!(renamed.split_cols, vec![1, 0]);

        let dropped = history
            .apply(DatasetOperation::DropColumn {
                column: "score".to_owned(),
            })
            .unwrap();
        assert_eq!(dropped.split_cols, vec![0]);
        assert_eq!(
            history.current_dataset().column("cohort").unwrap().name(),
            "cohort"
        );

        let restored = history.undo().unwrap();
        assert_eq!(restored.split_cols, vec![1, 0]);
        assert!(history.current_dataset().column("score").is_some());
        let dropped_again = history.redo().unwrap();
        assert_eq!(dropped_again.split_cols, vec![0]);

        let cleared = history
            .apply(DatasetOperation::SetSplitColumns {
                columns: Vec::new(),
            })
            .unwrap();
        assert!(cleared.split_cols.is_empty());
        assert_eq!(history.undo().unwrap().split_cols, vec![0]);

        let dropped_split_column = history
            .apply(DatasetOperation::DropColumn {
                column: "cohort".to_owned(),
            })
            .unwrap();
        assert!(dropped_split_column.split_cols.is_empty());
        assert_eq!(history.undo().unwrap().split_cols, vec![0]);
        assert!(history.redo().unwrap().split_cols.is_empty());
    }

    #[test]
    fn split_groups_respect_filter_and_reject_invalid_or_excessive_configs_atomically() {
        let region = Column::new(
            "region",
            ColumnData::Str(vec![
                Some("B".to_owned()),
                Some("A".to_owned()),
                Some("B".to_owned()),
                Some("A".to_owned()),
                None,
                Some("A".to_owned()),
                Some("B".to_owned()),
                Some("X".to_owned()),
            ]),
        )
        .unwrap()
        .with_user_missing(vec![Value::Str("X".to_owned())])
        .unwrap();
        let dataset = Dataset::new(
            "split.filtered",
            "Filtered split",
            8,
            vec![
                region,
                Column::new(
                    "year",
                    ColumnData::I64(vec![
                        Some(2),
                        Some(2),
                        Some(1),
                        Some(1),
                        Some(2),
                        Some(1),
                        Some(2),
                        Some(2),
                    ]),
                )
                .unwrap(),
                Column::new(
                    "score",
                    ColumnData::I64(vec![
                        Some(10),
                        Some(20),
                        Some(30),
                        Some(40),
                        Some(50),
                        Some(60),
                        Some(70),
                        Some(80),
                    ]),
                )
                .unwrap(),
            ],
        )
        .unwrap();
        let mut history = DatasetHistory::new(dataset);
        history
            .apply(DatasetOperation::SetSplitColumns {
                columns: vec!["region".to_owned(), "year".to_owned()],
            })
            .unwrap();
        let all_groups = history.current_dataset().split_groups().unwrap();
        assert_eq!(all_groups.groups.len(), 5);
        assert_eq!(
            all_groups.groups[0].values(),
            &[Some(Value::Str("A".to_owned())), Some(Value::I64(1))]
        );
        let first_group = history
            .current_dataset()
            .materialize_split_group(&all_groups, 0, &AtomicBool::new(false))
            .unwrap();
        assert_eq!(
            first_group.columns()[2].data(),
            &ColumnData::I64(vec![Some(40), Some(60)])
        );
        assert_eq!(all_groups.groups[4].values(), &[None, Some(Value::I64(2))]);
        let missing_group = history
            .current_dataset()
            .materialize_split_group(&all_groups, 4, &AtomicBool::new(false))
            .unwrap();
        assert_eq!(missing_group.row_count(), 2);
        assert_eq!(
            missing_group.columns()[0].data(),
            &ColumnData::Str(vec![None, Some("X".to_owned())])
        );
        assert_eq!(
            history.current_dataset().materialize_split_group(
                &all_groups,
                all_groups.groups.len(),
                &AtomicBool::new(false),
            ),
            Err(DataError::InvalidSplitGroupIndex {
                index: all_groups.groups.len(),
                group_count: all_groups.groups.len(),
            })
        );

        history
            .apply(DatasetOperation::SetFilter {
                column: "score".to_owned(),
                comparison: FilterComparison::Greater,
                value: Some(Value::I64(30)),
            })
            .unwrap();
        assert_eq!(
            history.current_dataset().materialize_split_group(
                &all_groups,
                0,
                &AtomicBool::new(false),
            ),
            Err(DataError::SplitGroupSnapshotMismatch)
        );
        let filtered = history.current_dataset().split_groups().unwrap();
        assert_eq!(filtered.groups.len(), 3);
        assert_eq!(
            filtered
                .groups
                .iter()
                .map(|group| group.row_count())
                .sum::<usize>(),
            5
        );
        assert_eq!(
            filtered.groups[0].values(),
            &[Some(Value::Str("A".to_owned())), Some(Value::I64(1))]
        );
        let filtered_first = history
            .current_dataset()
            .materialize_split_group(&filtered, 0, &AtomicBool::new(false))
            .unwrap();
        assert_eq!(
            filtered_first.columns()[2].data(),
            &ColumnData::I64(vec![Some(40), Some(60)])
        );
        assert_eq!(
            filtered.groups[1].values(),
            &[Some(Value::Str("B".to_owned())), Some(Value::I64(2))]
        );
        let filtered_second = history
            .current_dataset()
            .materialize_split_group(&filtered, 1, &AtomicBool::new(false))
            .unwrap();
        assert_eq!(
            filtered_second.columns()[2].data(),
            &ColumnData::I64(vec![Some(70)])
        );
        assert_eq!(filtered.groups[2].values(), &[None, Some(Value::I64(2))]);
        let filtered_missing = history
            .current_dataset()
            .materialize_split_group(&filtered, 2, &AtomicBool::new(false))
            .unwrap();
        assert_eq!(
            filtered_missing.columns()[2].data(),
            &ColumnData::I64(vec![Some(50), Some(80)])
        );
        let cancelled = AtomicBool::new(true);
        assert_eq!(
            history
                .current_dataset()
                .split_groups_cancellable(&cancelled),
            Err(DataError::Cancelled)
        );
        assert_eq!(
            history
                .current_dataset()
                .materialize_split_group(&filtered, 0, &cancelled),
            Err(DataError::Cancelled)
        );

        let before_invalid = history.info();
        assert!(matches!(
            history.apply(DatasetOperation::SetSplitColumns {
                columns: vec!["region".to_owned(), "region".to_owned()],
            }),
            Err(DataError::DuplicateSplitColumn(_))
        ));
        assert_eq!(history.info(), before_invalid);
        assert!(matches!(
            history.apply(DatasetOperation::SetSplitColumns {
                columns: vec!["missing".to_owned()],
            }),
            Err(DataError::UnknownColumnName(_))
        ));
        assert_eq!(history.info(), before_invalid);
        assert!(history
            .current_dataset()
            .materialize_split_group(&filtered, 0, &AtomicBool::new(false))
            .is_ok());

        let columns = (0..=MAX_SPLIT_COLUMNS)
            .map(|index| {
                Column::new(format!("g{index}"), ColumnData::Bool(vec![Some(true)])).unwrap()
            })
            .collect();
        let too_many_columns =
            Dataset::new("split.columns", "Too many columns", 1, columns).unwrap();
        let mut too_many_history = DatasetHistory::new(too_many_columns);
        let names = (0..=MAX_SPLIT_COLUMNS)
            .map(|index| format!("g{index}"))
            .collect();
        assert!(matches!(
            too_many_history.apply(DatasetOperation::SetSplitColumns { columns: names }),
            Err(DataError::TooManySplitColumns { .. })
        ));
        assert_eq!(too_many_history.info().revision, 0);

        let values = (0..=MAX_SPLIT_GROUPS as i64).map(Some).collect::<Vec<_>>();
        let too_many_groups = Dataset::new(
            "split.groups",
            "Too many groups",
            values.len(),
            vec![Column::new("key", ColumnData::I64(values)).unwrap()],
        )
        .unwrap();
        let mut too_many_group_history = DatasetHistory::new(too_many_groups);
        too_many_group_history
            .apply(DatasetOperation::SetSplitColumns {
                columns: vec!["key".to_owned()],
            })
            .unwrap();
        assert_eq!(
            too_many_group_history.current_dataset().split_groups(),
            Err(DataError::TooManySplitGroups {
                limit: MAX_SPLIT_GROUPS,
            })
        );
    }

    #[test]
    fn invalid_row_permutations_are_rejected_before_any_column_changes() {
        let mut dataset = sample_dataset();
        let original_columns = dataset.columns().to_vec();
        assert!(matches!(
            dataset.apply_row_permutation(&[0, 0, 2, 3]),
            Err(DataError::InvalidRowPermutation {
                reason: "row index is duplicated",
                ..
            })
        ));
        assert_eq!(dataset.columns(), original_columns.as_slice());
    }

    #[test]
    fn failed_mutations_leave_dataset_revision_and_history_unchanged() {
        let mut history = DatasetHistory::new(sample_dataset());
        assert!(matches!(
            history.apply(DatasetOperation::RenameColumn {
                column: "group".to_owned(),
                new_name: "score".to_owned(),
            }),
            Err(DataError::DuplicateColumnName(_))
        ));
        assert!(matches!(
            history.apply(DatasetOperation::EditCell {
                column: "score".to_owned(),
                row: 0,
                value: Some(Value::Str("wrong type".to_owned())),
            }),
            Err(DataError::ValueTypeMismatch { .. })
        ));
        assert!(matches!(
            history.apply(DatasetOperation::EditCell {
                column: "score".to_owned(),
                row: 4,
                value: Some(Value::F64(1.0)),
            }),
            Err(DataError::UnknownRow { .. })
        ));
        assert_eq!(history.info().revision, 0);
        assert!(!history.info().can_undo);
        assert!(!history.info().can_redo);
        assert_eq!(history.current_dataset().columns()[1].name(), "group");
        assert!(matches!(history.redo(), Err(DataError::NoRedoAvailable)));
    }

    #[test]
    fn mutation_history_retains_only_the_latest_32_operations() {
        let mut history = DatasetHistory::new(sample_dataset());
        history
            .apply(DatasetOperation::SetMeasure {
                column: "group".to_owned(),
                measure: Measure::Ordinal,
            })
            .unwrap();
        for version in 0..32 {
            let mut labels = BTreeMap::new();
            labels.insert("A".to_owned(), format!("version {version}"));
            history
                .apply(DatasetOperation::SetValueLabels {
                    column: "group".to_owned(),
                    labels,
                })
                .unwrap();
        }
        assert_eq!(history.info().revision, 33);
        assert!(history.info().can_undo);
        assert!(!history.info().can_redo);

        for _ in 0..32 {
            history.undo().unwrap();
        }
        let oldest_retained_state = history.info();
        assert_eq!(oldest_retained_state.revision, 65);
        assert!(!oldest_retained_state.can_undo);
        assert!(oldest_retained_state.can_redo);
        assert_eq!(
            history.current_dataset().columns()[1].measure(),
            Measure::Ordinal,
            "the first operation is outside the retained undo window"
        );
        assert!(history.current_dataset().columns()[1]
            .value_labels()
            .is_empty());
        assert!(matches!(history.undo(), Err(DataError::NoUndoAvailable)));
        assert_eq!(history.info(), oldest_retained_state);

        for _ in 0..32 {
            history.redo().unwrap();
        }
        let newest_state = history.info();
        assert_eq!(newest_state.revision, 97);
        assert!(newest_state.can_undo);
        assert!(!newest_state.can_redo);
        assert_eq!(
            history.current_dataset().columns()[1]
                .value_labels()
                .get("A")
                .map(String::as_str),
            Some("version 31")
        );
        assert!(matches!(history.redo(), Err(DataError::NoRedoAvailable)));
        assert_eq!(history.info(), newest_state);
    }

    #[test]
    fn frequency_weights_validate_atomically_and_follow_history_and_analysis_views() {
        let dataset = Dataset::new(
            "weights.history",
            "Frequency weight history",
            4,
            vec![
                Column::new(
                    "score",
                    ColumnData::F64(vec![Some(4.0), Some(1.0), Some(3.0), Some(2.0)]),
                )
                .unwrap(),
                Column::new(
                    "group",
                    ColumnData::Str(vec![
                        Some("A".to_owned()),
                        Some("A".to_owned()),
                        Some("B".to_owned()),
                        Some("B".to_owned()),
                    ]),
                )
                .unwrap(),
                Column::new(
                    "freq",
                    ColumnData::I64(vec![Some(4), Some(1), Some(3), Some(2)]),
                )
                .unwrap(),
            ],
        )
        .unwrap();
        let mut history = DatasetHistory::new(dataset);
        let selected = history
            .apply(DatasetOperation::SetWeightColumn {
                column: Some("freq".to_owned()),
            })
            .unwrap();
        assert_eq!(selected.weight_col, Some(2));
        assert_eq!(
            history.current_dataset().frequency_weights().unwrap(),
            Some(vec![Some(4), Some(1), Some(3), Some(2)])
        );

        let before_invalid_edit = history.info();
        assert!(matches!(
            history.apply(DatasetOperation::EditCell {
                column: "freq".to_owned(),
                row: 0,
                value: Some(Value::I64(-1)),
            }),
            Err(DataError::InvalidFrequencyWeight { .. })
        ));
        assert_eq!(history.info(), before_invalid_edit);
        assert_eq!(
            history.current_dataset().value("freq", 0),
            Some(Value::I64(4))
        );

        history
            .apply(DatasetOperation::SortRows {
                column: "score".to_owned(),
                descending: false,
            })
            .unwrap();
        assert_eq!(
            history.current_dataset().frequency_weights().unwrap(),
            Some(vec![Some(1), Some(2), Some(3), Some(4)])
        );
        history
            .apply(DatasetOperation::SetFilter {
                column: "score".to_owned(),
                comparison: FilterComparison::Greater,
                value: Some(Value::F64(2.0)),
            })
            .unwrap();
        history
            .apply(DatasetOperation::SetSplitColumns {
                columns: vec!["group".to_owned()],
            })
            .unwrap();
        let analysis_view = history.current_dataset().analysis_view().unwrap();
        assert_eq!(analysis_view.row_count(), 2);
        assert_eq!(
            analysis_view.frequency_weights().unwrap(),
            Some(vec![Some(3), Some(4)])
        );
        let groups = analysis_view.split_groups().unwrap();
        assert_eq!(groups.groups.len(), 2);
        let group_a = analysis_view
            .materialize_split_group(&groups, 0, &AtomicBool::new(false))
            .unwrap();
        let group_b = analysis_view
            .materialize_split_group(&groups, 1, &AtomicBool::new(false))
            .unwrap();
        assert_eq!(group_a.frequency_weights().unwrap(), Some(vec![Some(4)]));
        assert_eq!(group_b.frequency_weights().unwrap(), Some(vec![Some(3)]));

        let dropped_preceding = history
            .apply(DatasetOperation::DropColumn {
                column: "score".to_owned(),
            })
            .unwrap();
        assert_eq!(dropped_preceding.weight_col, Some(1));
        assert_eq!(dropped_preceding.split_cols, vec![0]);
        let restored_preceding = history.undo().unwrap();
        assert_eq!(restored_preceding.weight_col, Some(2));
        assert_eq!(restored_preceding.split_cols, vec![1]);
        let redropped_preceding = history.redo().unwrap();
        assert_eq!(redropped_preceding.weight_col, Some(1));

        let dropped_weight = history
            .apply(DatasetOperation::DropColumn {
                column: "freq".to_owned(),
            })
            .unwrap();
        assert_eq!(dropped_weight.weight_col, None);
        assert_eq!(history.undo().unwrap().weight_col, Some(1));
        assert_eq!(history.redo().unwrap().weight_col, None);
    }

    #[test]
    fn frequency_weight_selection_survives_atomic_multi_column_undo_redo() {
        let dataset = Dataset::new(
            "weights.batch-history",
            "Frequency weight batch history",
            2,
            vec![
                Column::new("score", ColumnData::F64(vec![Some(2.0), Some(4.0)])).unwrap(),
                Column::new("freq", ColumnData::I64(vec![Some(2), Some(3)])).unwrap(),
            ],
        )
        .unwrap();
        let mut history = DatasetHistory::new(dataset);
        history
            .apply(DatasetOperation::SetWeightColumn {
                column: Some("freq".to_owned()),
            })
            .unwrap();
        history
            .apply(DatasetOperation::AddColumns {
                columns: vec![
                    Column::new("first", ColumnData::Bool(vec![Some(true), Some(false)])).unwrap(),
                    Column::new("second", ColumnData::I64(vec![Some(7), Some(8)])).unwrap(),
                ],
            })
            .unwrap();

        assert_eq!(history.info().weight_col, Some(1));
        assert_eq!(history.undo().unwrap().weight_col, Some(1));
        assert!(history.current_dataset().column("first").is_none());
        assert!(history.current_dataset().column("second").is_none());
        assert_eq!(history.undo().unwrap().weight_col, None);
        assert_eq!(history.redo().unwrap().weight_col, Some(1));
        assert_eq!(history.redo().unwrap().weight_col, Some(1));
        assert!(history.current_dataset().column("first").is_some());
        assert!(history.current_dataset().column("second").is_some());
    }

    #[test]
    fn invalid_frequency_weight_columns_do_not_change_dataset_history() {
        let cases = [
            (
                "fractional",
                Column::new("freq", ColumnData::F64(vec![Some(1.5)])).unwrap(),
                "value",
            ),
            (
                "negative",
                Column::new("freq", ColumnData::I64(vec![Some(-1)])).unwrap(),
                "value",
            ),
            (
                "too_large",
                Column::new(
                    "freq",
                    ColumnData::I64(vec![Some((MAX_FREQUENCY_WEIGHT_TOTAL + 1) as i64)]),
                )
                .unwrap(),
                "total",
            ),
            (
                "text",
                Column::new("freq", ColumnData::Str(vec![Some("2".to_owned())])).unwrap(),
                "type",
            ),
        ];
        for (dataset_id, frequency, kind) in cases {
            let dataset =
                Dataset::new(dataset_id, "Invalid frequency weight", 1, vec![frequency]).unwrap();
            let mut history = DatasetHistory::new(dataset);
            let before = history.info();
            let result = history.apply(DatasetOperation::SetWeightColumn {
                column: Some("freq".to_owned()),
            });
            match (kind, result) {
                ("type", Err(DataError::InvalidWeightColumnType { .. }))
                | ("value", Err(DataError::InvalidFrequencyWeight { .. }))
                | ("total", Err(DataError::FrequencyWeightTotalExceeded { .. })) => {}
                (expected, unexpected) => {
                    panic!("unexpected {expected} weight validation result: {unexpected:?}")
                }
            }
            assert_eq!(history.info(), before);
            assert!(history
                .current_dataset()
                .frequency_weights()
                .unwrap()
                .is_none());
        }
    }
}
