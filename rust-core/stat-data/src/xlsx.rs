use calamine::{open_workbook, Data, Reader, Xlsx};
use rust_xlsxwriter::{ExcelDateTime, Format, Workbook};

use crate::{Column, ColumnData, DataError, Dataset};

const MILLIS_PER_DAY: i64 = 86_400_000;
const EXCEL_UNIX_EPOCH_DAYS: f64 = 25_569.0;
const METADATA_SHEET: &str = "__statforge_metadata";
const METADATA_MARKER: &str = "StatForge XLSX metadata v1";
static EMPTY_CELL: Data = Data::Empty;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum InferredType {
    Empty,
    I64,
    F64,
    Bool,
    Date,
    DateTime,
    Str,
}

#[derive(Debug)]
struct XlsxMetadata {
    row_count: usize,
    column_types: Vec<InferredType>,
}

impl Dataset {
    /// Reads the first worksheet from an Office Open XML workbook.
    pub fn from_xlsx_file(
        dataset_id: impl Into<String>,
        name: impl Into<String>,
        path: &str,
        has_header: bool,
    ) -> Result<Self, DataError> {
        let mut workbook: Xlsx<_> = open_workbook(path).map_err(xlsx_read_error)?;
        let sheet_names = workbook.sheet_names();
        let sheet_name = sheet_names
            .iter()
            .find(|name| name.as_str() != METADATA_SHEET)
            .cloned()
            .ok_or(DataError::NoTabularColumns { format: "xlsx" })?;
        let metadata = if sheet_names.iter().any(|name| name == METADATA_SHEET) {
            let range = workbook
                .worksheet_range(METADATA_SHEET)
                .map_err(xlsx_read_error)?;
            Some(xlsx_metadata(&range)?)
        } else {
            None
        };
        let range = workbook
            .worksheet_range(&sheet_name)
            .map_err(xlsx_read_error)?;
        let width = range.width();
        if width == 0 {
            return Err(DataError::NoTabularColumns { format: "xlsx" });
        }
        let rows = range.rows().collect::<Vec<_>>();
        let data_start = usize::from(has_header);
        if has_header && rows.is_empty() {
            return Err(DataError::NoTabularColumns { format: "xlsx" });
        }
        let names = (0..width)
            .map(|index| xlsx_column_name(rows.first(), index, has_header))
            .collect::<Vec<_>>();
        let observed_row_count = rows.len().saturating_sub(data_start);
        let row_count = metadata
            .as_ref()
            .map(|metadata| metadata.row_count)
            .unwrap_or(observed_row_count)
            .max(observed_row_count);
        let columns = names
            .into_iter()
            .enumerate()
            .map(|(index, name)| {
                let cells = (0..row_count)
                    .map(|row| {
                        rows.get(data_start + row)
                            .and_then(|values| values.get(index))
                            .unwrap_or(&EMPTY_CELL)
                    })
                    .collect::<Vec<_>>();
                let type_hint = metadata
                    .as_ref()
                    .and_then(|metadata| metadata.column_types.get(index))
                    .copied();
                xlsx_column(name, &cells, type_hint)
            })
            .collect::<Result<Vec<_>, _>>()?;
        Self::new(dataset_id, name, row_count, columns)
    }

    /// Encodes the dataset as one XLSX worksheet named `Data`.
    pub fn to_xlsx_bytes(&self) -> Result<Vec<u8>, DataError> {
        if self.columns().is_empty() {
            return Err(DataError::NoTabularColumns { format: "xlsx" });
        }
        let mut workbook = Workbook::new();
        let worksheet = workbook
            .add_worksheet()
            .set_name("Data")
            .map_err(xlsx_write_error)?;
        let missing_format = Format::new();
        let date_format = Format::new().set_num_format("yyyy-mm-dd");
        let datetime_format = Format::new().set_num_format("yyyy-mm-dd hh:mm:ss.000");
        for (column_index, column) in self.columns().iter().enumerate() {
            let column_index =
                u16::try_from(column_index).map_err(|_| DataError::TooManyColumns)?;
            worksheet
                .write_string(0, column_index, column.name())
                .map_err(xlsx_write_error)?;
            for row in 0..self.row_count() {
                let target_row = u32::try_from(row + 1).map_err(|_| DataError::LimitTooLarge)?;
                let Some(value) = column.data().value_at(row) else {
                    worksheet
                        .write_blank(target_row, column_index, &missing_format)
                        .map_err(xlsx_write_error)?;
                    continue;
                };
                match value {
                    crate::Value::F64(value) => {
                        worksheet
                            .write_number(target_row, column_index, value)
                            .map_err(xlsx_write_error)?;
                    }
                    crate::Value::I64(value) => {
                        if value.unsigned_abs() > 9_007_199_254_740_992 {
                            return Err(DataError::TabularCodec {
                                format: "xlsx",
                                reason: format!(
                                    "integer {value} cannot be represented exactly by an Excel cell"
                                ),
                            });
                        }
                        worksheet
                            .write_number(target_row, column_index, value as f64)
                            .map_err(xlsx_write_error)?;
                    }
                    crate::Value::Str(value) => {
                        worksheet
                            .write_string(target_row, column_index, &value)
                            .map_err(xlsx_write_error)?;
                    }
                    crate::Value::Bool(value) => {
                        worksheet
                            .write_boolean(target_row, column_index, value)
                            .map_err(xlsx_write_error)?;
                    }
                    crate::Value::Date(days) => {
                        let datetime = ExcelDateTime::from_serial_datetime(
                            f64::from(days) + EXCEL_UNIX_EPOCH_DAYS,
                        )
                        .map_err(xlsx_write_error)?;
                        worksheet
                            .write_datetime_with_format(
                                target_row,
                                column_index,
                                &datetime,
                                &date_format,
                            )
                            .map_err(xlsx_write_error)?;
                    }
                    crate::Value::DateTime(milliseconds) => {
                        let serial =
                            milliseconds as f64 / MILLIS_PER_DAY as f64 + EXCEL_UNIX_EPOCH_DAYS;
                        let datetime = ExcelDateTime::from_serial_datetime(serial)
                            .map_err(xlsx_write_error)?;
                        worksheet
                            .write_datetime_with_format(
                                target_row,
                                column_index,
                                &datetime,
                                &datetime_format,
                            )
                            .map_err(xlsx_write_error)?;
                    }
                }
            }
        }
        let metadata = workbook
            .add_worksheet()
            .set_name(METADATA_SHEET)
            .map_err(xlsx_write_error)?;
        metadata.set_hidden(true);
        metadata
            .write_string(0, 0, METADATA_MARKER)
            .map_err(xlsx_write_error)?;
        metadata
            .write_number(1, 0, self.row_count() as f64)
            .map_err(xlsx_write_error)?;
        for (index, column) in self.columns().iter().enumerate() {
            let column_index = u16::try_from(index).map_err(|_| DataError::TooManyColumns)?;
            metadata
                .write_string(2, column_index, xlsx_type_name(column.data()))
                .map_err(xlsx_write_error)?;
        }
        let mut bytes = Vec::new();
        workbook
            .save_to_writer(&mut bytes)
            .map_err(xlsx_write_error)?;
        Ok(bytes)
    }
}

fn xlsx_metadata(range: &calamine::Range<Data>) -> Result<XlsxMetadata, DataError> {
    let rows = range.rows().collect::<Vec<_>>();
    if !matches!(
        rows.first().and_then(|row| row.first()),
        Some(Data::String(marker)) if marker == METADATA_MARKER
    ) {
        return Err(DataError::TabularCodec {
            format: "xlsx",
            reason: "reserved metadata worksheet has an invalid marker".to_owned(),
        });
    }
    let row_count = match rows.get(1).and_then(|row| row.first()) {
        Some(Data::Int(value)) => usize::try_from(*value)
            .map_err(|_| invalid_xlsx_row_count(*value as f64))?,
        Some(Data::Float(value))
            if value.is_finite()
                && *value >= 0.0
                && *value <= usize::MAX as f64
                && value.fract() == 0.0 =>
        {
            *value as usize
        }
        Some(value) => {
            return Err(unexpected_xlsx_cell(
                value,
                "non-negative metadata row count",
            ));
        }
        None => 0,
    };
    let column_types = rows
        .get(2)
        .map(|row| {
            row.iter()
                .map(|cell| match cell {
                    Data::String(value) => parse_xlsx_type(value),
                    _ => Err(unexpected_xlsx_cell(cell, "metadata column type")),
                })
                .collect::<Result<Vec<_>, _>>()
        })
        .transpose()?
        .unwrap_or_default();
    Ok(XlsxMetadata {
        row_count,
        column_types,
    })
}

fn invalid_xlsx_row_count(value: f64) -> DataError {
    DataError::TabularCodec {
        format: "xlsx",
        reason: format!("invalid metadata row count: {value}"),
    }
}

fn xlsx_column_name(first_row: Option<&&[Data]>, index: usize, has_header: bool) -> String {
    if has_header {
        if let Some(Data::String(name)) = first_row.and_then(|row| row.get(index)) {
            if !name.trim().is_empty() {
                return name.clone();
            }
        }
    }
    format!("column_{}", index + 1)
}

fn xlsx_type_name(data: &ColumnData) -> &'static str {
    match data {
        ColumnData::F64(_) => "f64",
        ColumnData::I64(_) => "i64",
        ColumnData::Str(_) => "str",
        ColumnData::Bool(_) => "bool",
        ColumnData::Date(_) => "date",
        ColumnData::DateTime(_) => "datetime",
    }
}

fn parse_xlsx_type(value: &str) -> Result<InferredType, DataError> {
    match value {
        "f64" => Ok(InferredType::F64),
        "i64" => Ok(InferredType::I64),
        "str" => Ok(InferredType::Str),
        "bool" => Ok(InferredType::Bool),
        "date" => Ok(InferredType::Date),
        "datetime" => Ok(InferredType::DateTime),
        _ => Err(DataError::TabularCodec {
            format: "xlsx",
            reason: format!("unknown metadata column type: {value}"),
        }),
    }
}

fn xlsx_column(
    name: String,
    cells: &[&Data],
    type_hint: Option<InferredType>,
) -> Result<Column, DataError> {
    let inferred = type_hint.unwrap_or(cells.iter().try_fold(
        InferredType::Empty,
        |kind, cell| {
            Ok::<_, DataError>(merge_xlsx_types(kind, xlsx_cell_type(cell)?))
        },
    )?);
    let data = match inferred {
        InferredType::Empty | InferredType::Str => ColumnData::Str(
            cells
                .iter()
                .map(|cell| xlsx_string(cell))
                .collect::<Result<Vec<_>, _>>()?,
        ),
        InferredType::I64 => ColumnData::I64(
            cells
                .iter()
                .map(|cell| match cell {
                    Data::Empty => Ok(None),
                    Data::Int(value) => Ok(Some(*value)),
                    Data::Float(value)
                        if value.is_finite()
                            && value.fract() == 0.0
                            && *value >= i64::MIN as f64
                            && *value <= i64::MAX as f64 =>
                    {
                        Ok(Some(*value as i64))
                    }
                    _ => Err(unexpected_xlsx_cell(cell, "integer")),
                })
                .collect::<Result<Vec<_>, _>>()?,
        ),
        InferredType::F64 => ColumnData::F64(
            cells
                .iter()
                .map(|cell| match cell {
                    Data::Empty => Ok(None),
                    Data::Int(value) => Ok(Some(*value as f64)),
                    Data::Float(value) if value.is_finite() => Ok(Some(*value)),
                    _ => Err(unexpected_xlsx_cell(cell, "number")),
                })
                .collect::<Result<Vec<_>, _>>()?,
        ),
        InferredType::Bool => ColumnData::Bool(
            cells
                .iter()
                .map(|cell| match cell {
                    Data::Empty => Ok(None),
                    Data::Bool(value) => Ok(Some(*value)),
                    _ => Err(unexpected_xlsx_cell(cell, "boolean")),
                })
                .collect::<Result<Vec<_>, _>>()?,
        ),
        InferredType::Date => ColumnData::Date(
            cells
                .iter()
                .map(|cell| xlsx_datetime_millis(cell).map(|value| value.map(millis_to_days)))
                .collect::<Result<Vec<_>, _>>()?,
        ),
        InferredType::DateTime => ColumnData::DateTime(
            cells
                .iter()
                .map(|cell| xlsx_datetime_millis(cell))
                .collect::<Result<Vec<_>, _>>()?,
        ),
    };
    Column::new(name, data)
}

fn xlsx_cell_type(cell: &Data) -> Result<InferredType, DataError> {
    match cell {
        Data::Empty => Ok(InferredType::Empty),
        Data::Int(_) => Ok(InferredType::I64),
        Data::Float(value) if value.is_finite() => Ok(InferredType::F64),
        Data::Float(_) => Err(unexpected_xlsx_cell(cell, "finite number")),
        Data::String(_) | Data::DateTimeIso(_) => Ok(InferredType::Str),
        Data::Bool(_) => Ok(InferredType::Bool),
        Data::DateTime(value) if value.is_duration() => {
            Err(unexpected_xlsx_cell(cell, "date or datetime"))
        }
        Data::DateTime(value) => {
            let (_, _, _, hour, minute, second, millisecond) = value.to_ymd_hms_milli();
            if hour == 0 && minute == 0 && second == 0 && millisecond == 0 {
                Ok(InferredType::Date)
            } else {
                Ok(InferredType::DateTime)
            }
        }
        Data::DurationIso(_) | Data::Error(_) => Err(unexpected_xlsx_cell(cell, "data value")),
    }
}

fn merge_xlsx_types(left: InferredType, right: InferredType) -> InferredType {
    use InferredType::{Bool, Date, DateTime, Empty, Str, F64, I64};
    match (left, right) {
        (Empty, kind) | (kind, Empty) => kind,
        (I64, I64) => I64,
        (I64, F64) | (F64, I64) | (F64, F64) => F64,
        (Bool, Bool) => Bool,
        (Date, Date) => Date,
        (Date, DateTime) | (DateTime, Date) | (DateTime, DateTime) => DateTime,
        (Str, _) | (_, Str) => Str,
        (Bool, _) | (_, Bool) | (Date, _) | (_, Date) | (DateTime, _) | (_, DateTime) => Str,
    }
}

fn xlsx_string(cell: &Data) -> Result<Option<String>, DataError> {
    Ok(match cell {
        Data::Empty => None,
        Data::String(value) | Data::DateTimeIso(value) => Some(value.clone()),
        Data::Int(value) => Some(value.to_string()),
        Data::Float(value) if value.is_finite() => Some(value.to_string()),
        Data::Bool(value) => Some(value.to_string()),
        Data::DateTime(value) if !value.is_duration() => {
            let (year, month, day, hour, minute, second, millisecond) = value.to_ymd_hms_milli();
            Some(format!(
                "{year:04}-{month:02}-{day:02}T{hour:02}:{minute:02}:{second:02}.{millisecond:03}"
            ))
        }
        _ => return Err(unexpected_xlsx_cell(cell, "string-compatible value")),
    })
}

fn xlsx_datetime_millis(cell: &Data) -> Result<Option<i64>, DataError> {
    let Data::DateTime(value) = cell else {
        return match cell {
            Data::Empty => Ok(None),
            _ => Err(unexpected_xlsx_cell(cell, "date or datetime")),
        };
    };
    let (year, month, day, hour, minute, second, millisecond) = value.to_ymd_hms_milli();
    let days = days_from_civil(i32::from(year), u32::from(month), u32::from(day));
    days.checked_mul(MILLIS_PER_DAY)
        .and_then(|base| base.checked_add(i64::from(hour) * 3_600_000))
        .and_then(|base| base.checked_add(i64::from(minute) * 60_000))
        .and_then(|base| base.checked_add(i64::from(second) * 1_000))
        .and_then(|base| base.checked_add(i64::from(millisecond)))
        .map(Some)
        .ok_or_else(|| unexpected_xlsx_cell(cell, "supported datetime range"))
}

fn millis_to_days(milliseconds: i64) -> i32 {
    (milliseconds.div_euclid(MILLIS_PER_DAY)) as i32
}

// Howard Hinnant's civil-date transformation, shifted to the Unix epoch.
fn days_from_civil(year: i32, month: u32, day: u32) -> i64 {
    let year = year - i32::from(month <= 2);
    let era = i64::from(year).div_euclid(400);
    let year_of_era = i64::from(year) - era * 400;
    let adjusted_month = i64::from(month) + if month > 2 { -3 } else { 9 };
    let day_of_year = (153 * adjusted_month + 2) / 5 + i64::from(day) - 1;
    let day_of_era = year_of_era * 365 + year_of_era / 4 - year_of_era / 100 + day_of_year;
    era * 146_097 + day_of_era - 719_468
}

fn unexpected_xlsx_cell(cell: &Data, expected: &str) -> DataError {
    DataError::TabularCodec {
        format: "xlsx",
        reason: format!("expected {expected}, found {cell:?}"),
    }
}

fn xlsx_read_error(error: impl std::fmt::Display) -> DataError {
    DataError::TabularCodec {
        format: "xlsx",
        reason: error.to_string(),
    }
}

fn xlsx_write_error(error: impl std::fmt::Display) -> DataError {
    DataError::TabularCodec {
        format: "xlsx",
        reason: error.to_string(),
    }
}

#[cfg(test)]
mod tests {
    use std::fs;
    use std::time::{SystemTime, UNIX_EPOCH};

    use super::*;

    fn temporary_xlsx_path(test_name: &str) -> String {
        let nonce = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap()
            .as_nanos();
        std::env::temp_dir()
            .join(format!(
                "statforge-{test_name}-{}-{nonce}.xlsx",
                std::process::id()
            ))
            .to_string_lossy()
            .into_owned()
    }

    #[test]
    fn xlsx_round_trip_preserves_types_missing_values_and_unicode() {
        let source = Dataset::new(
            "source",
            "XLSX types",
            2,
            vec![
                Column::new("real", ColumnData::F64(vec![Some(1.25), None])).unwrap(),
                Column::new("integer", ColumnData::I64(vec![Some(-7), None])).unwrap(),
                Column::new(
                    "text",
                    ColumnData::Str(vec![Some("Aceh β".to_owned()), None]),
                )
                .unwrap(),
                Column::new("flag", ColumnData::Bool(vec![Some(true), None])).unwrap(),
                Column::new("date", ColumnData::Date(vec![Some(-1), None])).unwrap(),
                Column::new(
                    "instant",
                    ColumnData::DateTime(vec![Some(1_735_689_600_123), None]),
                )
                .unwrap(),
            ],
        )
        .unwrap();
        let path = temporary_xlsx_path("round-trip");
        fs::write(&path, source.to_xlsx_bytes().unwrap()).unwrap();

        let restored = Dataset::from_xlsx_file("restored", "Restored", &path, true).unwrap();
        fs::remove_file(path).unwrap();

        assert_eq!(restored.row_count(), source.row_count());
        assert_eq!(restored.columns().len(), source.columns().len());
        for (actual, expected) in restored.columns().iter().zip(source.columns()) {
            assert_eq!(actual.name(), expected.name());
            assert_eq!(actual.data(), expected.data());
        }
    }

    #[test]
    fn xlsx_rejects_integer_values_that_excel_cannot_represent_exactly() {
        let dataset = Dataset::new(
            "large",
            "Large integer",
            1,
            vec![Column::new(
                "identifier",
                ColumnData::I64(vec![Some(9_007_199_254_740_993)]),
            )
            .unwrap()],
        )
        .unwrap();
        assert!(matches!(
            dataset.to_xlsx_bytes(),
            Err(DataError::TabularCodec { format: "xlsx", .. })
        ));
    }

    #[test]
    fn malformed_xlsx_is_reported_as_a_codec_error() {
        let path = temporary_xlsx_path("malformed");
        fs::write(&path, b"not an xlsx workbook").unwrap();

        let result = Dataset::from_xlsx_file("broken", "Broken", &path, true);
        fs::remove_file(path).unwrap();

        assert!(matches!(
            result,
            Err(DataError::TabularCodec { format: "xlsx", .. })
        ));
    }

    #[test]
    fn civil_date_conversion_matches_the_unix_epoch() {
        assert_eq!(days_from_civil(1970, 1, 1), 0);
        assert_eq!(days_from_civil(1969, 12, 31), -1);
        assert_eq!(days_from_civil(2000, 2, 29), 11_016);
    }
}
