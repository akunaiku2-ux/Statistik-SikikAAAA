use std::fs::File;
use std::io::Cursor;

use parquet2::compression::CompressionOptions;
use parquet2::deserialize::{
    BinaryPageState, BooleanPageState, DefLevelsDecoder, HybridEncoded, NativePageState,
};
use parquet2::encoding::bitpacked;
use parquet2::encoding::hybrid_rle::{encode_bool, BitmapIter};
use parquet2::encoding::Encoding;
use parquet2::error::{Error as ParquetError, Result as ParquetResult};
use parquet2::metadata::{Descriptor, KeyValue, SchemaDescriptor};
use parquet2::page::{DataPage, DataPageHeader, DataPageHeaderV1, Page};
use parquet2::read::{get_page_iterator, read_metadata, BasicDecompressor};
use parquet2::schema::types::{ParquetType, PhysicalType, PrimitiveLogicalType, TimeUnit};
use parquet2::schema::Repetition;
use parquet2::types::NativeType;
use parquet2::write::{
    Compressor, DynIter, DynStreamingIterator, FileWriter, Version, WriteOptions,
};
use parquet2::FallibleStreamingIterator;

use crate::{Column, ColumnData, DataError, Dataset};

const TYPE_METADATA_KEY: &str = "statforge.storage_types";
const MAX_PARQUET_PAGE_SIZE: usize = 64 * 1024 * 1024;

impl Dataset {
    /// Reads flat primitive columns from an Apache Parquet file.
    pub fn from_parquet_file(
        dataset_id: impl Into<String>,
        name: impl Into<String>,
        path: &str,
    ) -> Result<Self, DataError> {
        let mut file = File::open(path).map_err(parquet_error)?;
        let metadata = read_metadata(&mut file).map_err(parquet_error)?;
        let fields = metadata.schema().fields();
        if fields.is_empty() {
            return Err(DataError::NoTabularColumns { format: "parquet" });
        }
        let type_hints = parquet_type_hints(&metadata, fields.len())?;
        let mut columns = fields
            .iter()
            .enumerate()
            .map(|(index, field)| {
                parquet_column(
                    field,
                    type_hints
                        .as_ref()
                        .and_then(|hints| hints.get(index).copied()),
                )
            })
            .collect::<Result<Vec<_>, _>>()?;
        for row_group in &metadata.row_groups {
            for (index, column_metadata) in row_group.columns().iter().enumerate() {
                let pages = get_page_iterator(
                    column_metadata,
                    &mut file,
                    None,
                    Vec::new(),
                    MAX_PARQUET_PAGE_SIZE,
                )
                .map_err(parquet_error)?;
                let mut pages = BasicDecompressor::new(pages, Vec::new());
                while let Some(page) = pages.next().map_err(parquet_error)? {
                    match page {
                        Page::Data(page) => append_page(&mut columns[index].1, page)?,
                        Page::Dict(_) => {
                            return Err(DataError::TabularCodec {
                                format: "parquet",
                                reason: "dictionary-encoded columns are not supported yet"
                                    .to_owned(),
                            });
                        }
                    }
                }
            }
        }
        let row_count = metadata.num_rows;
        let columns = columns
            .into_iter()
            .map(|(name, data)| Column::new(name, data))
            .collect::<Result<Vec<_>, _>>()?;
        Self::new(dataset_id, name, row_count, columns)
    }

    /// Encodes one flat Parquet row group with plain values and Snappy pages.
    pub fn to_parquet_bytes(&self) -> Result<Vec<u8>, DataError> {
        if self.columns().is_empty() {
            return Err(DataError::NoTabularColumns { format: "parquet" });
        }
        let fields = self
            .columns()
            .iter()
            .map(|column| parquet_field(column.name(), column.data()))
            .collect::<Result<Vec<_>, _>>()?;
        let schema = SchemaDescriptor::new("statforge".to_owned(), fields);
        let options = WriteOptions {
            write_statistics: false,
            version: Version::V1,
        };
        let pages = self
            .columns()
            .iter()
            .zip(schema.columns())
            .map(|(column, descriptor)| {
                column_page(column.data(), &options, &descriptor.descriptor)
            })
            .collect::<Result<Vec<_>, _>>()?;
        let columns = pages.into_iter().map(|page| {
            let compressor = Compressor::new_from_vec(
                DynIter::new(std::iter::once(Ok(page))),
                CompressionOptions::Snappy,
                Vec::new(),
            );
            Ok(DynStreamingIterator::new(compressor))
        });
        let mut writer = FileWriter::new(Cursor::new(Vec::new()), schema, options, None);
        writer.write(DynIter::new(columns)).map_err(parquet_error)?;
        let type_metadata = self
            .columns()
            .iter()
            .map(|column| storage_type_name(column.data()))
            .collect::<Vec<_>>()
            .join(",");
        writer
            .end(Some(vec![KeyValue {
                key: TYPE_METADATA_KEY.to_owned(),
                value: Some(type_metadata),
            }]))
            .map_err(parquet_error)?;
        Ok(writer.into_inner().into_inner())
    }
}

fn parquet_field(name: &str, data: &ColumnData) -> Result<ParquetType, DataError> {
    let (physical, logical) = match data {
        ColumnData::F64(_) => (PhysicalType::Double, None),
        ColumnData::I64(_) => (PhysicalType::Int64, None),
        ColumnData::Str(_) => (
            PhysicalType::ByteArray,
            Some(PrimitiveLogicalType::String),
        ),
        ColumnData::Bool(_) => (PhysicalType::Boolean, None),
        ColumnData::Date(_) => (PhysicalType::Int32, Some(PrimitiveLogicalType::Date)),
        ColumnData::DateTime(_) => (
            PhysicalType::Int64,
            Some(PrimitiveLogicalType::Timestamp {
                unit: TimeUnit::Milliseconds,
                is_adjusted_to_utc: true,
            }),
        ),
    };
    ParquetType::try_from_primitive(
        name.to_owned(),
        physical,
        Repetition::Optional,
        None,
        logical,
        None,
    )
    .map_err(parquet_error)
}

fn storage_type_name(data: &ColumnData) -> &'static str {
    match data {
        ColumnData::F64(_) => "f64",
        ColumnData::I64(_) => "i64",
        ColumnData::Str(_) => "str",
        ColumnData::Bool(_) => "bool",
        ColumnData::Date(_) => "date",
        ColumnData::DateTime(_) => "datetime",
    }
}

fn parquet_type_hints(
    metadata: &parquet2::metadata::FileMetaData,
    width: usize,
) -> Result<Option<Vec<&'static str>>, DataError> {
    let Some(value) = metadata
        .key_value_metadata
        .as_ref()
        .and_then(|entries| entries.iter().find(|entry| entry.key == TYPE_METADATA_KEY))
        .and_then(|entry| entry.value.as_deref())
    else {
        return Ok(None);
    };
    let hints = value
        .split(',')
        .map(|hint| match hint {
            "f64" => Ok("f64"),
            "i64" => Ok("i64"),
            "str" => Ok("str"),
            "bool" => Ok("bool"),
            "date" => Ok("date"),
            "datetime" => Ok("datetime"),
            _ => Err(DataError::TabularCodec {
                format: "parquet",
                reason: format!("unknown StatForge storage type: {hint}"),
            }),
        })
        .collect::<Result<Vec<_>, _>>()?;
    if hints.len() != width {
        return Err(DataError::TabularCodec {
            format: "parquet",
            reason: format!(
                "storage type metadata has {} entries for {width} columns",
                hints.len()
            ),
        });
    }
    Ok(Some(hints))
}

fn parquet_column(
    field: &ParquetType,
    hint: Option<&str>,
) -> Result<(String, ColumnData), DataError> {
    let ParquetType::PrimitiveType(primitive) = field else {
        return Err(DataError::TabularCodec {
            format: "parquet",
            reason: format!("nested column is not supported: {}", field.name()),
        });
    };
    let data = match (hint, primitive.physical_type, primitive.logical_type) {
        (Some("f64"), PhysicalType::Double, _) | (None, PhysicalType::Double, None) => {
            ColumnData::F64(Vec::new())
        }
        (Some("i64"), PhysicalType::Int64, _) | (None, PhysicalType::Int64, None) => {
            ColumnData::I64(Vec::new())
        }
        (Some("str"), PhysicalType::ByteArray, _)
        | (None, PhysicalType::ByteArray, Some(PrimitiveLogicalType::String)) => {
            ColumnData::Str(Vec::new())
        }
        (Some("bool"), PhysicalType::Boolean, _) | (None, PhysicalType::Boolean, None) => {
            ColumnData::Bool(Vec::new())
        }
        (Some("date"), PhysicalType::Int32, _)
        | (None, PhysicalType::Int32, Some(PrimitiveLogicalType::Date)) => {
            ColumnData::Date(Vec::new())
        }
        (Some("datetime"), PhysicalType::Int64, _)
        | (
            None,
            PhysicalType::Int64,
            Some(PrimitiveLogicalType::Timestamp {
                unit: TimeUnit::Milliseconds,
                ..
            }),
        ) => ColumnData::DateTime(Vec::new()),
        (Some(expected), actual, logical) => {
            return Err(DataError::TabularCodec {
                format: "parquet",
                reason: format!(
                    "storage type {expected} is incompatible with physical type {actual:?} and logical type {logical:?}"
                ),
            });
        }
        (None, unsupported, logical) => {
            return Err(DataError::TabularCodec {
                format: "parquet",
                reason: format!(
                    "unsupported physical type {unsupported:?} with logical type {logical:?}"
                ),
            });
        }
    };
    Ok((field.name().to_owned(), data))
}

fn column_page(
    data: &ColumnData,
    options: &WriteOptions,
    descriptor: &Descriptor,
) -> Result<Page, DataError> {
    match data {
        ColumnData::F64(values) => primitive_page(values, options, descriptor),
        ColumnData::I64(values) | ColumnData::DateTime(values) => {
            primitive_page(values, options, descriptor)
        }
        ColumnData::Date(values) => primitive_page(values, options, descriptor),
        ColumnData::Str(values) => binary_page(values, options, descriptor),
        ColumnData::Bool(values) => boolean_page(values, options, descriptor),
    }
    .map_err(parquet_error)
}

fn optional_buffers<T: NativeType>(values: &[Option<T>]) -> ParquetResult<(Vec<u8>, Vec<u8>)> {
    let mut validity = Cursor::new(vec![0; 4]);
    validity.set_position(4);
    let mut observed = Vec::new();
    encode_bool(
        &mut validity,
        values.iter().map(|value| {
            if let Some(value) = value {
                observed.extend_from_slice(value.to_le_bytes().as_ref());
                true
            } else {
                false
            }
        }),
    )?;
    let mut validity = validity.into_inner();
    let length = u32::try_from(validity.len() - 4)
        .map_err(|_| ParquetError::InvalidParameter("definition levels exceed u32".to_owned()))?;
    validity[..4].copy_from_slice(&length.to_le_bytes());
    Ok((observed, validity))
}

fn primitive_page<T: NativeType>(
    values: &[Option<T>],
    _options: &WriteOptions,
    descriptor: &Descriptor,
) -> ParquetResult<Page> {
    let (observed, mut buffer) = optional_buffers(values)?;
    buffer.extend_from_slice(&observed);
    data_page(values.len(), buffer, descriptor)
}

fn binary_page(
    values: &[Option<String>],
    _options: &WriteOptions,
    descriptor: &Descriptor,
) -> ParquetResult<Page> {
    let mut validity = Cursor::new(vec![0; 4]);
    validity.set_position(4);
    let mut observed = Vec::new();
    encode_bool(
        &mut validity,
        values.iter().map(|value| {
            if let Some(value) = value {
                observed.extend_from_slice(&(value.len() as u32).to_le_bytes());
                observed.extend_from_slice(value.as_bytes());
                true
            } else {
                false
            }
        }),
    )?;
    let mut buffer = validity.into_inner();
    let length = u32::try_from(buffer.len() - 4)
        .map_err(|_| ParquetError::InvalidParameter("definition levels exceed u32".to_owned()))?;
    buffer[..4].copy_from_slice(&length.to_le_bytes());
    buffer.extend_from_slice(&observed);
    data_page(values.len(), buffer, descriptor)
}

fn boolean_page(
    values: &[Option<bool>],
    _options: &WriteOptions,
    descriptor: &Descriptor,
) -> ParquetResult<Page> {
    let mut validity = Cursor::new(vec![0; 4]);
    validity.set_position(4);
    let observed = values
        .iter()
        .flatten()
        .map(|value| u8::from(*value))
        .collect::<Vec<_>>();
    encode_bool(&mut validity, values.iter().map(Option::is_some))?;
    let mut buffer = validity.into_inner();
    let length = u32::try_from(buffer.len() - 4)
        .map_err(|_| ParquetError::InvalidParameter("definition levels exceed u32".to_owned()))?;
    buffer[..4].copy_from_slice(&length.to_le_bytes());
    let mut packed = vec![0; observed.len().div_ceil(8)];
    bitpacked::encode(&observed, 1, &mut packed);
    buffer.extend_from_slice(&packed);
    data_page(values.len(), buffer, descriptor)
}

fn data_page(length: usize, buffer: Vec<u8>, descriptor: &Descriptor) -> ParquetResult<Page> {
    let num_values = i32::try_from(length)
        .map_err(|_| ParquetError::InvalidParameter("column exceeds i32 rows".to_owned()))?;
    let header = DataPageHeaderV1 {
        num_values,
        encoding: Encoding::Plain.into(),
        definition_level_encoding: Encoding::Rle.into(),
        repetition_level_encoding: Encoding::Rle.into(),
        statistics: None,
    };
    Ok(Page::Data(DataPage::new(
        DataPageHeader::V1(header),
        buffer,
        descriptor.clone(),
        Some(length),
    )))
}

fn append_page(data: &mut ColumnData, page: &DataPage) -> Result<(), DataError> {
    match data {
        ColumnData::F64(values) => append_primitive(values, page),
        ColumnData::I64(values) | ColumnData::DateTime(values) => append_primitive(values, page),
        ColumnData::Date(values) => append_primitive(values, page),
        ColumnData::Str(values) => append_binary(values, page),
        ColumnData::Bool(values) => append_boolean(values, page),
    }
    .map_err(parquet_error)
}

fn append_primitive<T: NativeType>(
    target: &mut Vec<Option<T>>,
    page: &DataPage,
) -> ParquetResult<()> {
    match NativePageState::<T, &[T]>::try_new(page, None)? {
        NativePageState::Optional(validity, values) => {
            target.extend(decode_optional(validity, values.map(Ok))?);
        }
        NativePageState::Required(values) => target.extend(values.map(Some)),
        NativePageState::RequiredDictionary(_) | NativePageState::OptionalDictionary(_, _) => {
            return Err(ParquetError::FeatureNotSupported(
                "dictionary-encoded primitive page".to_owned(),
            ));
        }
    }
    Ok(())
}

fn append_binary(target: &mut Vec<Option<String>>, page: &DataPage) -> ParquetResult<()> {
    match BinaryPageState::<Vec<Vec<u8>>>::try_new(page, None)? {
        BinaryPageState::Optional(validity, values) => {
            target.extend(decode_optional(
                validity,
                values.map(|value| value.and_then(str_from_bytes)),
            )?);
        }
        BinaryPageState::Required(values) => {
            target.extend(
                values
                    .map(|value| value.and_then(str_from_bytes))
                    .collect::<Result<Vec<_>, _>>()?
                    .into_iter()
                    .map(Some),
            );
        }
        BinaryPageState::RequiredDictionary(_) | BinaryPageState::OptionalDictionary(_, _) => {
            return Err(ParquetError::FeatureNotSupported(
                "dictionary-encoded binary page".to_owned(),
            ));
        }
    }
    Ok(())
}

fn append_boolean(target: &mut Vec<Option<bool>>, page: &DataPage) -> ParquetResult<()> {
    match BooleanPageState::try_new(page)? {
        BooleanPageState::Optional(validity, values) => {
            target.extend(decode_optional(validity, values.map(Ok))?);
        }
        BooleanPageState::Required(bitmap, length) => {
            target.extend(BitmapIter::new(bitmap, 0, length).map(Some));
        }
    }
    Ok(())
}

fn decode_optional<T: Clone, I: Iterator<Item = ParquetResult<T>>>(
    validity: DefLevelsDecoder<'_>,
    mut values: I,
) -> ParquetResult<Vec<Option<T>>> {
    match validity {
        DefLevelsDecoder::Bitmap(mut validity) => {
            let mut output = Vec::with_capacity(validity.len());
            validity.try_for_each(|run| match run? {
                HybridEncoded::Bitmap(bitmap, length) => {
                    for valid in BitmapIter::new(bitmap, 0, length) {
                        output.push(if valid {
                            values.next().transpose()?
                        } else {
                            None
                        });
                    }
                    Ok::<(), ParquetError>(())
                }
                HybridEncoded::Repeated(valid, length) => {
                    for _ in 0..length {
                        output.push(if valid {
                            values.next().transpose()?
                        } else {
                            None
                        });
                    }
                    Ok(())
                }
            })?;
            Ok(output)
        }
        DefLevelsDecoder::Levels(levels, maximum) => levels
            .map(|level| {
                if level? == maximum {
                    values.next().transpose()
                } else {
                    Ok(None)
                }
            })
            .collect(),
    }
}

fn str_from_bytes(bytes: &[u8]) -> ParquetResult<String> {
    std::str::from_utf8(bytes)
        .map(str::to_owned)
        .map_err(|error| ParquetError::OutOfSpec(error.to_string()))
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
    fn parquet_round_trip_preserves_all_storage_types_and_missing_values() {
        let source = Dataset::new(
            "source",
            "Parquet types",
            3,
            vec![
                Column::new("real", ColumnData::F64(vec![Some(1.25), None, Some(-3.5)])).unwrap(),
                Column::new("integer", ColumnData::I64(vec![Some(-7), None, Some(9)])).unwrap(),
                Column::new(
                    "text",
                    ColumnData::Str(vec![Some("Aceh β".to_owned()), None, Some(String::new())]),
                )
                .unwrap(),
                Column::new(
                    "flag",
                    ColumnData::Bool(vec![Some(true), None, Some(false)]),
                )
                .unwrap(),
                Column::new("date", ColumnData::Date(vec![Some(-1), None, Some(20_000)])).unwrap(),
                Column::new(
                    "instant",
                    ColumnData::DateTime(vec![Some(1_735_689_600_123), None, Some(-1)]),
                )
                .unwrap(),
            ],
        )
        .unwrap();
        let path = temporary_parquet_path("round-trip");
        fs::write(&path, source.to_parquet_bytes().unwrap()).unwrap();
        let mut encoded = File::open(&path).unwrap();
        let metadata = read_metadata(&mut encoded).unwrap();
        let fields = metadata.schema().fields();
        assert!(matches!(
            fields[2],
            ParquetType::PrimitiveType(ref primitive)
                if primitive.logical_type == Some(PrimitiveLogicalType::String)
        ));
        assert!(matches!(
            fields[4],
            ParquetType::PrimitiveType(ref primitive)
                if primitive.logical_type == Some(PrimitiveLogicalType::Date)
        ));
        assert!(matches!(
            fields[5],
            ParquetType::PrimitiveType(ref primitive)
                if primitive.logical_type == Some(PrimitiveLogicalType::Timestamp {
                    unit: TimeUnit::Milliseconds,
                    is_adjusted_to_utc: true,
                })
        ));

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
