use std::fs::File;
use std::sync::Arc;

use arrow_array::{
    Array, ArrayRef, BooleanArray, Date32Array, Float64Array, Int64Array, RecordBatch,
    StringArray, TimestampMillisecondArray,
};
use arrow_schema::{DataType as ArrowDataType, Field, Schema, TimeUnit};
use parquet::arrow::arrow_reader::ParquetRecordBatchReaderBuilder;
use parquet::arrow::ArrowWriter;
use parquet::basic::Compression;
use parquet::file::properties::WriterProperties;

use crate::{Column, ColumnData, DataError, Dataset};

impl Dataset {
    /// Reads the supported Arrow logical types from an Apache Parquet file.
    pub fn from_parquet_file(
        dataset_id: impl Into<String>,
        name: impl Into<String>,
        path: &str,
    ) -> Result<Self, DataError> {
        let file = File::open(path).map_err(|error| DataError::TabularCodec {
            format: "parquet",
            reason: error.to_string(),
        })?;
        let builder = ParquetRecordBatchReaderBuilder::try_new(file).map_err(parquet_error)?;
        let schema = builder.schema().clone();
        if schema.fields().is_empty() {
            return Err(DataError::NoTabularColumns { format: "parquet" });
        }
        let mut columns = schema
            .fields()
            .iter()
            .map(|field| parquet_column(field.data_type()))
            .collect::<Result<Vec<_>, _>>()?;
        let mut row_count = 0_usize;
        for batch in builder.build().map_err(parquet_error)? {
            let batch = batch.map_err(parquet_error)?;
            row_count = row_count
                .checked_add(batch.num_rows())
                .ok_or(DataError::AllocationFailed)?;
            for (storage, array) in columns.iter_mut().zip(batch.columns()) {
                append_array(storage, array)?;
            }
        }
        let columns = schema
            .fields()
            .iter()
            .zip(columns)
            .map(|(field, data)| Column::new(field.name(), data))
            .collect::<Result<Vec<_>, _>>()?;
        Self::new(dataset_id, name, row_count, columns)
    }

    /// Encodes one Arrow record batch using Snappy compression.
    pub fn to_parquet_bytes(&self) -> Result<Vec<u8>, DataError> {
        if self.columns().is_empty() {
            return Err(DataError::NoTabularColumns { format: "parquet" });
        }
        let fields = self
            .columns()
            .iter()
            .map(|column| {
                Field::new(
                    column.name(),
                    arrow_data_type(column.data()),
                    column.data().has_missing(),
                )
            })
            .collect::<Vec<_>>();
        let schema = Arc::new(Schema::new(fields));
        let arrays = self
            .columns()
            .iter()
            .map(|column| arrow_array(column.data()))
            .collect::<Vec<_>>();
        let batch = RecordBatch::try_new(Arc::clone(&schema), arrays).map_err(arrow_error)?;
        let properties = WriterProperties::builder()
            .set_compression(Compression::SNAPPY)
            .build();
        let mut writer = ArrowWriter::try_new(Vec::new(), schema, Some(properties))
            .map_err(parquet_error)?;
        writer.write(&batch).map_err(parquet_error)?;
        writer.into_inner().map_err(parquet_error)
    }
}

fn arrow_data_type(data: &ColumnData) -> ArrowDataType {
    match data {
        ColumnData::F64(_) => ArrowDataType::Float64,
        ColumnData::I64(_) => ArrowDataType::Int64,
        ColumnData::Str(_) => ArrowDataType::Utf8,
        ColumnData::Bool(_) => ArrowDataType::Boolean,
        ColumnData::Date(_) => ArrowDataType::Date32,
        ColumnData::DateTime(_) => ArrowDataType::Timestamp(TimeUnit::Millisecond, None),
    }
}

fn arrow_array(data: &ColumnData) -> ArrayRef {
    match data {
        ColumnData::F64(values) => Arc::new(Float64Array::from(values.clone())),
        ColumnData::I64(values) => Arc::new(Int64Array::from(values.clone())),
        ColumnData::Str(values) => Arc::new(StringArray::from(values.clone())),
        ColumnData::Bool(values) => Arc::new(BooleanArray::from(values.clone())),
        ColumnData::Date(values) => Arc::new(Date32Array::from(values.clone())),
        ColumnData::DateTime(values) => {
            Arc::new(TimestampMillisecondArray::from(values.clone()))
        }
    }
}

fn parquet_column(data_type: &ArrowDataType) -> Result<ColumnData, DataError> {
    match data_type {
        ArrowDataType::Float64 => Ok(ColumnData::F64(Vec::new())),
        ArrowDataType::Int64 => Ok(ColumnData::I64(Vec::new())),
        ArrowDataType::Utf8 => Ok(ColumnData::Str(Vec::new())),
        ArrowDataType::Boolean => Ok(ColumnData::Bool(Vec::new())),
        ArrowDataType::Date32 => Ok(ColumnData::Date(Vec::new())),
        ArrowDataType::Timestamp(TimeUnit::Millisecond, _) => {
            Ok(ColumnData::DateTime(Vec::new()))
        }
        unsupported => Err(DataError::UnsupportedTabularType {
            format: "parquet",
            data_type: unsupported.to_string(),
        }),
    }
}

fn append_array(storage: &mut ColumnData, array: &ArrayRef) -> Result<(), DataError> {
    match storage {
        ColumnData::F64(values) => append_primitive::<Float64Array, f64>(values, array),
        ColumnData::I64(values) => append_primitive::<Int64Array, i64>(values, array),
        ColumnData::Str(values) => {
            let array = downcast::<StringArray>(array)?;
            values.extend((0..array.len()).map(|index| {
                (!array.is_null(index)).then(|| array.value(index).to_owned())
            }));
            Ok(())
        }
        ColumnData::Bool(values) => {
            let array = downcast::<BooleanArray>(array)?;
            values.extend(
                (0..array.len()).map(|index| (!array.is_null(index)).then(|| array.value(index))),
            );
            Ok(())
        }
        ColumnData::Date(values) => append_primitive::<Date32Array, i32>(values, array),
        ColumnData::DateTime(values) => {
            append_primitive::<TimestampMillisecondArray, i64>(values, array)
        }
    }
}

fn append_primitive<A, T>(values: &mut Vec<Option<T>>, array: &ArrayRef) -> Result<(), DataError>
where
    A: Array + 'static,
    A: PrimitiveValue<T>,
    T: Copy,
{
    let array = downcast::<A>(array)?;
    values.extend(
        (0..array.len()).map(|index| (!array.is_null(index)).then(|| array.primitive_value(index))),
    );
    Ok(())
}

trait PrimitiveValue<T> {
    fn primitive_value(&self, index: usize) -> T;
}

macro_rules! primitive_value {
    ($array:ty, $value:ty) => {
        impl PrimitiveValue<$value> for $array {
            fn primitive_value(&self, index: usize) -> $value {
                self.value(index)
            }
        }
    };
}

primitive_value!(Float64Array, f64);
primitive_value!(Int64Array, i64);
primitive_value!(Date32Array, i32);
primitive_value!(TimestampMillisecondArray, i64);

fn downcast<A: Array + 'static>(array: &ArrayRef) -> Result<&A, DataError> {
    array
        .as_any()
        .downcast_ref::<A>()
        .ok_or_else(|| DataError::UnsupportedTabularType {
            format: "parquet",
            data_type: array.data_type().to_string(),
        })
}

fn parquet_error(error: parquet::errors::ParquetError) -> DataError {
    DataError::TabularCodec {
        format: "parquet",
        reason: error.to_string(),
    }
}

fn arrow_error(error: arrow_schema::ArrowError) -> DataError {
    DataError::TabularCodec {
        format: "parquet",
        reason: error.to_string(),
    }
}

#[cfg(test)]
mod tests {
    use std::fs;
    use std::time::{SystemTime, UNIX_EPOCH};

    use super::*;

    fn temporary_parquet_path(test_name: &str) -> String {
        let nonce = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap()
            .as_nanos();
        std::env::temp_dir()
            .join(format!("statforge-{test_name}-{}-{nonce}.parquet", std::process::id()))
            .to_string_lossy()
            .into_owned()
    }

    #[test]
    fn parquet_round_trip_preserves_all_storage_types_and_system_missing() {
        let columns = vec![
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
        ];
        let source = Dataset::new("source", "Parquet types", 2, columns).unwrap();
        let path = temporary_parquet_path("round-trip");
        fs::write(&path, source.to_parquet_bytes().unwrap()).unwrap();

        let restored = Dataset::from_parquet_file("restored", "Restored", &path).unwrap();
        fs::remove_file(path).unwrap();

        assert_eq!(restored.row_count(), source.row_count());
        assert_eq!(restored.columns().len(), source.columns().len());
        for (actual, expected) in restored.columns().iter().zip(source.columns()) {
            assert_eq!(actual.name(), expected.name());
            assert_eq!(actual.data(), expected.data());
        }
    }

    #[test]
    fn malformed_parquet_is_reported_as_a_codec_error() {
        let path = temporary_parquet_path("malformed");
        fs::write(&path, b"not a parquet file").unwrap();

        let result = Dataset::from_parquet_file("broken", "Broken", &path);
        fs::remove_file(path).unwrap();

        assert!(matches!(
            result,
            Err(DataError::TabularCodec {
                format: "parquet",
                ..
            })
        ));
    }

    #[test]
    fn parquet_rejects_an_empty_schema() {
        let dataset = Dataset::new("empty", "Empty", 0, Vec::new()).unwrap();
        assert_eq!(
            dataset.to_parquet_bytes(),
            Err(DataError::NoTabularColumns { format: "parquet" })
        );
    }
}
