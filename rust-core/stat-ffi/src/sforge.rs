//! Bounded `.sforge` v1 reference-project archive support.
//!
//! Version 1 is a deliberately restricted ZIP32 container with one stored
//! `project.json` entry. The reader accepts standard ZIP32 producer metadata for
//! a regular file but never extracts paths or applies permission attributes.
//! The project stores a validated SEM graph and a strict binding to an
//! already-registered dataset; it does not embed or mutate the dataset. The
//! compatibility fingerprint is deterministic but non-cryptographic.

use std::fs::{self, File, OpenOptions};
use std::io::{Read, Write};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};

use stat_data::{ColumnData, Dataset, Value};
use stat_engine::SemModelSpecification;

use super::{
    allocation_error, file_io_error, object, parse_json, parse_sem_model_spec,
    validate_sem_model_dataset, BridgeError, JsonValue, MAX_MODEL_TEXT_BYTES,
};

pub(super) const FORMAT_VERSION: &str = "1.0";
pub(super) const MAX_ARCHIVE_BYTES: u64 = 16 * 1024 * 1024;
pub(super) const MAX_PROJECT_JSON_BYTES: usize = 4 * 1024 * 1024;

const ENTRY_NAME: &[u8] = b"project.json";
const LOCAL_FILE_HEADER_SIGNATURE: u32 = 0x0403_4b50;
const CENTRAL_DIRECTORY_SIGNATURE: u32 = 0x0201_4b50;
const END_OF_CENTRAL_DIRECTORY_SIGNATURE: u32 = 0x0605_4b50;
const LOCAL_FILE_HEADER_BYTES: usize = 30;
const CENTRAL_DIRECTORY_HEADER_BYTES: usize = 46;
const END_OF_CENTRAL_DIRECTORY_BYTES: usize = 22;
const ZIP_VERSION_2_0: u16 = 20;
const ZIP_TEXT_FILE_ATTRIBUTE: u16 = 0x0001;
const ZIP_DOS_DIRECTORY_ATTRIBUTE: u32 = 0x0000_0010;
const ZIP_UNIX_FILE_TYPE_MASK: u16 = 0o17_0000;
const ZIP_UNIX_REGULAR_FILE_TYPE: u16 = 0o10_0000;
const ZIP_DOS_DATE_1980_01_01: u16 = 0x0021;
const FNV1A64_OFFSET_BASIS: u64 = 0xcbf2_9ce4_8422_2325;
const FNV1A64_PRIME: u64 = 0x0000_0100_0000_01b3;

static NEXT_TEMP_SEQUENCE: AtomicU64 = AtomicU64::new(1);

#[derive(Debug, Clone)]
pub(super) struct ProjectDocument {
    pub(super) value: JsonValue,
    pub(super) project_id: String,
    pub(super) dataset_id: String,
    pub(super) revision: u64,
    model: SemModelSpecification,
    binding: Option<DatasetBinding>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub(super) struct DatasetBinding {
    row_count: u64,
    column_count: u64,
    fingerprint: String,
}

pub(super) fn parse_request(input: &str) -> Result<ProjectDocument, BridgeError> {
    if input.len() > MAX_PROJECT_JSON_BYTES {
        return Err(invalid_project_error(
            "project JSON exceeds the 4 MiB v1 limit",
        ));
    }
    let value = parse_json(input)
        .map_err(|error| invalid_project_error(&format!("invalid project JSON: {error}")))?;
    parse_project_value(value, false)
}

pub(super) fn read_project(path: &str) -> Result<ProjectDocument, BridgeError> {
    let bytes = read_archive_file(path)?;
    let payload = decode_archive(&bytes)?;
    let payload = std::str::from_utf8(payload)
        .map_err(|_| unsupported_archive_error("project.json is not valid UTF-8"))?;
    let envelope = parse_json(payload).map_err(|error| {
        unsupported_archive_error(&format!("invalid archive manifest: {error}"))
    })?;
    if envelope.get("format").and_then(JsonValue::as_str) != Some("sforge")
        || envelope.get("format_version").and_then(JsonValue::as_str) != Some(FORMAT_VERSION)
    {
        return Err(unsupported_archive_error(
            "archive format or version is unsupported",
        ));
    }
    let project = envelope
        .get("project")
        .cloned()
        .ok_or_else(|| unsupported_archive_error("archive is missing its project object"))?;
    parse_project_value(project, true)
        .map_err(|_| unsupported_archive_error("project payload violates the sforge v1.0 schema"))
}

pub(super) fn validate_dataset_binding(
    project: &ProjectDocument,
    dataset: &Dataset,
) -> Result<DatasetBinding, BridgeError> {
    if dataset.dataset_id() != project.dataset_id {
        return Err(stale_dataset_error("dataset ID does not match the project"));
    }
    if dataset.revision() != project.revision {
        return Err(stale_dataset_error(&format!(
            "project revision {} does not match current revision {}",
            project.revision,
            dataset.revision()
        )));
    }
    let binding = dataset_binding(dataset)?;
    if project
        .binding
        .as_ref()
        .is_some_and(|expected| expected != &binding)
    {
        return Err(stale_dataset_error(
            "dataset dimensions or content fingerprint do not match the project",
        ));
    }
    validate_sem_model_dataset(&project.model, dataset).map_err(|failure| {
        BridgeError::new(
            "E_INVALID_REQUEST",
            failure.message_id,
            failure.message_en,
            failure.column.as_deref().unwrap_or("model.dataset_binding"),
        )
    })?;
    Ok(binding)
}

pub(super) fn save_project(
    path: &str,
    project: &ProjectDocument,
    dataset: &Dataset,
) -> Result<String, BridgeError> {
    let binding = validate_dataset_binding(project, dataset)?;
    let project_value = project_value_with_binding(project, &binding)?;
    let envelope = object(vec![
        ("format", JsonValue::string("sforge")),
        ("format_version", JsonValue::string(FORMAT_VERSION)),
        ("project", project_value),
    ]);
    let payload = envelope.to_json();
    if payload.len() > MAX_PROJECT_JSON_BYTES {
        return Err(invalid_project_error(
            "serialized project exceeds the 4 MiB v1 limit",
        ));
    }
    let archive = encode_archive(payload.as_bytes())?;
    write_bytes_atomically(path, &archive, "project archive")?;
    Ok(object(vec![
        ("contract", JsonValue::string("1.0")),
        ("format", JsonValue::string("sforge")),
        ("format_version", JsonValue::string(FORMAT_VERSION)),
        ("status", JsonValue::string("saved")),
        ("project_id", JsonValue::string(project.project_id.clone())),
        (
            "dataset_binding",
            dataset_binding_value(&project.dataset_id, project.revision, &binding),
        ),
        ("bytes_written", JsonValue::number_usize(archive.len())),
    ])
    .to_json())
}

pub(super) fn open_result(project: &ProjectDocument, binding: &DatasetBinding) -> String {
    object(vec![
        ("contract", JsonValue::string("1.0")),
        ("format", JsonValue::string("sforge")),
        ("format_version", JsonValue::string(FORMAT_VERSION)),
        ("status", JsonValue::string("opened")),
        (
            "dataset_binding",
            dataset_binding_value(&project.dataset_id, project.revision, binding),
        ),
        ("project", project.value.clone()),
    ])
    .to_json()
}

fn parse_project_value(value: JsonValue, stored: bool) -> Result<ProjectDocument, BridgeError> {
    if value.as_object().is_none() {
        return Err(invalid_project_error("project must be a JSON object"));
    }
    if value.get("contract").and_then(JsonValue::as_str) != Some("1.0") {
        return Err(invalid_project_error("project contract must be 1.0"));
    }
    let project_id = required_project_text(&value, "project_id", "project")?;
    let _name = required_project_text(&value, "name", "project")?;
    let dataset_value = value
        .get("dataset")
        .ok_or_else(|| invalid_project_error("project.dataset is required"))?;
    if dataset_value.as_object().is_none() {
        return Err(invalid_project_error("project.dataset must be an object"));
    }
    let dataset_id = required_project_text(dataset_value, "dataset_id", "project.dataset")?;
    let revision = dataset_value
        .get("revision")
        .and_then(JsonValue::as_u64)
        .ok_or_else(|| invalid_project_error("project.dataset.revision must be u64"))?;
    let row_count = optional_u64(dataset_value, "row_count")?;
    let column_count = optional_u64(dataset_value, "column_count")?;
    let fingerprint = optional_text(dataset_value, "fingerprint")?;
    let binding_fields_present = [
        row_count.is_some(),
        column_count.is_some(),
        fingerprint.is_some(),
    ]
    .into_iter()
    .filter(|present| *present)
    .count();
    if (stored && binding_fields_present != 3)
        || (!stored && binding_fields_present != 0 && binding_fields_present != 3)
    {
        return Err(invalid_project_error(
            "dataset row_count, column_count, and fingerprint must be supplied together",
        ));
    }
    if let Some(fingerprint) = fingerprint.as_deref() {
        let digest = fingerprint.strip_prefix("fnv1a64-v1:").unwrap_or("");
        if digest.len() != 16
            || !digest
                .bytes()
                .all(|byte| byte.is_ascii_digit() || (b'a'..=b'f').contains(&byte))
        {
            return Err(invalid_project_error(
                "project.dataset.fingerprint has an unsupported format",
            ));
        }
    }
    let binding = match (row_count, column_count, fingerprint) {
        (Some(row_count), Some(column_count), Some(fingerprint)) => Some(DatasetBinding {
            row_count,
            column_count,
            fingerprint,
        }),
        _ => None,
    };
    let model_value = value
        .get("model")
        .ok_or_else(|| invalid_project_error("project.model is required"))?;
    let model = parse_sem_model_spec(model_value)?;
    Ok(ProjectDocument {
        value,
        project_id,
        dataset_id,
        revision,
        model,
        binding,
    })
}

fn required_project_text(value: &JsonValue, key: &str, path: &str) -> Result<String, BridgeError> {
    let text = value
        .get(key)
        .and_then(JsonValue::as_str)
        .ok_or_else(|| invalid_project_error(&format!("{path}.{key} must be text")))?;
    if text.trim().is_empty()
        || text.len() > MAX_MODEL_TEXT_BYTES
        || text.chars().any(char::is_control)
    {
        return Err(invalid_project_error(&format!("{path}.{key} is invalid")));
    }
    Ok(text.to_owned())
}

fn optional_u64(value: &JsonValue, key: &str) -> Result<Option<u64>, BridgeError> {
    match value.get(key) {
        None => Ok(None),
        Some(value) => value
            .as_u64()
            .map(Some)
            .ok_or_else(|| invalid_project_error(&format!("project.dataset.{key} must be u64"))),
    }
}

fn optional_text(value: &JsonValue, key: &str) -> Result<Option<String>, BridgeError> {
    match value.get(key) {
        None => Ok(None),
        Some(value) => {
            value.as_str().map(str::to_owned).map(Some).ok_or_else(|| {
                invalid_project_error(&format!("project.dataset.{key} must be text"))
            })
        }
    }
}

fn project_value_with_binding(
    project: &ProjectDocument,
    binding: &DatasetBinding,
) -> Result<JsonValue, BridgeError> {
    let mut value = project.value.clone();
    let mut dataset = value
        .get("dataset")
        .cloned()
        .ok_or_else(|| invalid_project_error("project.dataset is missing"))?;
    let JsonValue::Object(dataset_fields) = &mut dataset else {
        return Err(invalid_project_error("project.dataset must be an object"));
    };
    dataset_fields.insert(
        "row_count".to_owned(),
        JsonValue::number_u64(binding.row_count),
    );
    dataset_fields.insert(
        "column_count".to_owned(),
        JsonValue::number_u64(binding.column_count),
    );
    dataset_fields.insert(
        "fingerprint".to_owned(),
        JsonValue::string(binding.fingerprint.clone()),
    );
    let JsonValue::Object(project_fields) = &mut value else {
        return Err(invalid_project_error("project must be an object"));
    };
    project_fields.insert("dataset".to_owned(), dataset);
    Ok(value)
}

fn dataset_binding(dataset: &Dataset) -> Result<DatasetBinding, BridgeError> {
    Ok(DatasetBinding {
        row_count: u64::try_from(dataset.row_count()).map_err(|_| allocation_error())?,
        column_count: u64::try_from(dataset.columns().len()).map_err(|_| allocation_error())?,
        fingerprint: dataset_fingerprint(dataset),
    })
}

fn dataset_binding_value(dataset_id: &str, revision: u64, binding: &DatasetBinding) -> JsonValue {
    object(vec![
        ("status", JsonValue::string("matched")),
        ("dataset_id", JsonValue::string(dataset_id)),
        ("revision", JsonValue::number_u64(revision)),
        ("row_count", JsonValue::number_u64(binding.row_count)),
        ("column_count", JsonValue::number_u64(binding.column_count)),
        (
            "fingerprint",
            JsonValue::string(binding.fingerprint.clone()),
        ),
    ])
}

fn dataset_fingerprint(dataset: &Dataset) -> String {
    let mut hash = Fnv1a64::new();
    hash.bytes(b"statforge-sforge-dataset-fingerprint-v1");
    hash.bytes(dataset.dataset_id().as_bytes());
    hash.bytes(dataset.name().as_bytes());
    hash.u64(dataset.row_count() as u64);
    hash.u64(dataset.columns().len() as u64);
    for column in dataset.columns() {
        hash.bytes(column.name().as_bytes());
        match column.label() {
            Some(label) => {
                hash.tag(1);
                hash.bytes(label.as_bytes());
            }
            None => hash.tag(0),
        }
        hash.tag(match column.measure() {
            stat_data::Measure::Nominal => 1,
            stat_data::Measure::Ordinal => 2,
            stat_data::Measure::Scale => 3,
        });
        hash.bytes(column.data_type().to_string().as_bytes());
        hash.u64(column.value_labels().len() as u64);
        for (code, label) in column.value_labels() {
            hash.bytes(code.as_bytes());
            hash.bytes(label.as_bytes());
        }
        hash.u64(column.user_missing().len() as u64);
        for value in column.user_missing() {
            fingerprint_value(&mut hash, value);
        }
        fingerprint_column_data(&mut hash, column.data());
    }
    format!("fnv1a64-v1:{:016x}", hash.finish())
}

fn fingerprint_column_data(hash: &mut Fnv1a64, data: &ColumnData) {
    match data {
        ColumnData::F64(values) => {
            hash.tag(1);
            hash.u64(values.len() as u64);
            for value in values {
                match value {
                    Some(value) => {
                        hash.tag(1);
                        hash.u64(value.to_bits());
                    }
                    None => hash.tag(0),
                }
            }
        }
        ColumnData::I64(values) => {
            hash.tag(2);
            hash.u64(values.len() as u64);
            for value in values {
                match value {
                    Some(value) => {
                        hash.tag(1);
                        hash.i64(*value);
                    }
                    None => hash.tag(0),
                }
            }
        }
        ColumnData::Str(values) => {
            hash.tag(3);
            hash.u64(values.len() as u64);
            for value in values {
                match value {
                    Some(value) => {
                        hash.tag(1);
                        hash.bytes(value.as_bytes());
                    }
                    None => hash.tag(0),
                }
            }
        }
        ColumnData::Bool(values) => {
            hash.tag(4);
            hash.u64(values.len() as u64);
            for value in values {
                match value {
                    Some(value) => hash.tag(if *value { 2 } else { 1 }),
                    None => hash.tag(0),
                }
            }
        }
        ColumnData::Date(values) => {
            hash.tag(5);
            hash.u64(values.len() as u64);
            for value in values {
                match value {
                    Some(value) => {
                        hash.tag(1);
                        hash.i64(i64::from(*value));
                    }
                    None => hash.tag(0),
                }
            }
        }
        ColumnData::DateTime(values) => {
            hash.tag(6);
            hash.u64(values.len() as u64);
            for value in values {
                match value {
                    Some(value) => {
                        hash.tag(1);
                        hash.i64(*value);
                    }
                    None => hash.tag(0),
                }
            }
        }
    }
}

fn fingerprint_value(hash: &mut Fnv1a64, value: &Value) {
    match value {
        Value::F64(value) => {
            hash.tag(1);
            hash.u64(value.to_bits());
        }
        Value::I64(value) => {
            hash.tag(2);
            hash.i64(*value);
        }
        Value::Str(value) => {
            hash.tag(3);
            hash.bytes(value.as_bytes());
        }
        Value::Bool(value) => hash.tag(if *value { 5 } else { 4 }),
        Value::Date(value) => {
            hash.tag(6);
            hash.i64(i64::from(*value));
        }
        Value::DateTime(value) => {
            hash.tag(7);
            hash.i64(*value);
        }
    }
}

struct Fnv1a64(u64);

impl Fnv1a64 {
    fn new() -> Self {
        Self(FNV1A64_OFFSET_BASIS)
    }

    fn tag(&mut self, value: u8) {
        self.raw(&[value]);
    }

    fn u64(&mut self, value: u64) {
        self.raw(&value.to_le_bytes());
    }

    fn i64(&mut self, value: i64) {
        self.raw(&value.to_le_bytes());
    }

    fn bytes(&mut self, value: &[u8]) {
        self.u64(value.len() as u64);
        self.raw(value);
    }

    fn raw(&mut self, bytes: &[u8]) {
        for byte in bytes {
            self.0 ^= u64::from(*byte);
            self.0 = self.0.wrapping_mul(FNV1A64_PRIME);
        }
    }

    fn finish(&self) -> u64 {
        self.0
    }
}

fn encode_archive(payload: &[u8]) -> Result<Vec<u8>, BridgeError> {
    if payload.is_empty() || payload.len() > MAX_PROJECT_JSON_BYTES {
        return Err(unsupported_archive_error(
            "project.json is empty or exceeds the 4 MiB v1 limit",
        ));
    }
    let payload_len = u32::try_from(payload.len())
        .map_err(|_| unsupported_archive_error("project.json is too large for ZIP32"))?;
    let name_len = u16::try_from(ENTRY_NAME.len())
        .map_err(|_| unsupported_archive_error("archive entry name is too long"))?;
    let central_offset = LOCAL_FILE_HEADER_BYTES
        .checked_add(ENTRY_NAME.len())
        .and_then(|length| length.checked_add(payload.len()))
        .ok_or_else(allocation_error)?;
    let central_size = CENTRAL_DIRECTORY_HEADER_BYTES
        .checked_add(ENTRY_NAME.len())
        .ok_or_else(allocation_error)?;
    let archive_size = central_offset
        .checked_add(central_size)
        .and_then(|length| length.checked_add(END_OF_CENTRAL_DIRECTORY_BYTES))
        .ok_or_else(allocation_error)?;
    let central_offset = u32::try_from(central_offset)
        .map_err(|_| unsupported_archive_error("archive is too large for ZIP32"))?;
    let central_size = u32::try_from(central_size)
        .map_err(|_| unsupported_archive_error("central directory is too large"))?;
    if archive_size as u64 > MAX_ARCHIVE_BYTES {
        return Err(unsupported_archive_error(
            "archive exceeds the 16 MiB v1 limit",
        ));
    }

    let mut archive = Vec::new();
    archive
        .try_reserve_exact(archive_size)
        .map_err(|_| allocation_error())?;
    let checksum = crc32(payload);

    push_u32(&mut archive, LOCAL_FILE_HEADER_SIGNATURE);
    push_u16(&mut archive, ZIP_VERSION_2_0);
    push_u16(&mut archive, 0); // flags
    push_u16(&mut archive, 0); // stored, uncompressed
    push_u16(&mut archive, 0); // time
    push_u16(&mut archive, ZIP_DOS_DATE_1980_01_01);
    push_u32(&mut archive, checksum);
    push_u32(&mut archive, payload_len);
    push_u32(&mut archive, payload_len);
    push_u16(&mut archive, name_len);
    push_u16(&mut archive, 0); // extra length
    archive.extend_from_slice(ENTRY_NAME);
    archive.extend_from_slice(payload);

    push_u32(&mut archive, CENTRAL_DIRECTORY_SIGNATURE);
    push_u16(&mut archive, ZIP_VERSION_2_0); // made by
    push_u16(&mut archive, ZIP_VERSION_2_0); // required version
    push_u16(&mut archive, 0); // flags
    push_u16(&mut archive, 0); // stored, uncompressed
    push_u16(&mut archive, 0); // time
    push_u16(&mut archive, ZIP_DOS_DATE_1980_01_01);
    push_u32(&mut archive, checksum);
    push_u32(&mut archive, payload_len);
    push_u32(&mut archive, payload_len);
    push_u16(&mut archive, name_len);
    push_u16(&mut archive, 0); // extra length
    push_u16(&mut archive, 0); // comment length
    push_u16(&mut archive, 0); // disk number
    push_u16(&mut archive, 0); // internal attributes
    push_u32(&mut archive, 0); // external attributes
    push_u32(&mut archive, 0); // local header offset
    archive.extend_from_slice(ENTRY_NAME);

    push_u32(&mut archive, END_OF_CENTRAL_DIRECTORY_SIGNATURE);
    push_u16(&mut archive, 0); // disk number
    push_u16(&mut archive, 0); // central directory disk
    push_u16(&mut archive, 1); // entries on disk
    push_u16(&mut archive, 1); // total entries
    push_u32(&mut archive, central_size);
    push_u32(&mut archive, central_offset);
    push_u16(&mut archive, 0); // comment length

    debug_assert_eq!(archive.len(), archive_size);
    Ok(archive)
}

fn zip_entry_attributes_are_regular(
    version_made_by: u16,
    internal_attributes: u16,
    external_attributes: u32,
) -> bool {
    // ZIP permits a text/binary hint and producer-specific file permissions.
    // The reader consumes only the fixed-name entry bytes and never extracts
    // the entry, so permission bits are ignored; directory and non-regular
    // Unix file types remain outside this profile.
    if internal_attributes & !ZIP_TEXT_FILE_ATTRIBUTE != 0
        || external_attributes & ZIP_DOS_DIRECTORY_ATTRIBUTE != 0
    {
        return false;
    }
    let host_system = version_made_by >> 8;
    if host_system == 3 {
        let unix_mode = (external_attributes >> 16) as u16;
        let file_type = unix_mode & ZIP_UNIX_FILE_TYPE_MASK;
        return file_type == 0 || file_type == ZIP_UNIX_REGULAR_FILE_TYPE;
    }
    true
}

fn decode_archive(bytes: &[u8]) -> Result<&[u8], BridgeError> {
    if bytes.len() as u64 > MAX_ARCHIVE_BYTES {
        return Err(unsupported_archive_error(
            "archive exceeds the 16 MiB v1 limit",
        ));
    }
    let eocd_offset = bytes
        .len()
        .checked_sub(END_OF_CENTRAL_DIRECTORY_BYTES)
        .ok_or_else(|| unsupported_archive_error("ZIP end record is missing"))?;
    if read_u32(bytes, eocd_offset) != Some(END_OF_CENTRAL_DIRECTORY_SIGNATURE)
        || read_u16(bytes, eocd_offset + 4) != Some(0)
        || read_u16(bytes, eocd_offset + 6) != Some(0)
        || read_u16(bytes, eocd_offset + 8) != Some(1)
        || read_u16(bytes, eocd_offset + 10) != Some(1)
        || read_u16(bytes, eocd_offset + 20) != Some(0)
    {
        return Err(unsupported_archive_error(
            "ZIP must contain exactly one uncommented entry on one disk",
        ));
    }
    let central_size = usize::try_from(
        read_u32(bytes, eocd_offset + 12)
            .ok_or_else(|| unsupported_archive_error("ZIP end record is malformed"))?,
    )
    .map_err(|_| unsupported_archive_error("ZIP central directory size is invalid"))?;
    let central_offset = usize::try_from(
        read_u32(bytes, eocd_offset + 16)
            .ok_or_else(|| unsupported_archive_error("ZIP end record is malformed"))?,
    )
    .map_err(|_| unsupported_archive_error("ZIP central directory offset is invalid"))?;
    let expected_central_size = CENTRAL_DIRECTORY_HEADER_BYTES + ENTRY_NAME.len();
    if central_size != expected_central_size
        || central_offset.checked_add(central_size) != Some(eocd_offset)
        || read_u32(bytes, central_offset) != Some(CENTRAL_DIRECTORY_SIGNATURE)
    {
        return Err(unsupported_archive_error(
            "ZIP central directory does not match the v1 single-entry layout",
        ));
    }

    let central_name_len = read_u16(bytes, central_offset + 28)
        .ok_or_else(|| unsupported_archive_error("ZIP central directory is truncated"))?
        as usize;
    let central_extra_len = read_u16(bytes, central_offset + 30)
        .ok_or_else(|| unsupported_archive_error("ZIP central directory is truncated"))?
        as usize;
    let central_comment_len = read_u16(bytes, central_offset + 32)
        .ok_or_else(|| unsupported_archive_error("ZIP central directory is truncated"))?
        as usize;
    let version_made_by = read_u16(bytes, central_offset + 4)
        .ok_or_else(|| unsupported_archive_error("ZIP central directory is truncated"))?;
    let internal_attributes = read_u16(bytes, central_offset + 36)
        .ok_or_else(|| unsupported_archive_error("ZIP central directory is truncated"))?;
    let external_attributes = read_u32(bytes, central_offset + 38)
        .ok_or_else(|| unsupported_archive_error("ZIP central directory is truncated"))?;
    if central_name_len != ENTRY_NAME.len()
        || central_extra_len != 0
        || central_comment_len != 0
        || read_u16(bytes, central_offset + 6) != Some(ZIP_VERSION_2_0)
        || read_u16(bytes, central_offset + 8) != Some(0)
        || read_u16(bytes, central_offset + 10) != Some(0)
        || read_u16(bytes, central_offset + 34) != Some(0)
        || !zip_entry_attributes_are_regular(
            version_made_by,
            internal_attributes,
            external_attributes,
        )
        || read_u32(bytes, central_offset + 42) != Some(0)
    {
        return Err(unsupported_archive_error(
            "ZIP entry uses an unsupported flag, codec, path, or ZIP feature",
        ));
    }
    let central_name_start = central_offset + CENTRAL_DIRECTORY_HEADER_BYTES;
    if read_range(bytes, central_name_start, central_name_len) != Some(ENTRY_NAME) {
        return Err(unsupported_archive_error(
            "ZIP entry name must be exactly project.json",
        ));
    }
    let checksum = read_u32(bytes, central_offset + 16)
        .ok_or_else(|| unsupported_archive_error("ZIP central directory is truncated"))?;
    let compressed_size = usize::try_from(
        read_u32(bytes, central_offset + 20)
            .ok_or_else(|| unsupported_archive_error("ZIP central directory is truncated"))?,
    )
    .map_err(|_| unsupported_archive_error("ZIP entry size is invalid"))?;
    let uncompressed_size = usize::try_from(
        read_u32(bytes, central_offset + 24)
            .ok_or_else(|| unsupported_archive_error("ZIP central directory is truncated"))?,
    )
    .map_err(|_| unsupported_archive_error("ZIP entry size is invalid"))?;
    if compressed_size != uncompressed_size || uncompressed_size > MAX_PROJECT_JSON_BYTES {
        return Err(unsupported_archive_error(
            "ZIP entry must be stored and no larger than 4 MiB",
        ));
    }

    if read_u32(bytes, 0) != Some(LOCAL_FILE_HEADER_SIGNATURE)
        || read_u16(bytes, 4) != Some(ZIP_VERSION_2_0)
        || read_u16(bytes, 6) != Some(0)
        || read_u16(bytes, 8) != Some(0)
        || read_u16(bytes, 26) != Some(ENTRY_NAME.len() as u16)
        || read_u16(bytes, 28) != Some(0)
        || read_range(bytes, LOCAL_FILE_HEADER_BYTES, ENTRY_NAME.len()) != Some(ENTRY_NAME)
    {
        return Err(unsupported_archive_error(
            "ZIP local entry header is invalid or unsupported",
        ));
    }
    let local_checksum = read_u32(bytes, 14)
        .ok_or_else(|| unsupported_archive_error("ZIP local entry header is truncated"))?;
    let local_compressed_size = read_u32(bytes, 18)
        .ok_or_else(|| unsupported_archive_error("ZIP local entry header is truncated"))?;
    let local_uncompressed_size = read_u32(bytes, 22)
        .ok_or_else(|| unsupported_archive_error("ZIP local entry header is truncated"))?;
    if local_checksum != checksum
        || usize::try_from(local_compressed_size).ok() != Some(compressed_size)
        || usize::try_from(local_uncompressed_size).ok() != Some(uncompressed_size)
    {
        return Err(unsupported_archive_error(
            "ZIP local and central entry metadata do not match",
        ));
    }
    let payload_start = LOCAL_FILE_HEADER_BYTES + ENTRY_NAME.len();
    let payload = read_range(bytes, payload_start, uncompressed_size)
        .ok_or_else(|| unsupported_archive_error("ZIP project entry is truncated"))?;
    if payload_start.checked_add(uncompressed_size) != Some(central_offset)
        || crc32(payload) != checksum
    {
        return Err(unsupported_archive_error(
            "ZIP project entry length or CRC-32 is invalid",
        ));
    }
    Ok(payload)
}

fn read_archive_file(path: &str) -> Result<Vec<u8>, BridgeError> {
    let metadata = fs::metadata(path).map_err(|error| file_io_error(path, "inspect", &error))?;
    if !metadata.is_file() {
        return Err(unsupported_archive_error(
            "project path must refer to a regular file",
        ));
    }
    if metadata.len() > MAX_ARCHIVE_BYTES {
        return Err(unsupported_archive_error(
            "archive exceeds the 16 MiB v1 limit",
        ));
    }
    let file = File::open(path).map_err(|error| file_io_error(path, "read", &error))?;
    let metadata = file
        .metadata()
        .map_err(|error| file_io_error(path, "inspect", &error))?;
    if !metadata.is_file() || metadata.len() > MAX_ARCHIVE_BYTES {
        return Err(unsupported_archive_error(
            "archive is not a regular file or exceeds the 16 MiB v1 limit",
        ));
    }
    let capacity = usize::try_from(metadata.len()).map_err(|_| allocation_error())?;
    let mut bytes = Vec::new();
    bytes
        .try_reserve_exact(capacity)
        .map_err(|_| allocation_error())?;
    let mut limited = file.take(MAX_ARCHIVE_BYTES + 1);
    limited
        .read_to_end(&mut bytes)
        .map_err(|error| file_io_error(path, "read", &error))?;
    if bytes.len() as u64 > MAX_ARCHIVE_BYTES {
        return Err(unsupported_archive_error(
            "archive exceeds the 16 MiB v1 limit",
        ));
    }
    Ok(bytes)
}

pub(super) fn write_bytes_atomically(
    path: &str,
    bytes: &[u8],
    subject: &str,
) -> Result<(), BridgeError> {
    let destination = Path::new(path);
    let file_name = destination.file_name().ok_or_else(|| {
        file_io_error(
            path,
            &format!("write {subject}"),
            &std::io::Error::new(
                std::io::ErrorKind::InvalidInput,
                "destination path must name a file",
            ),
        )
    })?;
    let parent = destination
        .parent()
        .filter(|parent| !parent.as_os_str().is_empty())
        .unwrap_or_else(|| Path::new("."));
    let mut temporary = None::<(PathBuf, File)>;
    for _ in 0..32 {
        let sequence = NEXT_TEMP_SEQUENCE
            .try_update(Ordering::Relaxed, Ordering::Relaxed, |value| {
                value.checked_add(1)
            })
            .map_err(|_| allocation_error())?;
        let mut temporary_name = file_name.to_os_string();
        temporary_name.push(format!(".tmp-{}-{sequence}", std::process::id()));
        let temporary_path = parent.join(temporary_name);
        match OpenOptions::new()
            .write(true)
            .create_new(true)
            .open(&temporary_path)
        {
            Ok(file) => {
                temporary = Some((temporary_path, file));
                break;
            }
            Err(error) if error.kind() == std::io::ErrorKind::AlreadyExists => continue,
            Err(error) => {
                return Err(file_io_error(
                    path,
                    &format!("create temporary {subject}"),
                    &error,
                ));
            }
        }
    }
    let (temporary_path, mut file) = temporary.ok_or_else(|| {
        file_io_error(
            path,
            &format!("create temporary {subject}"),
            &std::io::Error::new(
                std::io::ErrorKind::AlreadyExists,
                "unable to allocate a unique temporary file",
            ),
        )
    })?;
    if let Err(error) = file.write_all(bytes) {
        drop(file);
        let _ = fs::remove_file(&temporary_path);
        return Err(file_io_error(
            path,
            &format!("write temporary {subject}"),
            &error,
        ));
    }
    if let Err(error) = file.sync_all() {
        drop(file);
        let _ = fs::remove_file(&temporary_path);
        return Err(file_io_error(
            path,
            &format!("sync temporary {subject}"),
            &error,
        ));
    }
    drop(file);
    if let Err(error) = fs::rename(&temporary_path, destination) {
        let _ = fs::remove_file(&temporary_path);
        return Err(file_io_error(path, &format!("publish {subject}"), &error));
    }
    Ok(())
}

fn crc32(bytes: &[u8]) -> u32 {
    let mut crc = !0_u32;
    for byte in bytes {
        crc ^= u32::from(*byte);
        for _ in 0..8 {
            let mask = 0_u32.wrapping_sub(crc & 1);
            crc = (crc >> 1) ^ (0xedb8_8320 & mask);
        }
    }
    !crc
}

fn read_u16(bytes: &[u8], offset: usize) -> Option<u16> {
    let end = offset.checked_add(2)?;
    let value = bytes.get(offset..end)?;
    Some(u16::from_le_bytes([value[0], value[1]]))
}

fn read_u32(bytes: &[u8], offset: usize) -> Option<u32> {
    let end = offset.checked_add(4)?;
    let value = bytes.get(offset..end)?;
    Some(u32::from_le_bytes([value[0], value[1], value[2], value[3]]))
}

fn read_range(bytes: &[u8], offset: usize, length: usize) -> Option<&[u8]> {
    bytes.get(offset..offset.checked_add(length)?)
}

fn push_u16(bytes: &mut Vec<u8>, value: u16) {
    bytes.extend_from_slice(&value.to_le_bytes());
}

fn push_u32(bytes: &mut Vec<u8>, value: u32) {
    bytes.extend_from_slice(&value.to_le_bytes());
}

fn invalid_project_error(technical: &str) -> BridgeError {
    BridgeError::new(
        "E_INVALID_REQUEST",
        "Kontrak proyek .sforge tidak valid.",
        "The .sforge project contract is invalid.",
        technical,
    )
}

fn stale_dataset_error(technical: &str) -> BridgeError {
    BridgeError::new(
        "E_INVALID_REQUEST",
        "Dataset proyek tidak cocok dengan dataset aktif.",
        "The project dataset does not match the active dataset.",
        technical,
    )
}

fn unsupported_archive_error(technical: &str) -> BridgeError {
    BridgeError::new(
        "E_FILE_FORMAT_UNSUPPORTED",
        "Arsip proyek .sforge rusak atau belum didukung.",
        "The .sforge project archive is malformed or unsupported.",
        technical,
    )
}

#[cfg(test)]
mod tests {
    use super::{crc32, decode_archive, encode_archive, read_project, write_bytes_atomically};

    fn temporary_test_path(extension: &str) -> std::path::PathBuf {
        static NEXT_PATH: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(1);
        let sequence = NEXT_PATH.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
        std::env::temp_dir().join(format!(
            "statforge-atomic-write-{}-{sequence}.{extension}",
            std::process::id()
        ))
    }

    #[test]
    fn atomic_file_publication_replaces_files_and_cleans_up_after_failure() {
        let destination = temporary_test_path("txt");
        std::fs::write(&destination, b"old contents").unwrap();
        write_bytes_atomically(
            destination.to_str().unwrap(),
            b"new contents",
            "test output",
        )
        .unwrap();
        assert_eq!(std::fs::read(&destination).unwrap(), b"new contents");

        let blocked_destination = temporary_test_path("directory");
        std::fs::create_dir(&blocked_destination).unwrap();
        let marker = blocked_destination.join("preserve.txt");
        std::fs::write(&marker, b"existing destination must survive").unwrap();
        let error = write_bytes_atomically(
            blocked_destination.to_str().unwrap(),
            b"replacement contents",
            "test output",
        )
        .unwrap_err();
        let error_json = super::parse_json(&error.error_json).unwrap();
        assert_eq!(
            error_json.get("code").and_then(super::JsonValue::as_str),
            Some("E_FILE_IO")
        );
        assert_eq!(
            std::fs::read(&marker).unwrap(),
            b"existing destination must survive"
        );

        let filename = blocked_destination.file_name().unwrap().to_string_lossy();
        let temporary_prefix = format!("{filename}.tmp-{}-", std::process::id());
        assert!(!std::fs::read_dir(blocked_destination.parent().unwrap())
            .unwrap()
            .filter_map(Result::ok)
            .any(|entry| entry
                .file_name()
                .to_string_lossy()
                .starts_with(&temporary_prefix)));

        std::fs::remove_file(destination).unwrap();
        std::fs::remove_file(marker).unwrap();
        std::fs::remove_dir(blocked_destination).unwrap();
    }

    #[test]
    fn zip_crc32_matches_the_standard_check_value() {
        assert_eq!(crc32(b"123456789"), 0xcbf4_3926);
    }

    #[test]
    fn restricted_zip32_archive_round_trips_and_rejects_trailing_or_corrupt_bytes() {
        let payload = br#"{"format":"sforge","format_version":"1.0","project":{}}"#;
        let archive = encode_archive(payload).unwrap();
        assert_eq!(decode_archive(&archive).unwrap(), payload);

        let mut corrupted = archive.clone();
        let payload_start = super::LOCAL_FILE_HEADER_BYTES + super::ENTRY_NAME.len();
        corrupted[payload_start] ^= 1;
        assert!(decode_archive(&corrupted).is_err());

        let mut trailing = archive;
        trailing.push(0);
        assert!(decode_archive(&trailing).is_err());
    }

    #[test]
    fn standard_library_zip32_fixture_reads_without_extracting_metadata() {
        // Built independently with Python's standard-library `zipfile` module.
        let path = std::env::temp_dir().join(format!(
            "statforge-sforge-standard-zip-{}.sforge",
            std::process::id()
        ));
        std::fs::write(
            &path,
            include_bytes!("../tests/fixtures/sforge-project-python-zip32-stored-v1.sforge"),
        )
        .unwrap();

        let project = read_project(path.to_str().unwrap()).unwrap();
        let fixture = super::parse_json(include_str!("../tests/fixtures/sforge-project-v1.json"))
            .unwrap();
        let expected_project = fixture
            .get("project_open_result")
            .and_then(|value| value.get("project"))
            .unwrap();
        assert_eq!(&project.value, expected_project);
        assert_eq!(project.project_id, "demo-project-v1");
        assert_eq!(project.dataset_id, "d1");
        assert_eq!(project.revision, 0);
        assert!(project.binding.is_some());

        std::fs::remove_file(path).unwrap();
    }

    #[test]
    fn restricted_zip32_accepts_regular_producer_metadata_and_rejects_other_file_types() {
        let payload = br#"{"format":"sforge","format_version":"1.0","project":{}}"#;
        let archive = encode_archive(payload).unwrap();
        let eocd_offset = archive.len() - super::END_OF_CENTRAL_DIRECTORY_BYTES;
        let central_offset = super::read_u32(&archive, eocd_offset + 16).unwrap() as usize;

        let mut standard_metadata = archive.clone();
        standard_metadata[central_offset + 4..central_offset + 6]
            .copy_from_slice(&0x0314_u16.to_le_bytes());
        standard_metadata[central_offset + 36..central_offset + 38]
            .copy_from_slice(&super::ZIP_TEXT_FILE_ATTRIBUTE.to_le_bytes());
        standard_metadata[central_offset + 38..central_offset + 42]
            .copy_from_slice(&(0o100_644_u32 << 16).to_le_bytes());
        assert_eq!(decode_archive(&standard_metadata).unwrap(), payload);

        let mut default_unix_permissions = standard_metadata.clone();
        default_unix_permissions[central_offset + 38..central_offset + 42]
            .copy_from_slice(&(0o600_u32 << 16).to_le_bytes());
        assert_eq!(decode_archive(&default_unix_permissions).unwrap(), payload);

        let mut symlink = standard_metadata.clone();
        symlink[central_offset + 38..central_offset + 42]
            .copy_from_slice(&(0o120_777_u32 << 16).to_le_bytes());
        assert!(decode_archive(&symlink).is_err());

        let mut directory = standard_metadata;
        let directory_attributes =
            (0o040_755_u32 << 16) | super::ZIP_DOS_DIRECTORY_ATTRIBUTE;
        directory[central_offset + 38..central_offset + 42]
            .copy_from_slice(&directory_attributes.to_le_bytes());
        assert!(decode_archive(&directory).is_err());
    }

    #[test]
    fn unsupported_archive_versions_are_rejected() {
        use super::{parse_json, read_project};

        let payload = br#"{"format":"sforge","format_version":"2.0","project":{}}"#;
        let archive = encode_archive(payload).unwrap();
        let path = std::env::temp_dir().join(format!(
            "statforge-sforge-unsupported-version-{}.sforge",
            std::process::id()
        ));
        std::fs::write(&path, archive).unwrap();
        let error = read_project(path.to_str().unwrap()).unwrap_err();
        let error_json = parse_json(&error.error_json).unwrap();
        assert_eq!(
            error_json.get("code").and_then(super::JsonValue::as_str),
            Some("E_FILE_FORMAT_UNSUPPORTED")
        );
        std::fs::remove_file(path).unwrap();
    }

    #[test]
    fn restricted_zip32_rejects_extra_entries_compression_and_unsafe_names() {
        let payload = br#"{"format":"sforge","format_version":"1.0","project":{}}"#;
        let archive = encode_archive(payload).unwrap();
        let eocd_offset = archive.len() - super::END_OF_CENTRAL_DIRECTORY_BYTES;
        let central_offset = super::read_u32(&archive, eocd_offset + 16).unwrap() as usize;

        let mut multiple_entries = archive.clone();
        multiple_entries[eocd_offset + 8..eocd_offset + 10].copy_from_slice(&2_u16.to_le_bytes());
        multiple_entries[eocd_offset + 10..eocd_offset + 12].copy_from_slice(&2_u16.to_le_bytes());
        assert!(decode_archive(&multiple_entries).is_err());

        let mut compressed = archive.clone();
        compressed[8..10].copy_from_slice(&8_u16.to_le_bytes());
        let method_start = central_offset + 10;
        compressed[method_start..method_start + 2].copy_from_slice(&8_u16.to_le_bytes());
        assert!(decode_archive(&compressed).is_err());

        let unsafe_name = b"../evil.json";
        assert_eq!(unsafe_name.len(), super::ENTRY_NAME.len());
        let mut traversal = archive;
        let local_name_start = super::LOCAL_FILE_HEADER_BYTES;
        traversal[local_name_start..local_name_start + unsafe_name.len()]
            .copy_from_slice(unsafe_name);
        let central_name_start = central_offset + super::CENTRAL_DIRECTORY_HEADER_BYTES;
        traversal[central_name_start..central_name_start + unsafe_name.len()]
            .copy_from_slice(unsafe_name);
        assert!(decode_archive(&traversal).is_err());
    }
}
