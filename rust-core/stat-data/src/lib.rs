//! Typed in-memory dataset primitives for the StatForge engine.
//!
//! This crate keeps missing system values distinct from user-defined missing
//! codes and supports bounded, column-selective row windows. File codecs and
//! dataset mutations are intentionally separate layers.

use std::collections::{BTreeMap, HashSet};
use std::error::Error;
use std::fmt::{self, Display, Formatter};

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
        let data_type = self.data.data_type();
        for value in &values {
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
        self.user_missing = values;
        Ok(self)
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
                .data
                .value_at(row)
                .map_or(false, |value| self.user_missing.contains(&value))
    }
}

/// A dataset held entirely in memory. Revisions start at zero and will be
/// incremented by later mutation/history operations.
#[derive(Debug, Clone, PartialEq)]
pub struct Dataset {
    dataset_id: String,
    name: String,
    row_count: usize,
    revision: u64,
    columns: Vec<Column>,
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
            filter_active: false,
            weight_col: None,
            split_cols: Vec::new(),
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
                    .map_or(false, |value| column.user_missing.contains(value));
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
    DuplicateColumnSelection(u32),
    TooManyColumns,
    OffsetTooLarge,
    LimitTooLarge,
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
            } => write!(
                f,
                "column {column} has {actual} rows; expected {expected}"
            ),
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
            Self::DuplicateColumnSelection(index) => {
                write!(f, "column index {index} was selected more than once")
            }
            Self::TooManyColumns => f.write_str("column count exceeds the v1 index range"),
            Self::OffsetTooLarge => f.write_str("row-window offset exceeds platform range"),
            Self::LimitTooLarge => f.write_str("row-window limit exceeds platform range"),
            Self::AllocationFailed => f.write_str("unable to allocate dataset window storage"),
        }
    }
}

impl Error for DataError {}

#[cfg(test)]
mod tests {
    use super::{Column, ColumnData, DataError, Dataset, Measure, Value};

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
}
