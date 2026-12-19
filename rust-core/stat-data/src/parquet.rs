use std::fs::File;
use std::io::Cursor;

use arrow2::array::{
    Array, BooleanArray, PrimitiveArray, Utf8Array,
};
use arrow2::chunk::Chunk;
use arrow2::datatypes::{DataType as ArrowDataType, Field, Schema, TimeUnit};
use arrow2::io::parquet::read::{infer_schema, read_metadata, FileReader};
use arrow2::io::parquet::write::{
    transverse, CompressionOptions, Encoding, FileWriter, RowGroupIterator, Version, WriteOptions,
};

use crate::{Column, ColumnData, DataError, Dataset};

impl Dataset {
    /// Reads the supported Arrow logical types from an Apache Parquet file.
    pub fn from_parquet_file(
        dataset_id: impl Into<String>,
        name: impl Into<String>,
        path: &str,
    ) -> Result<Self, DataError> {
        let mut file = File::open(path).map_err(parquet_error)?;
        let metadata = read_metadata(&mut file).map_err(parquet_error)?;
        let schema = infer_schema(&metadata).map_err(parquet_error)?;
        if schema.fields.is_empty() {
            return Err(DataError::NoTabularColumns { format: "parquet" });
        }
        let column_names = schema
            .fields
            .iter()
            .map(|field| field.name.clone())
            .collect::<Vec<_>>();
        let mut columns = schema
            .fields
            .iter()
            .map(|field| parquet_column(&field.data_type))
            .collect::<Result<Vec<_>, _>>()?;
        let row_groups = metadata.row_groups;
        let reader = FileReader::new(file, row_groups, schema, Some(8_192), None, None);
        let mut row_count = 0_usize;
        for chunk in reader {
            let chunk = chunk.map_err(parquet_error)?;
            row_count = row_count
                .checked_add(chunk.len())
                .ok_or(DataError::AllocationFailed)?;
            for (storage, array) in columns.iter_mut().zip(chunk.arrays()) {
                append_array(storage, array.as_ref())?;
            }
        }
        let columns = column_names
            .into_iter()
            .zip(columns)
            .map(|(name, data)| Column::new(name, data))
            .collect::<Result<Vec<_>, _>>()?;
        Self::new(dataset_id, name, row_count, columns)
    }

    /// Encodes one Parquet row group using Snappy compression.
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
        let schema = Schema::from(fields);
        let arrays = self
            .columns()
            .iter()
            .map(|column| arrow_array(column.data()))
            .collect::<Vec<_>>();
        let chunk = Chunk::new(arrays);
        let options = WriteOptions {
            write_statistics: true,
            compression: CompressionOptions::Snappy,
            version: Version::V2,
            data_pagesize_limit: Some(1024 * 1024),
        };
        let encodings = schema
            .fields
            .iter()
            .map(|field| transverse(&field.data_type, |_| Encoding::Plain))
            .collect();
        let row_groups = RowGroupIterator::try_new(
            std::iter::once(Ok(chunk)),
            &schema,
            options,
            encodings,
        )
        .map_err(parquet_error)?;
        let mut writer = FileWriter::try_new(Cursor::new(Vec::new()), schema, options)
            .map_err(parquet_error)?;
        for row_group in row_groups {
            writer.write(row_group.map_err(parquet_error)?).map_err(parquet_error)?;
        }
        writer.end(None).map_err(parquet_error)?;
        Ok(writer.into_inner().into_inner())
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

fn arrow_array(data: &ColumnData) -> Box<dyn Array> {
    match data {
        ColumnData::F64(values) => PrimitiveArray::<f64>::from_iter(values.iter().copied()).boxed(),
        ColumnData::I64(values) => PrimitiveArray::<i64>::from_iter(values.iter().copied()).boxed(),
        ColumnData::Str(values) => {
            Utf8Array::<i32>::from_iter(values.iter().map(Option::as_deref)).boxed()
        }
        ColumnData::Bool(values) => BooleanArray::from_iter(values.iter().copied()).boxed(),
        ColumnData::Date(values) => PrimitiveArray::<i32>::from_iter(values.iter().copied())
            .to(ArrowDataType::Date32)
            .boxed(),
        ColumnData::DateTime(values) => PrimitiveArray::<i64>::from_iter(values.iter().copied())
            .to(ArrowDataType::Timestamp(TimeUnit::Millisecond, None))
            .boxed(),
    }
}

fn parquet_column(data_type: &ArrowDataType) -> Result<ColumnData, DataError> {
    match data_type {
        ArrowDataType::Float64 => Ok(ColumnData::F64(Vec::new())),
        ArrowDataType::Int64 => Ok(ColumnData::I64(Vec::new())),
        ArrowDataType::Utf8 => Ok(ColumnData::Str(Vec::new())),
        ArrowDataType::Boolean => Ok(ColumnData::Bool(Vec::new())),
        ArrowDataType::Date32 => Ok(ColumnData::Date(Vec::new())),
        ArrowDataType::Timestamp(TimeUnit::Millisecond, _) => Ok(ColumnData::DateTime(Vec::new())),
        unsupported => Err(DataError::UnsupportedTabularType {
            format: "parquet",
            data_type: format!("{unsupported:?}"),
        }),
    }
}

fn append_array(storage: &mut ColumnData, array: &dyn Array) -> Result<(), DataError> {
    match storage {
        ColumnData::F64(values) => append_primitive::<f64>(values, array),
        ColumnData::I64(values) => append_primitive::<i64>(values, array),
        ColumnData::Str(values) => {
            let array = downcast::<Utf8Array<i32>>(array)?;
            values.extend(array.iter().map(|value| value.map(str::to_owned)));
            Ok(())
        }
        ColumnData::Bool(values) => {
            let array = downcast::<BooleanArray>(array)?;
            values.extend(array.iter());
            Ok(())
        }
        ColumnData::Date(values) => append_primitive::<i32>(values, array),
        ColumnData::DateTime(values) => append_primitive::<i64>(values, array),
    }
}

fn append_primitive<T>(
    values: &mut Vec<Option<T>>,
    array: &dyn Array,
) -> Result<(), DataError>
where
    T: arrow2::types::NativeType,
{
    let array = downcast::<PrimitiveArray<T>>(array)?;
    values.extend(array.iter().map(|value| value.copied()));
    Ok(())
}

fn downcast<A: Array + 'static>(array: &dyn Array) -> Result<&A, DataError> {
    array
        .as_any()
        .downcast_ref::<A>()
        .ok_or_else(|| DataError::UnsupportedTabularType {
            format: "parquet",
            data_type: format!("{:?}", array.data_type()),
        })
}

fn parquet_error(error: impl std::fmt::Display) -> DataError {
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
            .join(format!(
                "statforge-{test_name}-{}-{nonce}.parquet",
                std::process::id()
            ))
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
