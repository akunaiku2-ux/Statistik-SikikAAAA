//! Rust bridge facade for the StatForge v1 JSON contract.
//!
//! The typed Rust API remains usable by host probes, and a separate UniFFI
//! proc-macro surface exposes the Android-facing JSON-string contract. The
//! Kotlin/JNI binding generation and Android binary checks are downstream gates.

mod json;
mod samples;
mod sforge;
mod splsm;

uniffi::setup_scaffolding!("statforge");

use std::collections::{BTreeMap, HashMap, HashSet};
use std::error::Error;
use std::fmt::{self, Display, Formatter};
use std::panic::{catch_unwind, AssertUnwindSafe};
use std::path::Path;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex, MutexGuard};
use std::thread;

use json::{parse_json, JsonError, JsonValue};
use samples::{
    find_sample_dataset, EmbeddedSampleDataset, SampleQuickTemplate, QUICK_TEMPLATE_VERSION,
    SAMPLE_DATASETS,
};
use stat_data::{
    Column, ColumnData, DataError, DataType, Dataset, DatasetHistory, DatasetInfo,
    DatasetOperation, FilterComparison, FilterLogic, FilterPredicate, Measure, RowsWindow, SortKey,
    Value, MAX_FILTER_PREDICATES, MAX_SORT_KEYS, MAX_SPLIT_COLUMNS,
};
use stat_engine::{
    method_catalog, method_descriptor, run_method_cancellable as execute_method_cancellable,
    summarize_column, CompatibilityProfile, EngineError, MethodDescriptor, MethodOptionKind,
    MethodOptionValue, MethodRequest, MethodResult, MethodStatus, ResultBlock, SemConstruct,
    SemHigherOrder, SemLayoutPosition, SemModelSpecification, SemModeration, SemPath, TableBlock,
    TableCell, ENGINE_VERSION,
};
use stat_lang::{parse_script, ScriptLanguage, ScriptOption, ScriptPlan};

pub use json::{
    parse_json as parse_json_value, JsonError as BridgeJsonError, JsonValue as BridgeJsonValue,
};

/// Source commit recorded by `build.rs` while this crate was compiled.
///
/// The build script prefers an explicit `GIT_SHA` that is a full commit hash,
/// then the `HEAD` of the repository containing the workspace, and falls back
/// to `unknown` for a source archive without Git metadata or a machine without
/// the `git` binary. ADR `CORE-0020` records the precedence, the intentional
/// `unknown` case, and how a caller verifies the reported value.
pub const SOURCE_SHA: &str = env!("STATFORGE_GIT_SHA");

/// Which rule produced [`SOURCE_SHA`]: `environment`, `git`, or `unknown`.
pub const SOURCE_SHA_ORIGIN: &str = env!("STATFORGE_GIT_SHA_ORIGIN");

/// Stable Rust-side error value used by host probes and the JSON facade.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct BridgeError {
    pub error_json: String,
}

/// UniFFI's foreign exception carries the exact v1 error JSON as a field.
/// The foreign type is named `BridgeError`; Kotlin receives
/// `BridgeError.Json(errorJson)` and can forward that payload unchanged.
#[derive(Debug, Clone, PartialEq, Eq, uniffi::Error)]
#[uniffi(name = "BridgeError")]
pub enum UniFfiBridgeError {
    Json { error_json: String },
}

impl UniFfiBridgeError {
    fn error_json(&self) -> &str {
        match self {
            Self::Json { error_json } => error_json,
        }
    }
}

impl Display for UniFfiBridgeError {
    fn fmt(&self, f: &mut Formatter<'_>) -> fmt::Result {
        f.write_str(self.error_json())
    }
}

impl Error for UniFfiBridgeError {}

impl BridgeError {
    fn new(code: &str, message_id: &str, message_en: &str, technical: &str) -> Self {
        let value = object(vec![
            ("code", JsonValue::string(code)),
            ("message_id", JsonValue::string(message_id)),
            ("message_en", JsonValue::string(message_en)),
            ("suggested_actions", JsonValue::array()),
            ("details", JsonValue::object()),
            ("technical", JsonValue::string(technical)),
        ]);
        Self {
            error_json: value.to_json(),
        }
    }

    fn internal_boundary_panic() -> Self {
        Self::new(
            "E_INTERNAL",
            "Terjadi kesalahan internal.",
            "An internal error occurred.",
            "panic caught at the UniFFI boundary",
        )
    }

    fn to_value(&self) -> JsonValue {
        parse_json(&self.error_json).unwrap_or_else(|_| {
            object(vec![
                ("code", JsonValue::string("E_INTERNAL")),
                (
                    "message_id",
                    JsonValue::string("Terjadi kesalahan internal."),
                ),
                (
                    "message_en",
                    JsonValue::string("An internal error occurred."),
                ),
                ("suggested_actions", JsonValue::array()),
                ("details", JsonValue::object()),
                ("technical", JsonValue::string("error serialization failed")),
            ])
        })
    }
}

impl From<BridgeError> for UniFfiBridgeError {
    fn from(error: BridgeError) -> Self {
        Self::Json {
            error_json: error.error_json,
        }
    }
}

impl Display for BridgeError {
    fn fmt(&self, f: &mut Formatter<'_>) -> fmt::Result {
        f.write_str(&self.error_json)
    }
}

impl Error for BridgeError {}

fn ffi_boundary<T>(
    operation: impl FnOnce() -> Result<T, BridgeError>,
) -> Result<T, UniFfiBridgeError> {
    match catch_unwind(AssertUnwindSafe(operation)) {
        Ok(Ok(value)) => Ok(value),
        Ok(Err(error)) => Err(error.into()),
        Err(_) => Err(BridgeError::internal_boundary_panic().into()),
    }
}

fn ffi_json_boundary(operation: impl FnOnce() -> String) -> String {
    catch_unwind(AssertUnwindSafe(operation))
        .unwrap_or_else(|_| BridgeError::internal_boundary_panic().error_json)
}

fn ffi_job_poll_boundary(operation: impl FnOnce() -> String) -> String {
    match catch_unwind(AssertUnwindSafe(operation)) {
        Ok(value) => value,
        Err(_) => {
            let error = BridgeError::internal_boundary_panic();
            object(vec![
                ("state", JsonValue::string("failed")),
                ("progress", JsonValue::Number("100".to_owned())),
                ("stage", JsonValue::string("failed")),
                ("error", error.to_value()),
            ])
            .to_json()
        }
    }
}

impl From<JsonError> for BridgeError {
    fn from(error: JsonError) -> Self {
        Self::new(
            "E_INVALID_REQUEST",
            "Permintaan tidak valid. Periksa format JSON.",
            "The request is invalid. Check the JSON format.",
            &error.to_string(),
        )
    }
}

impl From<DataError> for BridgeError {
    fn from(error: DataError) -> Self {
        let technical = error.to_string();
        let (code, message_id, message_en) = match &error {
            DataError::UserMissingTypeMismatch { .. }
            | DataError::ValueTypeMismatch { .. }
            | DataError::InvalidWeightColumnType { .. } => (
                "E_TYPE_MISMATCH",
                "Nilai tidak sesuai dengan tipe kolom.",
                "The value does not match the column type.",
            ),
            DataError::NoUndoAvailable => (
                "E_INVALID_REQUEST",
                "Tidak ada perubahan dataset untuk dibatalkan.",
                "There is no dataset change to undo.",
            ),
            DataError::NoRedoAvailable => (
                "E_INVALID_REQUEST",
                "Tidak ada perubahan dataset untuk diulangi.",
                "There is no dataset change to redo.",
            ),
            DataError::Cancelled => (
                "E_CANCELLED",
                "Operasi dataset dibatalkan.",
                "The dataset operation was cancelled.",
            ),
            DataError::AllocationFailed | DataError::RevisionOverflow => (
                "E_INTERNAL",
                "Operasi dataset tidak dapat diselesaikan.",
                "The dataset operation could not be completed.",
            ),
            _ => (
                "E_INVALID_REQUEST",
                "Struktur atau operasi dataset tidak valid.",
                "The dataset structure or operation is invalid.",
            ),
        };
        Self::new(code, message_id, message_en, &technical)
    }
}

impl From<EngineError> for BridgeError {
    fn from(error: EngineError) -> Self {
        let technical = error.to_string();
        let (code, message_id, message_en) = match &error {
            EngineError::EmptySample => (
                "E_NOT_ENOUGH_OBS",
                "Tidak ada observasi valid untuk analisis.",
                "There are no valid observations for this analysis.",
            ),
            EngineError::NumericColumnRequired(_) => (
                "E_TYPE_MISMATCH",
                "Pilih variabel numerik untuk analisis ini.",
                "Select a numeric variable for this analysis.",
            ),
            EngineError::UnknownMethod(_) => (
                "E_UNKNOWN_METHOD",
                "Metode analisis tidak dikenal.",
                "The analysis method is not recognized.",
            ),
            EngineError::MethodNotImplemented(_) => (
                "E_METHOD_NOT_IMPLEMENTED",
                "Metode ini belum tersedia.",
                "This method is not implemented yet.",
            ),
            EngineError::UnsupportedProfile { .. } => (
                "E_INVALID_REQUEST",
                "Profil kompatibilitas ini belum didukung oleh metode tersebut.",
                "This compatibility profile is not supported by the method.",
            ),
            EngineError::InvalidRequest(_) => (
                "E_INVALID_REQUEST",
                "Periksa pilihan variabel dan opsi analisis.",
                "Check the selected variables and analysis options.",
            ),
            EngineError::ColumnNotFound(_) => (
                "E_TYPE_MISMATCH",
                "Satu atau beberapa variabel tidak ditemukan pada dataset.",
                "One or more variables were not found in the dataset.",
            ),
            EngineError::NonFiniteInput { .. } | EngineError::NonFiniteIntermediate { .. } => (
                "E_INVALID_REQUEST",
                "Data atau hasil perhitungan berada di luar rentang numerik yang didukung.",
                "The data or a calculation is outside the supported numeric range.",
            ),
            EngineError::TooFewObservations { .. } => (
                "E_NOT_ENOUGH_OBS",
                "Jumlah observasi tidak cukup untuk model ini.",
                "There are not enough observations for this model.",
            ),
            EngineError::NoPredictors => (
                "E_INVALID_REQUEST",
                "Tambahkan setidaknya satu prediktor.",
                "Add at least one predictor.",
            ),
            EngineError::Cancelled => (
                "E_CANCELLED",
                "Analisis dibatalkan.",
                "The analysis was cancelled.",
            ),
            EngineError::AllocationFailed => (
                "E_INTERNAL",
                "Memori tidak cukup untuk menyelesaikan analisis.",
                "There is not enough memory to complete the analysis.",
            ),
            EngineError::ResponseLengthMismatch { .. } => (
                "E_INVALID_REQUEST",
                "Panjang respons tidak sesuai dengan jumlah baris prediktor.",
                "The response length does not match the predictor row count.",
            ),
            EngineError::Linalg(linear_error) => match linear_error {
                stat_linalg::LinalgError::RankDeficient { .. } => (
                    "E_SINGULAR_MATRIX",
                    "Matriks model tidak memiliki rank penuh; periksa kolinearitas variabel.",
                    "The model matrix is not full rank; check for collinear variables.",
                ),
                stat_linalg::LinalgError::Underdetermined { .. } => (
                    "E_NOT_ENOUGH_OBS",
                    "Jumlah observasi lebih kecil daripada jumlah parameter.",
                    "There are fewer observations than model parameters.",
                ),
                _ => (
                    "E_INVALID_REQUEST",
                    "Matriks model tidak dapat dihitung dengan data ini.",
                    "The model matrix cannot be computed from these data.",
                ),
            },
        };
        Self::new(code, message_id, message_en, &technical)
    }
}

/// Creates a new isolated engine session.
pub fn new_session() -> Arc<Session> {
    Arc::new(Session::new())
}

/// Reports the actual implemented and planned method IDs.
pub fn engine_info() -> String {
    let catalog = method_catalog();
    let implemented = catalog
        .iter()
        .filter(|method| method.status == MethodStatus::Implemented)
        .map(|method| JsonValue::string(method.id.clone()))
        .collect::<Vec<_>>();
    let planned = catalog
        .iter()
        .filter(|method| method.status == MethodStatus::Planned)
        .map(|method| JsonValue::string(method.id.clone()))
        .collect::<Vec<_>>();
    object(vec![
        ("engine_version", JsonValue::string(ENGINE_VERSION)),
        ("contract_version", JsonValue::string("1.0")),
        ("git_sha", JsonValue::string(SOURCE_SHA)),
        ("methods_implemented", JsonValue::Array(implemented)),
        ("methods_planned", JsonValue::Array(planned)),
        (
            "model_project_capabilities",
            model_project_capabilities_value(),
        ),
    ])
    .to_json()
}

fn model_project_capabilities_value() -> JsonValue {
    object(vec![
        (
            "request_model",
            object(vec![
                ("spec_version", JsonValue::string("1.0")),
                ("validation", JsonValue::string("structural_only")),
                ("estimation_supported", JsonValue::Boolean(false)),
                ("method_ids_supported", JsonValue::array()),
            ]),
        ),
        (
            "model_import",
            object(vec![
                ("splsm", JsonValue::string("supported_subset")),
                ("splsm_importer_version", JsonValue::string("1.0")),
                (
                    "splsm_max_file_bytes",
                    JsonValue::number_u64(MAX_MODEL_IMPORT_FILE_BYTES),
                ),
                ("wf1", JsonValue::string("not_implemented")),
            ]),
        ),
        (
            "project",
            object(vec![
                ("format", JsonValue::string("sforge")),
                ("format_version", JsonValue::string(sforge::FORMAT_VERSION)),
                ("read", JsonValue::string("supported_subset")),
                ("write", JsonValue::string("supported_subset")),
                (
                    "archive_layout",
                    JsonValue::string("zip32_stored_single_project_json"),
                ),
                (
                    "dataset_binding",
                    JsonValue::string("session_id_revision_fingerprint"),
                ),
                ("fingerprint_algorithm", JsonValue::string("fnv1a64-v1")),
                ("fingerprint_cryptographic", JsonValue::Boolean(false)),
                ("dataset_bytes_embedded", JsonValue::Boolean(false)),
                (
                    "max_archive_bytes",
                    JsonValue::number_u64(sforge::MAX_ARCHIVE_BYTES),
                ),
                (
                    "max_project_json_bytes",
                    JsonValue::number_usize(sforge::MAX_PROJECT_JSON_BYTES),
                ),
            ]),
        ),
    ])
}

/// Returns the complete v1 method registry, including honest planned states.
pub fn list_methods() -> String {
    let methods = method_catalog()
        .iter()
        .map(method_descriptor_value)
        .collect::<Vec<_>>();
    object(vec![
        ("contract", JsonValue::string("1.0")),
        ("methods", JsonValue::Array(methods)),
    ])
    .to_json()
}

/// Lists the deterministic sample fixtures compiled into the native library.
/// Optional quick templates map directly to v1 roles and must still pass
/// `validate_request` after the caller binds the loaded session dataset ID.
pub fn list_sample_datasets() -> String {
    JsonValue::array_from(SAMPLE_DATASETS.iter().map(sample_dataset_value)).to_json()
}

fn sample_dataset_value(sample: &EmbeddedSampleDataset) -> JsonValue {
    object(vec![
        ("id", JsonValue::string(sample.id)),
        ("title_id", JsonValue::string(sample.title_id)),
        ("title_en", JsonValue::string(sample.title_en)),
        ("description_id", JsonValue::string(sample.description_id)),
        ("description_en", JsonValue::string(sample.description_en)),
        (
            "suitable_for",
            JsonValue::array_from(
                sample
                    .suitable_for
                    .iter()
                    .map(|method_id| JsonValue::string(*method_id)),
            ),
        ),
        (
            "quick_templates",
            JsonValue::array_from(
                sample
                    .quick_templates
                    .iter()
                    .map(|template| sample_quick_template_value(sample.id, template)),
            ),
        ),
    ])
}

fn sample_quick_template_value(sample_id: &str, template: &SampleQuickTemplate) -> JsonValue {
    let roles = object(
        template
            .roles
            .iter()
            .map(|role| {
                (
                    role.key,
                    JsonValue::array_from(
                        role.columns.iter().map(|column| JsonValue::string(*column)),
                    ),
                )
            })
            .collect(),
    );
    let mut options = JsonValue::object();
    if let Some(include_intercept) = template.include_intercept {
        options.insert("include_intercept", JsonValue::Boolean(include_intercept));
    }
    object(vec![
        ("sample_id", JsonValue::string(sample_id)),
        ("template_id", JsonValue::string(template.template_id)),
        (
            "template_version",
            JsonValue::number_u64(QUICK_TEMPLATE_VERSION),
        ),
        ("method_id", JsonValue::string(template.method_id)),
        ("profile", JsonValue::string(template.profile)),
        ("roles", roles),
        ("options", options),
    ])
}

#[uniffi::export(name = "engine_info")]
pub fn ffi_engine_info() -> String {
    ffi_json_boundary(engine_info)
}

#[uniffi::export(name = "list_methods")]
pub fn ffi_list_methods() -> String {
    ffi_json_boundary(list_methods)
}

#[uniffi::export(name = "list_sample_datasets")]
pub fn ffi_list_sample_datasets() -> String {
    ffi_json_boundary(list_sample_datasets)
}

#[uniffi::export(name = "new_session")]
pub fn ffi_new_session() -> Result<Arc<Session>, UniFfiBridgeError> {
    ffi_boundary(|| Ok(new_session()))
}

#[derive(Debug, Default)]
struct SessionState {
    datasets: HashMap<String, DatasetHistory>,
    next_dataset_sequence: u64,
}

/// Per-caller dataset state. The walking skeleton supports in-memory
/// registration, UTF-8 CSV/TSV import/export, read/analysis operations, and
/// atomic metadata/cell/column mutations with a bounded reversible history.
#[derive(Debug, Default, uniffi::Object)]
pub struct Session {
    state: Mutex<SessionState>,
}

impl Session {
    pub fn new() -> Self {
        Self::default()
    }

    /// Registers an already validated in-memory dataset and returns DatasetInfo.
    pub fn register_dataset(&self, dataset: Dataset) -> Result<String, BridgeError> {
        let dataset_id = dataset.dataset_id().to_owned();
        let mut state = lock_unpoisoned(&self.state);
        if state.datasets.contains_key(&dataset_id) {
            return Err(BridgeError::new(
                "E_INVALID_REQUEST",
                "ID dataset sudah digunakan pada sesi ini.",
                "This dataset ID is already in use in this session.",
                &dataset_id,
            ));
        }
        let history = DatasetHistory::new(dataset);
        let info_json = dataset_info_value(&history.info()).to_json();
        state.datasets.insert(dataset_id, history);
        Ok(info_json)
    }

    /// Opens UTF-8 CSV/TSV files. `options_json` currently accepts an optional
    /// boolean `has_header` (default `true`); unknown keys are rejected. Other
    /// contract-listed codecs stay explicit errors until implemented.
    pub fn dataset_open(
        &self,
        path: &str,
        format: &str,
        options_json: &str,
    ) -> Result<String, BridgeError> {
        let normalized = format.to_ascii_lowercase();
        if normalized == "parquet" {
            parse_dataset_open_options(options_json)?;
            let dataset_id = self.allocate_dataset_id()?;
            let name = dataset_name_from_path(path);
            let dataset =
                Dataset::from_parquet_file(dataset_id, name, path).map_err(BridgeError::from)?;
            return self.register_dataset(dataset);
        }
        if normalized == "xlsx" {
            let has_header = parse_dataset_open_options(options_json)?;
            let dataset_id = self.allocate_dataset_id()?;
            let name = dataset_name_from_path(path);
            let dataset = Dataset::from_xlsx_file(dataset_id, name, path, has_header)
                .map_err(BridgeError::from)?;
            return self.register_dataset(dataset);
        }
        let delimiter = match normalized.as_str() {
            "csv" => ',',
            "tsv" => '\t',
            "parquet" | "sav" | "zsav" | "dta" | "sforge" => {
                return Err(BridgeError::new(
                    "E_METHOD_NOT_IMPLEMENTED",
                    "Impor format ini belum tersedia pada build saat ini.",
                    "Import for this format is not implemented in the current build.",
                    &normalized,
                ));
            }
            _ => {
                return Err(BridgeError::new(
                    "E_FILE_FORMAT_UNSUPPORTED",
                    "Format file tidak didukung.",
                    "The file format is not supported.",
                    &normalized,
                ));
            }
        };
        let has_header = parse_dataset_open_options(options_json)?;
        let bytes = std::fs::read(path).map_err(|error| file_io_error(path, "read", &error))?;
        let contents = String::from_utf8(bytes).map_err(|error| {
            BridgeError::new(
                "E_INVALID_REQUEST",
                "File CSV/TSV harus menggunakan UTF-8 yang valid.",
                "The CSV/TSV file must contain valid UTF-8.",
                &error.to_string(),
            )
        })?;
        let dataset_id = self.allocate_dataset_id()?;
        let name = dataset_name_from_path(path);
        let dataset =
            Dataset::from_delimited_text(dataset_id, name, &contents, delimiter, has_header)
                .map_err(BridgeError::from)?;
        self.register_dataset(dataset)
    }

    pub fn load_sample_dataset(&self, sample_id: &str) -> Result<String, BridgeError> {
        let sample = find_sample_dataset(sample_id).ok_or_else(|| {
            BridgeError::new(
                "E_INVALID_REQUEST",
                "ID dataset contoh tidak dikenal.",
                "The sample dataset ID is not recognized.",
                sample_id,
            )
        })?;
        let contents = std::str::from_utf8(sample.data).map_err(|error| {
            BridgeError::new(
                "E_INTERNAL",
                "Data contoh tertanam tidak dapat dibaca.",
                "The embedded sample data could not be read.",
                &error.to_string(),
            )
        })?;
        let dataset_id = self.allocate_dataset_id()?;
        let dataset =
            Dataset::from_delimited_text(dataset_id, sample.dataset_name, contents, ',', true)
                .map_err(BridgeError::from)?;
        self.register_dataset(dataset)
    }

    pub fn dataset_rows(
        &self,
        dataset_id: &str,
        offset: u64,
        limit: u32,
        columns: &[u32],
    ) -> Result<String, BridgeError> {
        let dataset = self.dataset(dataset_id)?;
        let window = dataset.window(offset, limit, columns).map_err(data_error)?;
        Ok(rows_window_value(&window).to_json())
    }

    pub fn dataset_column_profile(
        &self,
        dataset_id: &str,
        column_index: u32,
    ) -> Result<String, BridgeError> {
        let dataset = self.dataset(dataset_id)?;
        let index = usize::try_from(column_index).map_err(|_| {
            BridgeError::new(
                "E_INVALID_REQUEST",
                "Indeks kolom tidak valid.",
                "The column index is invalid.",
                &column_index.to_string(),
            )
        })?;
        let column = dataset.columns().get(index).ok_or_else(|| {
            BridgeError::new(
                "E_INVALID_REQUEST",
                "Kolom tidak ditemukan.",
                "The column was not found.",
                &column_index.to_string(),
            )
        })?;
        let mut unique = HashSet::new();
        for row in 0..dataset.row_count() {
            if let Some(value) = dataset.value(column.name(), row) {
                if !column.user_missing().contains(&value) {
                    unique.insert(value_key(&value));
                }
            }
        }
        let info = dataset.info();
        let missing_count = info
            .columns
            .get(index)
            .map(|entry| entry.n_missing)
            .unwrap_or(0);
        let summary = summarize_column(column).ok();
        let stats = summary
            .as_ref()
            .map(summary_value)
            .unwrap_or(JsonValue::Null);
        let bins = sparkline_bins(column, dataset.row_count());
        Ok(object(vec![
            ("dataset_id", JsonValue::string(dataset_id)),
            ("column", JsonValue::string(column.name())),
            ("missing_count", JsonValue::number_usize(missing_count)),
            ("n_unique", JsonValue::number_usize(unique.len())),
            ("stats", stats),
            (
                "sparkline_bins",
                JsonValue::array_from(bins.into_iter().map(JsonValue::number_usize)),
            ),
        ])
        .to_json())
    }

    /// Returns the current session-owned dataset metadata, including history flags.
    /// This is a snapshot of the live in-memory dataset; it never reopens its source.
    pub fn dataset_info(&self, dataset_id: &str) -> Result<String, BridgeError> {
        let state = lock_unpoisoned(&self.state);
        let history = state
            .datasets
            .get(dataset_id)
            .ok_or_else(|| dataset_not_found_error(dataset_id))?;
        Ok(dataset_info_value(&history.info()).to_json())
    }

    pub fn dataset_apply(
        &self,
        dataset_id: &str,
        operation_json: &str,
    ) -> Result<String, BridgeError> {
        let mut state = lock_unpoisoned(&self.state);
        let history = state
            .datasets
            .get_mut(dataset_id)
            .ok_or_else(|| dataset_not_found_error(dataset_id))?;
        let operation = parse_dataset_operation(operation_json, history.current_dataset())?;
        let info = history.apply(operation).map_err(BridgeError::from)?;
        Ok(dataset_info_value(&info).to_json())
    }

    pub fn dataset_undo(&self, dataset_id: &str) -> Result<String, BridgeError> {
        let mut state = lock_unpoisoned(&self.state);
        let history = state
            .datasets
            .get_mut(dataset_id)
            .ok_or_else(|| dataset_not_found_error(dataset_id))?;
        let info = history.undo().map_err(BridgeError::from)?;
        Ok(dataset_info_value(&info).to_json())
    }

    pub fn dataset_redo(&self, dataset_id: &str) -> Result<String, BridgeError> {
        let mut state = lock_unpoisoned(&self.state);
        let history = state
            .datasets
            .get_mut(dataset_id)
            .ok_or_else(|| dataset_not_found_error(dataset_id))?;
        let info = history.redo().map_err(BridgeError::from)?;
        Ok(dataset_info_value(&info).to_json())
    }

    pub fn dataset_save(
        &self,
        dataset_id: &str,
        path: &str,
        format: &str,
    ) -> Result<String, BridgeError> {
        let dataset = self.dataset(dataset_id)?;
        let normalized = format.to_ascii_lowercase();
        if normalized == "parquet" {
            let contents = dataset.to_parquet_bytes().map_err(BridgeError::from)?;
            sforge::write_bytes_atomically(path, &contents, "dataset export")?;
            return Ok(object(vec![
                ("dataset_id", JsonValue::string(dataset.dataset_id())),
                ("format", JsonValue::string(normalized)),
                ("path", JsonValue::string(path)),
                ("bytes_written", JsonValue::number_usize(contents.len())),
                ("revision", JsonValue::number_u64(dataset.revision())),
            ])
            .to_json());
        }
        if normalized == "xlsx" {
            let contents = dataset.to_xlsx_bytes().map_err(BridgeError::from)?;
            sforge::write_bytes_atomically(path, &contents, "dataset export")?;
            return Ok(object(vec![
                ("dataset_id", JsonValue::string(dataset.dataset_id())),
                ("format", JsonValue::string(normalized)),
                ("path", JsonValue::string(path)),
                ("bytes_written", JsonValue::number_usize(contents.len())),
                ("revision", JsonValue::number_u64(dataset.revision())),
            ])
            .to_json());
        }
        let delimiter = match normalized.as_str() {
            "csv" => ',',
            "tsv" => '\t',
            "parquet" | "sav" | "zsav" | "dta" => {
                return Err(BridgeError::new(
                    "E_METHOD_NOT_IMPLEMENTED",
                    "Ekspor dataset untuk format ini belum tersedia.",
                    "Dataset export for this format is not implemented yet.",
                    &normalized,
                ));
            }
            _ => {
                return Err(BridgeError::new(
                    "E_FILE_FORMAT_UNSUPPORTED",
                    "Format ekspor tidak didukung.",
                    "The export format is not supported.",
                    &normalized,
                ));
            }
        };
        let contents = dataset
            .to_delimited_text(delimiter)
            .map_err(BridgeError::from)?;
        sforge::write_bytes_atomically(path, contents.as_bytes(), "dataset export")?;
        Ok(object(vec![
            ("dataset_id", JsonValue::string(dataset.dataset_id())),
            ("format", JsonValue::string(normalized)),
            ("path", JsonValue::string(path)),
            ("bytes_written", JsonValue::number_usize(contents.len())),
            ("revision", JsonValue::number_u64(dataset.revision())),
        ])
        .to_json())
    }

    pub fn validate_request(&self, request_json: &str) -> String {
        let request = match parse_method_request(request_json) {
            Ok(request) => request,
            Err(error) => return validation_issue_from_error(&error).to_json(),
        };
        let descriptor = match method_descriptor(&request.method_id) {
            Some(descriptor) => descriptor,
            None => {
                return validation_issue(
                    "E_UNKNOWN_METHOD",
                    "Metode analisis tidak dikenal.",
                    "The analysis method is not recognized.",
                    None,
                )
                .to_json();
            }
        };
        if let Some(model) = request.model.as_ref() {
            if !request.method_id.starts_with("sem.") {
                return validation_issue(
                    "E_INVALID_REQUEST",
                    "Field model hanya berlaku untuk metode SEM.",
                    "The model field is only valid for SEM methods.",
                    Some((Some("model".to_owned()), None)),
                )
                .to_json();
            }
            let dataset = match self.dataset(&request.dataset_id) {
                Ok(dataset) => dataset,
                Err(error) => return validation_issue_from_error(&error).to_json(),
            };
            if let Err(ValidationFailure {
                message_id,
                message_en,
                slot,
                column,
            }) = validate_sem_model_dataset(model, &dataset)
            {
                return validation_issue(
                    "E_INVALID_REQUEST",
                    message_id,
                    message_en,
                    slot.map(|slot| (Some(slot), column)),
                )
                .to_json();
            }
            return validation_issue(
                "E_METHOD_NOT_IMPLEMENTED",
                "Struktur model valid, tetapi estimator SEM belum tersedia.",
                "The model structure is valid, but SEM estimation is not implemented.",
                None,
            )
            .to_json();
        }
        if descriptor.status == MethodStatus::Planned {
            return validation_issue(
                "E_METHOD_NOT_IMPLEMENTED",
                "Metode ini tercatat tetapi belum tersedia.",
                "This method is listed but not implemented yet.",
                None,
            )
            .to_json();
        }
        if !descriptor.profiles_supported.contains(&request.profile) {
            return validation_issue(
                "E_INVALID_REQUEST",
                "Profil kompatibilitas ini belum didukung.",
                "This compatibility profile is not supported.",
                None,
            )
            .to_json();
        }
        let dataset = match self.dataset(&request.dataset_id) {
            Ok(dataset) => dataset,
            Err(error) => return validation_issue_from_error(&error).to_json(),
        };
        validation_response(collect_role_issues(&descriptor, &request, &dataset))
    }

    pub fn run_method(&self, request_json: &str) -> Result<Arc<Job>, BridgeError> {
        let request = parse_method_request(request_json)?;
        if request.model.is_some() {
            if method_descriptor(&request.method_id).is_none() {
                return Err(BridgeError::new(
                    "E_UNKNOWN_METHOD",
                    "Metode analisis tidak dikenal.",
                    "The analysis method is not recognized.",
                    &request.method_id,
                ));
            }
            if request.method_id.starts_with("sem.") {
                return Err(BridgeError::new(
                    "E_METHOD_NOT_IMPLEMENTED",
                    "Estimator untuk model SEM belum tersedia.",
                    "The estimator for SEM models is not implemented.",
                    &request.method_id,
                ));
            }
            return Err(BridgeError::new(
                "E_INVALID_REQUEST",
                "Field model hanya berlaku untuk metode SEM.",
                "The model field is only valid for SEM methods.",
                &request.method_id,
            ));
        }
        let dataset = self.analysis_dataset(&request.dataset_id)?;
        let request_copy = request.clone();
        spawn_job(move |cancelled| {
            if cancelled.load(Ordering::Acquire) {
                return Err(cancelled_error());
            }
            let result = execute_method_result_value(&dataset, &request_copy, cancelled)?;
            if cancelled.load(Ordering::Acquire) {
                return Err(cancelled_error());
            }
            Ok(result)
        })
    }

    /// Runs the supported read-only script subset against a dataset snapshot
    /// captured at submission time. A successful Result carries its dataset ID
    /// and snapshot revision; failure or cancellation publishes no partial
    /// Result. Supported commands never mutate session data in any terminal state.
    pub fn run_script(
        &self,
        language: &str,
        source: &str,
        dataset_id_or_empty: &str,
    ) -> Result<Arc<Job>, BridgeError> {
        let plan = parse_script(language, source).map_err(|error| {
            BridgeError::new(
                "E_INVALID_REQUEST",
                "Skrip berisi perintah yang tidak didukung atau sintaks yang salah.",
                "The script contains an unsupported command or invalid syntax.",
                &error.to_string(),
            )
        })?;
        let dataset_id = if dataset_id_or_empty.is_empty() {
            return Err(BridgeError::new(
                "E_DATASET_NOT_FOUND",
                "Pilih dataset sebelum menjalankan skrip statistik.",
                "Select a dataset before running a statistical script.",
                "dataset id is empty",
            ));
        } else {
            dataset_id_or_empty.to_owned()
        };
        let dataset = self.analysis_dataset(&dataset_id)?;
        let dataset_revision = dataset.revision();
        let ScriptPlan { language, commands } = plan;
        spawn_job(move |cancelled| {
            let mut results = Vec::new();
            results
                .try_reserve_exact(commands.len())
                .map_err(|_| allocation_error())?;
            for (index, command) in commands.into_iter().enumerate() {
                if cancelled.load(Ordering::Acquire) {
                    return Err(cancelled_error());
                }
                let command_index = index + 1;
                let mut request = MethodRequest::new(
                    command.method_id.clone(),
                    dataset_id.clone(),
                    CompatibilityProfile::Neutral,
                );
                request.roles = command.roles.clone();
                request.options = command
                    .options
                    .iter()
                    .map(|(key, value)| {
                        let value = match value {
                            ScriptOption::Boolean(value) => MethodOptionValue::Boolean(*value),
                            ScriptOption::Integer(value) => MethodOptionValue::Integer(*value),
                            ScriptOption::Text(value) => MethodOptionValue::String(value.clone()),
                        };
                        (key.clone(), value)
                    })
                    .collect();
                let mut result = execute_method_result_value(&dataset, &request, cancelled)?;
                prefix_result_block_ids(&mut result, &format!("script_command_{command_index}"))?;
                results.push((
                    command_index,
                    command.source_line,
                    command.method_id,
                    result,
                ));
            }
            script_result_value(language, &dataset_id, dataset_revision, results)
        })
    }

    pub fn model_import(&self, path: &str, format: &str) -> Result<String, BridgeError> {
        let normalized = format.to_ascii_lowercase();
        match normalized.as_str() {
            "splsm" => splsm::import_file(path).map(|result| result.to_json()),
            "wf1" => Err(BridgeError::new(
                "E_METHOD_NOT_IMPLEMENTED",
                "Impor MicroTSP WF1 belum tersedia pada build saat ini.",
                "MicroTSP WF1 import is not implemented in the current build.",
                &format!("{normalized}: {path}"),
            )),
            _ => Err(BridgeError::new(
                "E_FILE_FORMAT_UNSUPPORTED",
                "Format model tidak didukung.",
                "The model format is not supported.",
                &format!("{normalized}: {path}"),
            )),
        }
    }

    pub fn project_save(&self, path: &str, project_json: &str) -> Result<String, BridgeError> {
        let project = sforge::parse_request(project_json)?;
        let state = lock_unpoisoned(&self.state);
        let history = state
            .datasets
            .get(&project.dataset_id)
            .ok_or_else(|| dataset_not_found_error(&project.dataset_id))?;
        sforge::save_project(path, &project, history.current_dataset())
    }

    pub fn project_open(&self, path: &str) -> Result<String, BridgeError> {
        let project = sforge::read_project(path)?;
        let state = lock_unpoisoned(&self.state);
        let history = state
            .datasets
            .get(&project.dataset_id)
            .ok_or_else(|| dataset_not_found_error(&project.dataset_id))?;
        let binding = sforge::validate_dataset_binding(&project, history.current_dataset())?;
        Ok(sforge::open_result(&project, &binding))
    }

    pub fn export_table(&self, table_json: &str, format: &str) -> Result<String, BridgeError> {
        let table = parse_json(table_json)?;
        let format = format.to_ascii_lowercase();
        let columns = table
            .get("columns")
            .and_then(JsonValue::as_array)
            .ok_or_else(|| invalid_export_error("table.columns must be an array"))?;
        let rows = table
            .get("rows")
            .and_then(JsonValue::as_array)
            .ok_or_else(|| invalid_export_error("table.rows must be an array"))?;
        let labels = columns
            .iter()
            .map(|column| {
                column
                    .get("label")
                    .and_then(JsonValue::as_str)
                    .or_else(|| column.get("key").and_then(JsonValue::as_str))
                    .map(str::to_owned)
                    .ok_or_else(|| invalid_export_error("each column requires label or key"))
            })
            .collect::<Result<Vec<_>, _>>()?;
        for row in rows {
            let cells = row
                .as_array()
                .ok_or_else(|| invalid_export_error("each row must be an array"))?;
            if cells.len() != columns.len() {
                return Err(invalid_export_error(
                    "row width does not match table columns",
                ));
            }
        }
        let content = match format.as_str() {
            "csv" => render_csv(&labels, rows),
            "html" => render_html(&labels, rows),
            "latex_booktabs" => render_latex(&labels, rows, columns),
            _ => {
                return Err(BridgeError::new(
                    "E_FILE_FORMAT_UNSUPPORTED",
                    "Format ekspor tabel tidak didukung.",
                    "The table export format is not supported.",
                    &format,
                ));
            }
        };
        Ok(object(vec![
            ("format", JsonValue::string(format)),
            ("content", JsonValue::string(content)),
        ])
        .to_json())
    }

    fn dataset(&self, dataset_id: &str) -> Result<Dataset, BridgeError> {
        lock_unpoisoned(&self.state)
            .datasets
            .get(dataset_id)
            .map(|history| history.current_dataset().clone())
            .ok_or_else(|| dataset_not_found_error(dataset_id))
    }

    fn analysis_dataset(&self, dataset_id: &str) -> Result<Dataset, BridgeError> {
        // Capture selected rows and revision under the same session lock so a
        // concurrent mutation cannot split the snapshot across revisions.
        let state = lock_unpoisoned(&self.state);
        let history = state
            .datasets
            .get(dataset_id)
            .ok_or_else(|| dataset_not_found_error(dataset_id))?;
        history
            .current_dataset()
            .analysis_view()
            .map_err(BridgeError::from)
    }

    fn allocate_dataset_id(&self) -> Result<String, BridgeError> {
        let mut state = lock_unpoisoned(&self.state);
        loop {
            let sequence = state.next_dataset_sequence.checked_add(1).ok_or_else(|| {
                BridgeError::new(
                    "E_INTERNAL",
                    "Sesi tidak dapat membuat ID dataset baru.",
                    "The session cannot allocate another dataset ID.",
                    "dataset ID sequence exhausted",
                )
            })?;
            state.next_dataset_sequence = sequence;
            let dataset_id = format!("dataset-{sequence}");
            if !state.datasets.contains_key(&dataset_id) {
                return Ok(dataset_id);
            }
        }
    }
}

/// UniFFI-only method adapters keep the existing host Rust API stable while
/// mapping owned FFI values onto the borrowed JSON facade.
#[uniffi::export]
impl Session {
    #[uniffi::method(name = "dataset_open")]
    pub fn ffi_dataset_open(
        &self,
        path: String,
        format: String,
        options_json: String,
    ) -> Result<String, UniFfiBridgeError> {
        ffi_boundary(|| self.dataset_open(&path, &format, &options_json))
    }

    #[uniffi::method(name = "load_sample_dataset")]
    pub fn ffi_load_sample_dataset(&self, sample_id: String) -> Result<String, UniFfiBridgeError> {
        ffi_boundary(|| self.load_sample_dataset(&sample_id))
    }

    #[uniffi::method(name = "dataset_rows")]
    pub fn ffi_dataset_rows(
        &self,
        dataset_id: String,
        offset: u64,
        limit: u32,
        cols: Vec<u32>,
    ) -> Result<String, UniFfiBridgeError> {
        ffi_boundary(|| self.dataset_rows(&dataset_id, offset, limit, &cols))
    }

    #[uniffi::method(name = "dataset_info")]
    pub fn ffi_dataset_info(&self, dataset_id: String) -> Result<String, UniFfiBridgeError> {
        ffi_boundary(|| self.dataset_info(&dataset_id))
    }

    #[uniffi::method(name = "dataset_column_profile")]
    pub fn ffi_dataset_column_profile(
        &self,
        dataset_id: String,
        col: u32,
    ) -> Result<String, UniFfiBridgeError> {
        ffi_boundary(|| self.dataset_column_profile(&dataset_id, col))
    }

    #[uniffi::method(name = "dataset_apply")]
    pub fn ffi_dataset_apply(
        &self,
        dataset_id: String,
        op_json: String,
    ) -> Result<String, UniFfiBridgeError> {
        ffi_boundary(|| self.dataset_apply(&dataset_id, &op_json))
    }

    #[uniffi::method(name = "dataset_undo")]
    pub fn ffi_dataset_undo(&self, dataset_id: String) -> Result<String, UniFfiBridgeError> {
        ffi_boundary(|| self.dataset_undo(&dataset_id))
    }

    #[uniffi::method(name = "dataset_redo")]
    pub fn ffi_dataset_redo(&self, dataset_id: String) -> Result<String, UniFfiBridgeError> {
        ffi_boundary(|| self.dataset_redo(&dataset_id))
    }

    #[uniffi::method(name = "dataset_save")]
    pub fn ffi_dataset_save(
        &self,
        dataset_id: String,
        path: String,
        format: String,
    ) -> Result<String, UniFfiBridgeError> {
        ffi_boundary(|| self.dataset_save(&dataset_id, &path, &format))
    }

    #[uniffi::method(name = "validate_request")]
    pub fn ffi_validate_request(&self, request_json: String) -> Result<String, UniFfiBridgeError> {
        ffi_boundary(|| Ok(self.validate_request(&request_json)))
    }

    #[uniffi::method(name = "run_method")]
    pub fn ffi_run_method(&self, request_json: String) -> Result<Arc<Job>, UniFfiBridgeError> {
        ffi_boundary(|| self.run_method(&request_json))
    }

    #[uniffi::method(name = "run_script")]
    pub fn ffi_run_script(
        &self,
        language: String,
        source: String,
        dataset_id: Option<String>,
    ) -> Result<Arc<Job>, UniFfiBridgeError> {
        ffi_boundary(|| self.run_script(&language, &source, dataset_id.as_deref().unwrap_or("")))
    }

    #[uniffi::method(name = "model_import")]
    pub fn ffi_model_import(
        &self,
        path: String,
        format: String,
    ) -> Result<String, UniFfiBridgeError> {
        ffi_boundary(|| self.model_import(&path, &format))
    }

    #[uniffi::method(name = "project_save")]
    pub fn ffi_project_save(
        &self,
        path: String,
        project_json: String,
    ) -> Result<String, UniFfiBridgeError> {
        ffi_boundary(|| self.project_save(&path, &project_json))
    }

    #[uniffi::method(name = "project_open")]
    pub fn ffi_project_open(&self, path: String) -> Result<String, UniFfiBridgeError> {
        ffi_boundary(|| self.project_open(&path))
    }

    #[uniffi::method(name = "export_table")]
    pub fn ffi_export_table(
        &self,
        table_json: String,
        format: String,
    ) -> Result<String, UniFfiBridgeError> {
        ffi_boundary(|| self.export_table(&table_json, &format))
    }
}

#[derive(Debug, Clone)]
struct JobSnapshot {
    state: String,
    progress: u8,
    stage: String,
    result: Option<JsonValue>,
    error: Option<JsonValue>,
}

/// Thread-safe job handle. A completed result remains available on every poll.
#[derive(Debug, uniffi::Object)]
pub struct Job {
    snapshot: Mutex<JobSnapshot>,
    cancelled: Arc<AtomicBool>,
}

impl Job {
    fn new() -> Self {
        Self {
            snapshot: Mutex::new(JobSnapshot {
                state: "queued".to_owned(),
                progress: 0,
                stage: "queued".to_owned(),
                result: None,
                error: None,
            }),
            cancelled: Arc::new(AtomicBool::new(false)),
        }
    }

    pub fn poll(&self) -> String {
        let snapshot = lock_unpoisoned(&self.snapshot);
        let mut fields = vec![
            ("state", JsonValue::string(snapshot.state.clone())),
            ("progress", JsonValue::Number(snapshot.progress.to_string())),
            ("stage", JsonValue::string(snapshot.stage.clone())),
        ];
        if let Some(result) = &snapshot.result {
            fields.push(("result", result.clone()));
        }
        if let Some(error) = &snapshot.error {
            fields.push(("error", error.clone()));
        }
        object(fields).to_json()
    }

    pub fn cancel(&self) {
        let snapshot = lock_unpoisoned(&self.snapshot);
        if snapshot.state == "queued" || snapshot.state == "running" {
            self.cancelled.store(true, Ordering::Release);
        }
    }
}

#[uniffi::export]
impl Job {
    #[uniffi::method(name = "poll")]
    pub fn ffi_poll(&self) -> String {
        ffi_job_poll_boundary(|| self.poll())
    }

    #[uniffi::method(name = "cancel")]
    pub fn ffi_cancel(&self) -> Result<(), UniFfiBridgeError> {
        ffi_boundary(|| {
            self.cancel();
            Ok(())
        })
    }
}

fn spawn_job<F>(operation: F) -> Result<Arc<Job>, BridgeError>
where
    F: FnOnce(&AtomicBool) -> Result<JsonValue, BridgeError> + Send + 'static,
{
    let job = Arc::new(Job::new());
    let worker_job = Arc::clone(&job);
    let cancellation = Arc::clone(&job.cancelled);
    let _worker = thread::Builder::new()
        .name("statforge-job".to_owned())
        .spawn(move || {
            {
                let mut snapshot = lock_unpoisoned(&worker_job.snapshot);
                snapshot.state = "running".to_owned();
                snapshot.progress = 5;
                snapshot.stage = "running".to_owned();
            }
            let outcome = catch_unwind(AssertUnwindSafe(|| operation(&cancellation)));
            let mut snapshot = lock_unpoisoned(&worker_job.snapshot);
            if cancellation.load(Ordering::Acquire) {
                let error = cancelled_error();
                snapshot.state = "cancelled".to_owned();
                snapshot.progress = 100;
                snapshot.stage = "cancelled".to_owned();
                snapshot.error = Some(error.to_value());
                snapshot.result = None;
                return;
            }
            match outcome {
                Ok(Ok(result)) => {
                    snapshot.state = "succeeded".to_owned();
                    snapshot.progress = 100;
                    snapshot.stage = "complete".to_owned();
                    snapshot.result = Some(result);
                    snapshot.error = None;
                }
                Ok(Err(error)) => {
                    snapshot.state = "failed".to_owned();
                    snapshot.progress = 100;
                    snapshot.stage = "failed".to_owned();
                    snapshot.error = Some(error.to_value());
                    snapshot.result = None;
                }
                Err(_) => {
                    let error = BridgeError::new(
                        "E_INTERNAL",
                        "Terjadi kesalahan internal saat menjalankan analisis.",
                        "An internal error occurred while running the analysis.",
                        "panic caught at the job boundary",
                    );
                    snapshot.state = "failed".to_owned();
                    snapshot.progress = 100;
                    snapshot.stage = "failed".to_owned();
                    snapshot.error = Some(error.to_value());
                    snapshot.result = None;
                }
            }
        })
        .map_err(|error| {
            BridgeError::new(
                "E_INTERNAL",
                "Pekerjaan analisis tidak dapat dimulai.",
                "The analysis job could not be started.",
                &error.to_string(),
            )
        })?;
    Ok(job)
}

const MAX_MODEL_CONSTRUCTS: usize = 256;
const MAX_MODEL_INDICATORS: usize = 4_096;
const MAX_MODEL_PATHS: usize = 4_096;
const MAX_MODEL_MODERATIONS: usize = 4_096;
const MAX_MODEL_LAYOUT_ENTRIES: usize = 256;
const MAX_MODEL_TEXT_BYTES: usize = 256;
const MAX_MODEL_IMPORT_FILE_BYTES: u64 = 16 * 1024 * 1024;

fn invalid_model_request(path: &str) -> BridgeError {
    BridgeError::new(
        "E_INVALID_REQUEST",
        "Struktur model tidak valid.",
        "The model structure is invalid.",
        path,
    )
}

fn model_string(value: &JsonValue, key: &str, path: &str) -> Result<String, BridgeError> {
    let field_path = format!("{path}.{key}");
    let text = value
        .get(key)
        .and_then(JsonValue::as_str)
        .ok_or_else(|| invalid_model_request(&field_path))?;
    if text.trim().is_empty()
        || text.len() > MAX_MODEL_TEXT_BYTES
        || text.chars().any(char::is_control)
    {
        return Err(invalid_model_request(&field_path));
    }
    Ok(text.to_owned())
}

fn model_string_list(
    value: &JsonValue,
    key: &str,
    path: &str,
    max_items: usize,
) -> Result<Vec<String>, BridgeError> {
    let field_path = format!("{path}.{key}");
    let items = value
        .get(key)
        .and_then(JsonValue::as_array)
        .ok_or_else(|| invalid_model_request(&field_path))?;
    if items.len() > max_items {
        return Err(invalid_model_request(&field_path));
    }
    let mut output = Vec::with_capacity(items.len());
    for (index, item) in items.iter().enumerate() {
        let text = item
            .as_str()
            .ok_or_else(|| invalid_model_request(&format!("{field_path}[{index}]")))?;
        if text.trim().is_empty()
            || text.len() > MAX_MODEL_TEXT_BYTES
            || text.chars().any(char::is_control)
        {
            return Err(invalid_model_request(&format!("{field_path}[{index}]")));
        }
        output.push(text.to_owned());
    }
    Ok(output)
}

fn parse_sem_model_spec(value: &JsonValue) -> Result<SemModelSpecification, BridgeError> {
    if value.as_object().is_none() {
        return Err(invalid_model_request("model"));
    }
    let construct_values = value
        .get("constructs")
        .and_then(JsonValue::as_array)
        .ok_or_else(|| invalid_model_request("model.constructs"))?;
    if construct_values.is_empty() || construct_values.len() > MAX_MODEL_CONSTRUCTS {
        return Err(invalid_model_request("model.constructs"));
    }

    let mut constructs = Vec::with_capacity(construct_values.len());
    let mut construct_ids = HashSet::with_capacity(construct_values.len());
    let mut total_indicators = 0_usize;
    for (index, value) in construct_values.iter().enumerate() {
        let path = format!("model.constructs[{index}]");
        if value.as_object().is_none() {
            return Err(invalid_model_request(&path));
        }
        let id = model_string(value, "id", &path)?;
        if !construct_ids.insert(id.clone()) {
            return Err(invalid_model_request(&format!("{path}.id")));
        }
        let name = model_string(value, "name", &path)?;
        let mode = model_string(value, "mode", &path)?;
        if !matches!(mode.as_str(), "reflective" | "formative" | "composite") {
            return Err(invalid_model_request(&format!("{path}.mode")));
        }
        let indicators = model_string_list(value, "indicators", &path, MAX_MODEL_INDICATORS)?;
        total_indicators = total_indicators
            .checked_add(indicators.len())
            .ok_or_else(|| invalid_model_request("model.constructs.indicators"))?;
        if total_indicators > MAX_MODEL_INDICATORS {
            return Err(invalid_model_request("model.constructs.indicators"));
        }
        let mut unique_indicators = HashSet::with_capacity(indicators.len());
        if indicators
            .iter()
            .any(|indicator| !unique_indicators.insert(indicator.as_str()))
        {
            return Err(invalid_model_request(&format!("{path}.indicators")));
        }
        let higher_order = match value.get("higher_order") {
            None | Some(JsonValue::Null) => None,
            Some(higher_order) => {
                if higher_order.as_object().is_none() {
                    return Err(invalid_model_request(&format!("{path}.higher_order")));
                }
                let lower = model_string_list(
                    higher_order,
                    "lower",
                    &format!("{path}.higher_order"),
                    MAX_MODEL_CONSTRUCTS,
                )?;
                let approach =
                    model_string(higher_order, "approach", &format!("{path}.higher_order"))?;
                if lower.len() < 2
                    || !matches!(approach.as_str(), "repeated_indicators" | "two_stage")
                {
                    return Err(invalid_model_request(&format!("{path}.higher_order")));
                }
                let mut unique_lower = HashSet::with_capacity(lower.len());
                if lower
                    .iter()
                    .any(|construct| !unique_lower.insert(construct.as_str()))
                {
                    return Err(invalid_model_request(&format!("{path}.higher_order.lower")));
                }
                Some(SemHigherOrder { lower, approach })
            }
        };
        if indicators.is_empty() && higher_order.is_none() {
            return Err(invalid_model_request(&format!("{path}.indicators")));
        }
        constructs.push(SemConstruct {
            id,
            name,
            mode,
            indicators,
            higher_order,
        });
    }

    for construct in &constructs {
        if let Some(higher_order) = &construct.higher_order {
            for lower in &higher_order.lower {
                if lower == &construct.id || !construct_ids.contains(lower) {
                    return Err(invalid_model_request("model.constructs.higher_order.lower"));
                }
            }
        }
    }

    let path_values = value
        .get("paths")
        .and_then(JsonValue::as_array)
        .ok_or_else(|| invalid_model_request("model.paths"))?;
    if path_values.len() > MAX_MODEL_PATHS {
        return Err(invalid_model_request("model.paths"));
    }
    let mut paths = Vec::with_capacity(path_values.len());
    let mut path_keys = HashSet::with_capacity(path_values.len());
    for (index, value) in path_values.iter().enumerate() {
        let path = format!("model.paths[{index}]");
        if value.as_object().is_none() {
            return Err(invalid_model_request(&path));
        }
        let from = model_string(value, "from", &path)?;
        let to = model_string(value, "to", &path)?;
        if from == to || !construct_ids.contains(&from) || !construct_ids.contains(&to) {
            return Err(invalid_model_request(&path));
        }
        if !path_keys.insert((from.clone(), to.clone())) {
            return Err(invalid_model_request(&path));
        }
        paths.push(SemPath { from, to });
    }

    let moderation_values = value
        .get("moderations")
        .and_then(JsonValue::as_array)
        .ok_or_else(|| invalid_model_request("model.moderations"))?;
    if moderation_values.len() > MAX_MODEL_MODERATIONS {
        return Err(invalid_model_request("model.moderations"));
    }
    let mut moderations = Vec::with_capacity(moderation_values.len());
    let mut moderation_keys = HashSet::with_capacity(moderation_values.len());
    for (index, value) in moderation_values.iter().enumerate() {
        let path = format!("model.moderations[{index}]");
        if value.as_object().is_none() {
            return Err(invalid_model_request(&path));
        }
        let moderator = model_string(value, "moderator", &path)?;
        let path_from = model_string(value, "path_from", &path)?;
        let path_to = model_string(value, "path_to", &path)?;
        let approach = model_string(value, "approach", &path)?;
        if !matches!(approach.as_str(), "two_stage" | "product")
            || !construct_ids.contains(&moderator)
            || !construct_ids.contains(&path_from)
            || !construct_ids.contains(&path_to)
            || moderator == path_from
            || moderator == path_to
            || !path_keys.contains(&(path_from.clone(), path_to.clone()))
            || !moderation_keys.insert((moderator.clone(), path_from.clone(), path_to.clone()))
        {
            return Err(invalid_model_request(&path));
        }
        moderations.push(SemModeration {
            moderator,
            path_from,
            path_to,
            approach,
        });
    }

    let layout_values = value
        .get("layout")
        .and_then(JsonValue::as_object)
        .ok_or_else(|| invalid_model_request("model.layout"))?;
    if layout_values.len() > MAX_MODEL_LAYOUT_ENTRIES {
        return Err(invalid_model_request("model.layout"));
    }
    let mut layout = BTreeMap::new();
    for (id, value) in layout_values {
        if !construct_ids.contains(id) || value.as_object().is_none() {
            return Err(invalid_model_request("model.layout"));
        }
        let x = value
            .get("x")
            .and_then(JsonValue::as_f64)
            .ok_or_else(|| invalid_model_request(&format!("model.layout.{id}.x")))?;
        let y = value
            .get("y")
            .and_then(JsonValue::as_f64)
            .ok_or_else(|| invalid_model_request(&format!("model.layout.{id}.y")))?;
        layout.insert(id.clone(), SemLayoutPosition { x, y });
    }

    Ok(SemModelSpecification {
        constructs,
        paths,
        moderations,
        layout,
    })
}

fn parse_method_request(input: &str) -> Result<MethodRequest, BridgeError> {
    let value = parse_json(input)?;
    if value.get("contract").and_then(JsonValue::as_str) != Some("1.0") {
        return Err(BridgeError::new(
            "E_INVALID_REQUEST",
            "Versi kontrak harus 1.0.",
            "The contract version must be 1.0.",
            "contract",
        ));
    }
    let required_string = |key: &str| -> Result<String, BridgeError> {
        value
            .get(key)
            .and_then(JsonValue::as_str)
            .map(str::to_owned)
            .ok_or_else(|| {
                BridgeError::new(
                    "E_INVALID_REQUEST",
                    "Permintaan tidak memiliki field teks yang wajib.",
                    "The request is missing a required string field.",
                    key,
                )
            })
    };
    let method_id = required_string("method_id")?;
    let dataset_id = required_string("dataset_id")?;
    let profile_text = required_string("profile")?;
    let profile = CompatibilityProfile::parse(&profile_text).ok_or_else(|| {
        BridgeError::new(
            "E_INVALID_REQUEST",
            "Profil kompatibilitas tidak dikenal.",
            "The compatibility profile is not recognized.",
            &profile_text,
        )
    })?;
    let seed = value
        .get("seed")
        .and_then(JsonValue::as_u64)
        .ok_or_else(|| {
            BridgeError::new(
                "E_INVALID_REQUEST",
                "Seed harus berupa bilangan bulat unsigned 64-bit.",
                "Seed must be an unsigned 64-bit integer.",
                "seed",
            )
        })?;
    let roles_value = value
        .get("roles")
        .and_then(JsonValue::as_object)
        .ok_or_else(|| {
            BridgeError::new(
                "E_INVALID_REQUEST",
                "Field roles harus berupa objek JSON.",
                "The roles field must be a JSON object.",
                "roles",
            )
        })?;
    let mut roles = BTreeMap::new();
    for (key, values) in roles_value {
        let items = values.as_array().ok_or_else(|| {
            BridgeError::new(
                "E_INVALID_REQUEST",
                "Setiap role harus berupa daftar nama variabel.",
                "Each role must be an array of variable names.",
                key,
            )
        })?;
        let mut names = Vec::new();
        names
            .try_reserve_exact(items.len())
            .map_err(|_| allocation_error())?;
        for item in items {
            names.push(item.as_str().map(str::to_owned).ok_or_else(|| {
                BridgeError::new(
                    "E_INVALID_REQUEST",
                    "Nama variabel pada role harus berupa teks.",
                    "Role variable names must be strings.",
                    key,
                )
            })?);
        }
        roles.insert(key.clone(), names);
    }
    let options_value = value
        .get("options")
        .and_then(JsonValue::as_object)
        .ok_or_else(|| {
            BridgeError::new(
                "E_INVALID_REQUEST",
                "Field options harus berupa objek JSON.",
                "The options field must be a JSON object.",
                "options",
            )
        })?;
    let mut options = BTreeMap::new();
    for (key, option) in options_value {
        let value = match option {
            JsonValue::Boolean(value) => MethodOptionValue::Boolean(*value),
            JsonValue::Number(value) => match value.parse::<i64>() {
                Ok(integer)
                    if !value.contains('.') && !value.contains('e') && !value.contains('E') =>
                {
                    MethodOptionValue::Integer(integer)
                }
                _ => MethodOptionValue::Number(option.as_f64().ok_or_else(|| {
                    BridgeError::new(
                        "E_INVALID_REQUEST",
                        "Opsi numerik harus berhingga.",
                        "Numeric options must be finite.",
                        key,
                    )
                })?),
            },
            JsonValue::String(value) => MethodOptionValue::String(value.clone()),
            _ => {
                return Err(BridgeError::new(
                    "E_INVALID_REQUEST",
                    "Tipe opsi tidak didukung.",
                    "The option value type is not supported.",
                    key,
                ));
            }
        };
        options.insert(key.clone(), value);
    }
    let model = value.get("model").map(parse_sem_model_spec).transpose()?;
    Ok(MethodRequest {
        method_id,
        dataset_id,
        profile,
        roles,
        options,
        seed,
        model,
    })
}

fn method_descriptor_value(method: &MethodDescriptor) -> JsonValue {
    let slots = method
        .slots
        .iter()
        .map(|slot| {
            object(vec![
                ("key", JsonValue::string(slot.key.clone())),
                ("label_id", JsonValue::string(slot.label_id.clone())),
                ("label_en", JsonValue::string(slot.label_en.clone())),
                (
                    "accepts",
                    object(vec![
                        (
                            "measures",
                            JsonValue::array_from(
                                slot.measures
                                    .iter()
                                    .map(|measure| JsonValue::string(measure_name(*measure))),
                            ),
                        ),
                        (
                            "dtypes",
                            JsonValue::array_from(
                                slot.data_types
                                    .iter()
                                    .map(|data_type| JsonValue::string(data_type.to_string())),
                            ),
                        ),
                    ]),
                ),
                ("min", JsonValue::number_usize(slot.min)),
                ("max", JsonValue::number_usize(slot.max)),
                ("required", JsonValue::Boolean(slot.required)),
            ])
        })
        .collect::<Vec<_>>();
    let options = method
        .options
        .iter()
        .map(|option| {
            object(vec![
                ("key", JsonValue::string(option.key.clone())),
                ("type", JsonValue::string(option.kind.as_str())),
                ("default", option_value(&option.default)),
                ("advanced", JsonValue::Boolean(option.advanced)),
                ("label_id", JsonValue::string(option.label_id.clone())),
                ("label_en", JsonValue::string(option.label_en.clone())),
            ])
        })
        .collect::<Vec<_>>();
    let references = method
        .references
        .iter()
        .map(|reference| {
            object(vec![
                ("id", JsonValue::string(reference.id.clone())),
                (
                    "citation_text",
                    JsonValue::string(reference.citation_text.clone()),
                ),
                ("doi", optional_string(reference.doi.as_deref())),
                ("url", optional_string(reference.url.as_deref())),
                ("why_id", JsonValue::string(reference.why_id.clone())),
                ("why_en", JsonValue::string(reference.why_en.clone())),
                ("verified", JsonValue::Boolean(reference.verified)),
            ])
        })
        .collect::<Vec<_>>();
    object(vec![
        ("id", JsonValue::string(method.id.clone())),
        ("tier", JsonValue::string(method.tier.clone())),
        ("family", JsonValue::string(method.family.clone())),
        ("priority", JsonValue::string(method.priority.as_str())),
        ("title_id", JsonValue::string(method.title_id.clone())),
        ("title_en", JsonValue::string(method.title_en.clone())),
        (
            "description_id",
            JsonValue::string(method.description_id.clone()),
        ),
        (
            "description_en",
            JsonValue::string(method.description_en.clone()),
        ),
        ("status", JsonValue::string(method.status.as_str())),
        (
            "profiles_supported",
            JsonValue::array_from(
                method
                    .profiles_supported
                    .iter()
                    .map(|profile| JsonValue::string(profile.as_str())),
            ),
        ),
        ("slots", JsonValue::Array(slots)),
        ("options", JsonValue::Array(options)),
        ("references", JsonValue::Array(references)),
        (
            "supports_canvas",
            JsonValue::Boolean(method.supports_canvas),
        ),
    ])
}

fn dataset_info_value(info: &DatasetInfo) -> JsonValue {
    let columns = info
        .columns
        .iter()
        .map(|column| {
            let labels = JsonValue::Object(
                column
                    .value_labels
                    .iter()
                    .map(|(key, value)| (key.clone(), JsonValue::string(value.clone())))
                    .collect(),
            );
            object(vec![
                ("index", JsonValue::number_u64(u64::from(column.index))),
                ("name", JsonValue::string(column.name.clone())),
                (
                    "label",
                    column
                        .label
                        .as_ref()
                        .map(|label| JsonValue::string(label.clone()))
                        .unwrap_or_else(|| JsonValue::string("")),
                ),
                ("dtype", JsonValue::string(column.data_type.to_string())),
                ("measure", JsonValue::string(measure_name(column.measure))),
                ("value_labels", labels),
                (
                    "user_missing",
                    JsonValue::array_from(column.user_missing.iter().map(value_json)),
                ),
                ("n_missing", JsonValue::number_usize(column.n_missing)),
            ])
        })
        .collect::<Vec<_>>();
    object(vec![
        ("dataset_id", JsonValue::string(info.dataset_id.clone())),
        ("name", JsonValue::string(info.name.clone())),
        ("n_rows", JsonValue::number_usize(info.n_rows)),
        ("n_cols", JsonValue::number_usize(info.n_cols)),
        ("revision", JsonValue::number_u64(info.revision)),
        ("can_undo", JsonValue::Boolean(info.can_undo)),
        ("can_redo", JsonValue::Boolean(info.can_redo)),
        ("filter_active", JsonValue::Boolean(info.filter_active)),
        (
            "weight_col",
            info.weight_col
                .map(|value| JsonValue::number_u64(u64::from(value)))
                .unwrap_or(JsonValue::Null),
        ),
        (
            "split_cols",
            JsonValue::array_from(
                info.split_cols
                    .iter()
                    .map(|value| JsonValue::number_u64(u64::from(*value))),
            ),
        ),
        ("columns", JsonValue::Array(columns)),
    ])
}

fn rows_window_value(window: &RowsWindow) -> JsonValue {
    let columns =
        window
            .columns
            .iter()
            .map(|column| {
                object(vec![
                    ("index", JsonValue::number_u64(u64::from(column.index))),
                    ("name", JsonValue::string(column.name.clone())),
                    (
                        "values",
                        JsonValue::array_from(column.values.iter().map(|value| {
                            value.as_ref().map(value_json).unwrap_or(JsonValue::Null)
                        })),
                    ),
                    (
                        "user_missing_flags",
                        JsonValue::array_from(
                            column
                                .user_missing_flags
                                .iter()
                                .map(|flag| JsonValue::Boolean(*flag)),
                        ),
                    ),
                ])
            })
            .collect::<Vec<_>>();
    object(vec![
        ("dataset_id", JsonValue::string(window.dataset_id.clone())),
        ("revision", JsonValue::number_u64(window.revision)),
        ("offset", JsonValue::number_u64(window.offset)),
        ("row_count", JsonValue::number_usize(window.row_count)),
        ("columns", JsonValue::Array(columns)),
    ])
}

fn method_result_value(result: &MethodResult) -> JsonValue {
    let warnings = result
        .warnings
        .iter()
        .map(|warning| {
            object(vec![
                ("code", JsonValue::string(warning.code.clone())),
                ("message_id", JsonValue::string(warning.message_id.clone())),
                ("message_en", JsonValue::string(warning.message_en.clone())),
            ])
        })
        .collect::<Vec<_>>();
    let blocks = result
        .blocks
        .iter()
        .map(|block| match block {
            ResultBlock::Table(table) => table_value(table),
            ResultBlock::Chart(chart) => chart_value(chart),
        })
        .collect::<Vec<_>>();
    let references = result
        .references
        .iter()
        .map(|reference| {
            object(vec![
                ("id", JsonValue::string(reference.id.clone())),
                (
                    "citation_text",
                    JsonValue::string(reference.citation_text.clone()),
                ),
                ("doi", optional_string(reference.doi.as_deref())),
                ("url", optional_string(reference.url.as_deref())),
                ("why_id", JsonValue::string(reference.why_id.clone())),
                ("why_en", JsonValue::string(reference.why_en.clone())),
                ("verified", JsonValue::Boolean(reference.verified)),
            ])
        })
        .collect::<Vec<_>>();
    let options = JsonValue::Object(
        result
            .options_effective
            .iter()
            .map(|(key, value)| (key.clone(), option_value(value)))
            .collect(),
    );
    object(vec![
        ("contract", JsonValue::string(result.contract)),
        ("method_id", JsonValue::string(result.method_id.clone())),
        ("profile", JsonValue::string(result.profile.as_str())),
        ("seed", JsonValue::number_u64(result.seed)),
        ("engine_version", JsonValue::string(result.engine_version)),
        ("options_effective", options),
        ("warnings", JsonValue::Array(warnings)),
        ("blocks", JsonValue::Array(blocks)),
        ("references", JsonValue::Array(references)),
    ])
}

/// Executes a method on an already-filtered snapshot, combining per-group
/// output when Split Group is configured.
fn execute_method_result_value(
    dataset: &Dataset,
    request: &MethodRequest,
    cancelled: &AtomicBool,
) -> Result<JsonValue, BridgeError> {
    let split_groups = dataset
        .split_groups_cancellable(cancelled)
        .map_err(BridgeError::from)?;
    if split_groups.columns.is_empty() {
        let result =
            execute_method_cancellable(dataset, request, cancelled).map_err(BridgeError::from)?;
        return Ok(method_result_value(&result));
    }
    if split_groups.groups.is_empty() {
        if dataset.row_count() != 0 {
            return Err(BridgeError::new(
                "E_INTERNAL",
                "Grup Split Group tidak dapat dibentuk.",
                "The Split Group partitions could not be formed.",
                "an active split configuration produced no groups for a non-empty analysis snapshot",
            ));
        }
        // The caller supplies an analysis snapshot after filtering. Run on that
        // empty snapshot only to preserve normal method/request validation; do
        // not fall back to the unfiltered dataset or fabricate split results.
        let result =
            execute_method_cancellable(dataset, request, cancelled).map_err(BridgeError::from)?;
        return Ok(method_result_value(&result));
    }

    let mut base_result = None;
    let mut blocks = Vec::new();
    let mut warnings = Vec::new();
    for (index, group) in split_groups.groups.iter().enumerate() {
        if cancelled.load(Ordering::Acquire) {
            return Err(cancelled_error());
        }
        let grouped_dataset = dataset
            .materialize_split_group(&split_groups, index, cancelled)
            .map_err(BridgeError::from)?;
        let result = execute_method_cancellable(&grouped_dataset, request, cancelled)
            .map_err(BridgeError::from)?;
        let (result_header, group_blocks, group_warnings) =
            split_result_sections(method_result_value(&result))?;
        if base_result.is_none() {
            base_result = Some(result_header);
        }
        let group_index = index + 1;
        let group_value = split_group_context(&split_groups.columns, group.values(), group_index)?;
        append_split_result_items(&mut blocks, group_blocks, &group_value, group_index, true)?;
        append_split_result_items(
            &mut warnings,
            group_warnings,
            &group_value,
            group_index,
            false,
        )?;
    }

    let mut combined = base_result.ok_or_else(|| {
        BridgeError::new(
            "E_INTERNAL",
            "Hasil grup tidak dapat digabungkan.",
            "The split-group results could not be combined.",
            "no split result was produced",
        )
    })?;
    match &mut combined {
        JsonValue::Object(fields) => {
            fields.insert("blocks".to_owned(), JsonValue::Array(blocks));
            fields.insert("warnings".to_owned(), JsonValue::Array(warnings));
        }
        _ => {
            return Err(BridgeError::new(
                "E_INTERNAL",
                "Hasil analisis tidak valid.",
                "The analysis result is invalid.",
                "serialized method result is not an object",
            ));
        }
    }
    Ok(combined)
}

fn split_result_sections(
    result: JsonValue,
) -> Result<(JsonValue, Vec<JsonValue>, Vec<JsonValue>), BridgeError> {
    let JsonValue::Object(mut fields) = result else {
        return Err(BridgeError::new(
            "E_INTERNAL",
            "Hasil analisis tidak valid.",
            "The analysis result is invalid.",
            "serialized method result is not an object",
        ));
    };
    let Some(JsonValue::Array(blocks)) = fields.remove("blocks") else {
        return Err(BridgeError::new(
            "E_INTERNAL",
            "Hasil analisis tidak memiliki blok.",
            "The analysis result has no blocks array.",
            "serialized method result blocks is not an array",
        ));
    };
    let Some(JsonValue::Array(warnings)) = fields.remove("warnings") else {
        return Err(BridgeError::new(
            "E_INTERNAL",
            "Hasil analisis tidak memiliki peringatan.",
            "The analysis result has no warnings array.",
            "serialized method result warnings is not an array",
        ));
    };
    Ok((JsonValue::Object(fields), blocks, warnings))
}

fn split_group_context(
    columns: &[String],
    values: &[Option<Value>],
    group_index: usize,
) -> Result<JsonValue, BridgeError> {
    if columns.len() != values.len() {
        return Err(BridgeError::new(
            "E_INTERNAL",
            "Kunci grup tidak sesuai dengan konfigurasi Split Group.",
            "The group keys do not match the Split Group configuration.",
            "split columns and group values have different lengths",
        ));
    }
    let keys = columns
        .iter()
        .zip(values)
        .map(|(column, value)| {
            (
                column.clone(),
                value.as_ref().map(value_json).unwrap_or(JsonValue::Null),
            )
        })
        .collect();
    Ok(object(vec![
        ("index", JsonValue::number_usize(group_index)),
        ("keys", JsonValue::Object(keys)),
    ]))
}

fn append_split_result_items(
    target: &mut Vec<JsonValue>,
    items: Vec<JsonValue>,
    group: &JsonValue,
    group_index: usize,
    prefix_ids: bool,
) -> Result<(), BridgeError> {
    target
        .try_reserve(items.len())
        .map_err(|_| allocation_error())?;
    for mut item in items {
        let JsonValue::Object(fields) = &mut item else {
            return Err(BridgeError::new(
                "E_INTERNAL",
                "Bagian hasil analisis tidak valid.",
                "An analysis result section is invalid.",
                "split result item is not an object",
            ));
        };
        if prefix_ids {
            let id = fields
                .get("id")
                .and_then(JsonValue::as_str)
                .ok_or_else(|| {
                    BridgeError::new(
                        "E_INTERNAL",
                        "Blok hasil analisis tidak memiliki ID.",
                        "An analysis result block has no ID.",
                        "split result block id is not a string",
                    )
                })?;
            fields.insert(
                "id".to_owned(),
                JsonValue::string(format!("split_group_{group_index}_{id}")),
            );
        }
        fields.insert("split_group".to_owned(), group.clone());
        target.push(item);
    }
    Ok(())
}

fn prefix_result_block_ids(result: &mut JsonValue, prefix: &str) -> Result<(), BridgeError> {
    let JsonValue::Object(result_fields) = result else {
        return Err(BridgeError::new(
            "E_INTERNAL",
            "Hasil analisis tidak valid.",
            "The analysis result is invalid.",
            "serialized method result is not an object",
        ));
    };
    let Some(JsonValue::Array(blocks)) = result_fields.get_mut("blocks") else {
        return Err(BridgeError::new(
            "E_INTERNAL",
            "Hasil analisis tidak memiliki tabel.",
            "The analysis result has no blocks array.",
            "serialized method result blocks is not an array",
        ));
    };
    for block in blocks {
        if let JsonValue::Object(fields) = block {
            if let Some(id) = fields.get("id").and_then(JsonValue::as_str) {
                fields.insert("id".to_owned(), JsonValue::string(format!("{prefix}_{id}")));
            }
        }
    }
    Ok(())
}

fn script_result_value(
    language: ScriptLanguage,
    dataset_id: &str,
    dataset_revision: u64,
    command_results: Vec<(usize, usize, String, JsonValue)>,
) -> Result<JsonValue, BridgeError> {
    let mut command_options = Vec::new();
    command_options
        .try_reserve_exact(command_results.len())
        .map_err(|_| allocation_error())?;
    let mut warnings = Vec::new();
    let mut blocks = Vec::new();
    let mut references = Vec::new();

    for (command_index, source_line, method_id, result) in command_results {
        command_options.push(object(vec![
            ("command_index", JsonValue::number_usize(command_index)),
            ("source_line", JsonValue::number_usize(source_line)),
            ("method_id", JsonValue::string(method_id.clone())),
            (
                "options_effective",
                result
                    .get("options_effective")
                    .cloned()
                    .unwrap_or_else(JsonValue::object),
            ),
        ]));
        append_script_result_items(
            &mut warnings,
            result.get("warnings"),
            command_index,
            source_line,
            &method_id,
        )?;
        append_script_result_items(
            &mut blocks,
            result.get("blocks"),
            command_index,
            source_line,
            &method_id,
        )?;
        append_script_result_items(
            &mut references,
            result.get("references"),
            command_index,
            source_line,
            &method_id,
        )?;
    }

    Ok(object(vec![
        ("contract", JsonValue::string("1.0")),
        (
            "method_id",
            JsonValue::string(format!("script.run.{}", language.as_str())),
        ),
        ("dataset_id", JsonValue::string(dataset_id)),
        ("dataset_revision", JsonValue::number_u64(dataset_revision)),
        (
            "profile",
            JsonValue::string(CompatibilityProfile::Neutral.as_str()),
        ),
        ("seed", JsonValue::number_u64(0)),
        ("engine_version", JsonValue::string(ENGINE_VERSION)),
        (
            "options_effective",
            object(vec![("commands", JsonValue::Array(command_options))]),
        ),
        ("warnings", JsonValue::Array(warnings)),
        ("blocks", JsonValue::Array(blocks)),
        ("references", JsonValue::Array(references)),
    ]))
}

fn append_script_result_items(
    target: &mut Vec<JsonValue>,
    source: Option<&JsonValue>,
    command_index: usize,
    source_line: usize,
    method_id: &str,
) -> Result<(), BridgeError> {
    let Some(items) = source.and_then(JsonValue::as_array) else {
        return Ok(());
    };
    target
        .try_reserve(items.len())
        .map_err(|_| allocation_error())?;
    for item in items {
        let mut item = item.clone();
        add_script_command_metadata(&mut item, command_index, source_line, method_id);
        target.push(item);
    }
    Ok(())
}

fn add_script_command_metadata(
    value: &mut JsonValue,
    command_index: usize,
    source_line: usize,
    method_id: &str,
) {
    if let JsonValue::Object(fields) = value {
        fields.insert(
            "command_index".to_owned(),
            JsonValue::number_usize(command_index),
        );
        fields.insert(
            "source_line".to_owned(),
            JsonValue::number_usize(source_line),
        );
        fields.insert("method_id".to_owned(), JsonValue::string(method_id));
    }
}

fn table_value(table: &TableBlock) -> JsonValue {
    let columns = table
        .columns
        .iter()
        .map(|column| {
            object(vec![
                ("key", JsonValue::string(column.key.clone())),
                ("label", JsonValue::string(column.label.clone())),
                ("align", JsonValue::string(column.align.clone())),
                ("format", JsonValue::string(column.format.clone())),
                (
                    "decimals",
                    JsonValue::number_u64(u64::from(column.decimals)),
                ),
            ])
        })
        .collect::<Vec<_>>();
    let rows = table
        .rows
        .iter()
        .map(|row| JsonValue::array_from(row.iter().map(cell_value)))
        .collect::<Vec<_>>();
    object(vec![
        ("type", JsonValue::string("table")),
        ("id", JsonValue::string(table.id.clone())),
        ("title", JsonValue::string(table.title.clone())),
        ("columns", JsonValue::Array(columns)),
        ("rows", JsonValue::Array(rows)),
        (
            "notes",
            JsonValue::array_from(
                table
                    .notes
                    .iter()
                    .map(|note| JsonValue::string(note.clone())),
            ),
        ),
    ])
}

fn chart_value(chart: &stat_engine::ChartBlock) -> JsonValue {
    let series = chart
        .series
        .iter()
        .map(|series| {
            object(vec![
                ("name", JsonValue::string(series.name.clone())),
                ("kind", JsonValue::string(series.kind.clone())),
                (
                    "x",
                    JsonValue::array_from(series.x.iter().copied().map(number_json)),
                ),
                (
                    "y",
                    JsonValue::array_from(series.y.iter().copied().map(number_json)),
                ),
                (
                    "lo",
                    JsonValue::array_from(series.lo.iter().copied().map(number_json)),
                ),
                (
                    "hi",
                    JsonValue::array_from(series.hi.iter().copied().map(number_json)),
                ),
            ])
        })
        .collect::<Vec<_>>();
    object(vec![
        ("type", JsonValue::string("chart")),
        ("id", JsonValue::string(chart.id.clone())),
        ("chart_kind", JsonValue::string(chart.chart_kind.clone())),
        ("title", JsonValue::string(chart.title.clone())),
        (
            "x_axis",
            object(vec![(
                "label",
                JsonValue::string(chart.x_axis.label.clone()),
            )]),
        ),
        (
            "y_axis",
            object(vec![(
                "label",
                JsonValue::string(chart.y_axis.label.clone()),
            )]),
        ),
        ("series", JsonValue::Array(series)),
        (
            "annotations",
            JsonValue::array_from(
                chart
                    .annotations
                    .iter()
                    .map(|annotation| JsonValue::string(annotation.clone())),
            ),
        ),
    ])
}

fn summary_value(summary: &stat_engine::DescriptiveSummary) -> JsonValue {
    object(vec![
        ("n", JsonValue::number_usize(summary.n)),
        ("missing", JsonValue::number_usize(summary.missing)),
        ("mean", number_json(summary.mean)),
        ("sample_std_dev", option_number_json(summary.sample_std_dev)),
        (
            "standard_error_mean",
            option_number_json(summary.standard_error_mean),
        ),
        ("min", number_json(summary.min)),
        ("q1", number_json(summary.q1)),
        ("median", number_json(summary.median)),
        ("q3", number_json(summary.q3)),
        ("max", number_json(summary.max)),
        ("iqr", number_json(summary.iqr)),
    ])
}

fn sparkline_bins(column: &Column, row_count: usize) -> Vec<usize> {
    let mut values = Vec::new();
    if values.try_reserve_exact(row_count).is_err() {
        return Vec::new();
    }
    for row in 0..row_count {
        if let Some(value) = numeric_column_value(column, row) {
            values.push(value);
        }
    }
    let mut bins = vec![0usize; 8];
    if values.is_empty() {
        return bins;
    }
    let min = values.iter().copied().fold(f64::INFINITY, f64::min);
    let max = values.iter().copied().fold(f64::NEG_INFINITY, f64::max);
    if min == max {
        bins[3] = values.len();
        return bins;
    }
    let span = max - min;
    let scale = max.abs().max(min.abs());
    let scaled_min = if span.is_finite() { min } else { min / scale };
    let scaled_max = if span.is_finite() { max } else { max / scale };
    let denominator = if span.is_finite() {
        span
    } else {
        scaled_max - scaled_min
    };
    if denominator <= 0.0 || !denominator.is_finite() {
        bins[3] = values.len();
        return bins;
    }
    for value in values {
        let numerator = if span.is_finite() {
            value - min
        } else {
            value / scale - scaled_min
        };
        let position = (numerator / denominator * 7.0).floor();
        let index = if position.is_finite() {
            (position as isize).clamp(0, 7) as usize
        } else {
            3
        };
        bins[index] += 1;
    }
    bins
}

fn numeric_column_value(column: &Column, row: usize) -> Option<f64> {
    match column.data() {
        ColumnData::F64(values) => values
            .get(row)
            .copied()
            .flatten()
            .filter(|value| !column.user_missing().contains(&Value::F64(*value))),
        ColumnData::I64(values) => values
            .get(row)
            .copied()
            .flatten()
            .filter(|value| !column.user_missing().contains(&Value::I64(*value)))
            .map(|value| value as f64),
        _ => None,
    }
}

fn value_key(value: &Value) -> String {
    match value {
        Value::F64(value) if *value == 0.0 => "f64:0".to_owned(),
        Value::F64(value) => format!("f64:{:016x}", value.to_bits()),
        Value::I64(value) => format!("i64:{value}"),
        Value::Str(value) => format!("str:{value}"),
        Value::Bool(value) => format!("bool:{value}"),
        Value::Date(value) => format!("date:{value}"),
        Value::DateTime(value) => format!("datetime:{value}"),
    }
}

fn value_json(value: &Value) -> JsonValue {
    match value {
        Value::F64(value) => number_json(*value),
        Value::I64(value) => JsonValue::number_i64(*value),
        Value::Str(value) => JsonValue::string(value.clone()),
        Value::Bool(value) => JsonValue::Boolean(*value),
        Value::Date(value) => JsonValue::Number(value.to_string()),
        Value::DateTime(value) => JsonValue::number_i64(*value),
    }
}

fn cell_value(value: &TableCell) -> JsonValue {
    match value {
        TableCell::Number(value) => option_number_json(*value),
        TableCell::Integer(value) => JsonValue::number_usize(*value),
        TableCell::Text(value) => JsonValue::string(value.clone()),
    }
}

fn option_value(value: &MethodOptionValue) -> JsonValue {
    match value {
        MethodOptionValue::Boolean(value) => JsonValue::Boolean(*value),
        MethodOptionValue::Integer(value) => JsonValue::number_i64(*value),
        MethodOptionValue::Number(value) => number_json(*value),
        MethodOptionValue::String(value) => JsonValue::string(value.clone()),
    }
}

fn number_json(value: f64) -> JsonValue {
    JsonValue::number_f64(value).unwrap_or(JsonValue::Null)
}

fn option_number_json(value: Option<f64>) -> JsonValue {
    value.map(number_json).unwrap_or(JsonValue::Null)
}

fn optional_string(value: Option<&str>) -> JsonValue {
    value.map(JsonValue::string).unwrap_or(JsonValue::Null)
}

fn measure_name(measure: Measure) -> &'static str {
    match measure {
        Measure::Nominal => "nominal",
        Measure::Ordinal => "ordinal",
        Measure::Scale => "scale",
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum IssueSeverity {
    Error,
    Warning,
}

impl IssueSeverity {
    fn as_str(self) -> &'static str {
        match self {
            Self::Error => "error",
            Self::Warning => "warning",
        }
    }
}

/// A repair the client can apply before running the method (Charter A.7.5).
///
/// Only repairs that are decidable from the stored dataset are emitted: a
/// measurement-level correction, dummy recoding of a categorical column, the
/// removal of a column without variation, and the removal of rows with missing
/// values. Suggestions that would need estimator-specific knowledge (ridge,
/// log transforms, differencing) are deliberately not invented here.
struct FixAction {
    action_id: &'static str,
    label_id: &'static str,
    label_en: &'static str,
    payload: JsonValue,
}

impl FixAction {
    fn to_value(&self) -> JsonValue {
        object(vec![
            ("action_id", JsonValue::string(self.action_id)),
            ("label_id", JsonValue::string(self.label_id)),
            ("label_en", JsonValue::string(self.label_en)),
            ("payload", self.payload.clone()),
        ])
    }
}

struct ValidationIssue {
    severity: IssueSeverity,
    code: String,
    message_id: String,
    message_en: String,
    slot: Option<String>,
    column: Option<String>,
    fix: Option<FixAction>,
}

impl ValidationIssue {
    fn error(
        code: &str,
        message_id: &str,
        message_en: &str,
        slot: Option<String>,
        column: Option<String>,
    ) -> Self {
        Self {
            severity: IssueSeverity::Error,
            code: code.to_owned(),
            message_id: message_id.to_owned(),
            message_en: message_en.to_owned(),
            slot,
            column,
            fix: None,
        }
    }

    fn warning(
        code: &str,
        message_id: &str,
        message_en: &str,
        slot: Option<String>,
        column: Option<String>,
        fix: FixAction,
    ) -> Self {
        Self {
            severity: IssueSeverity::Warning,
            code: code.to_owned(),
            message_id: message_id.to_owned(),
            message_en: message_en.to_owned(),
            slot,
            column,
            fix: Some(fix),
        }
    }

    fn with_fix(mut self, fix: FixAction) -> Self {
        self.fix = Some(fix);
        self
    }

    fn to_value(&self) -> JsonValue {
        object(vec![
            ("severity", JsonValue::string(self.severity.as_str())),
            ("slot", optional_string(self.slot.as_deref())),
            ("column", optional_string(self.column.as_deref())),
            ("code", JsonValue::string(self.code.clone())),
            ("message_id", JsonValue::string(self.message_id.clone())),
            ("message_en", JsonValue::string(self.message_en.clone())),
            (
                "fix",
                self.fix
                    .as_ref()
                    .map(FixAction::to_value)
                    .unwrap_or(JsonValue::Null),
            ),
        ])
    }
}

/// `ok` reflects error-severity issues only; warnings and infos leave the
/// request runnable while telling the client what will be lost (Charter A.7.5).
fn validation_response(issues: Vec<ValidationIssue>) -> String {
    let ok = !issues
        .iter()
        .any(|issue| issue.severity == IssueSeverity::Error);
    let values = issues
        .iter()
        .map(ValidationIssue::to_value)
        .collect::<Vec<_>>();
    object(vec![
        ("ok", JsonValue::Boolean(ok)),
        ("issues", JsonValue::Array(values)),
    ])
    .to_json()
}

fn change_measure_fix(column: &Column) -> FixAction {
    FixAction {
        action_id: "change_measure",
        label_id: "Ubah tingkat pengukuran variabel",
        label_en: "Change the measurement level of the variable",
        payload: object(vec![
            ("column", JsonValue::string(column.name())),
            (
                "current_measure",
                JsonValue::string(measure_name(column.measure())),
            ),
            (
                "suggested_measure",
                JsonValue::string(measure_name(Measure::Scale)),
            ),
        ]),
    }
}

/// Numeric slots reject text identifiers; the compatible repair is dummy
/// recoding rather than relabelling a column whose measure cannot match.
fn incompatible_column_fix(column: &Column) -> FixAction {
    match column.data_type() {
        DataType::F64 | DataType::I64 => change_measure_fix(column),
        _ => FixAction {
            action_id: "make_dummies",
            label_id: "Buat variabel dummy dari kategori",
            label_en: "Create dummy variables from the categories",
            payload: object(vec![("column", JsonValue::string(column.name()))]),
        },
    }
}

#[derive(Clone, Copy)]
struct CellSummary {
    rows: usize,
    missing: usize,
    varies: bool,
}

/// Counts system- and user-missing cells and whether anything varies. A column
/// whose remaining values are all equal would make a variance-based estimate
/// undefined, so the guard reports it instead of letting the estimator fail.
fn summarize_cells<T: PartialEq>(
    values: &[Option<T>],
    user_missing: &[Value],
    to_value: impl Fn(&T) -> Value,
) -> CellSummary {
    let mut missing = 0usize;
    let mut reference: Option<&T> = None;
    let mut varies = false;
    for value in values {
        match value {
            None => missing += 1,
            Some(inner) => {
                if user_missing.contains(&to_value(inner)) {
                    missing += 1;
                } else if let Some(first) = reference {
                    if first != inner {
                        varies = true;
                    }
                } else {
                    reference = Some(inner);
                }
            }
        }
    }
    CellSummary {
        rows: values.len(),
        missing,
        varies,
    }
}

fn column_cell_summary(column: &Column) -> CellSummary {
    let user_missing = column.user_missing();
    match column.data() {
        ColumnData::F64(values) => {
            summarize_cells(values, user_missing, |value| Value::F64(*value))
        }
        ColumnData::I64(values) => {
            summarize_cells(values, user_missing, |value| Value::I64(*value))
        }
        ColumnData::Str(values) => {
            summarize_cells(values, user_missing, |value| Value::Str(value.clone()))
        }
        ColumnData::Bool(values) => {
            summarize_cells(values, user_missing, |value| Value::Bool(*value))
        }
        ColumnData::Date(values) => {
            summarize_cells(values, user_missing, |value| Value::Date(*value))
        }
        ColumnData::DateTime(values) => {
            summarize_cells(values, user_missing, |value| Value::DateTime(*value))
        }
    }
}

fn drop_missing_rows_fix(column: &Column, missing: usize) -> FixAction {
    FixAction {
        action_id: "drop_missing_rows",
        label_id: "Hapus baris dengan nilai hilang",
        label_en: "Drop rows with missing values",
        payload: object(vec![
            ("column", JsonValue::string(column.name())),
            ("missing_count", JsonValue::number_u64(missing as u64)),
        ]),
    }
}

fn drop_zero_variance_fix(column: &Column) -> FixAction {
    FixAction {
        action_id: "drop_zero_variance_column",
        label_id: "Hapus variabel tanpa variasi",
        label_en: "Remove the variable that does not vary",
        payload: object(vec![("column", JsonValue::string(column.name()))]),
    }
}

/// Data-quality diagnostics for one selected column. An entirely missing
/// column is an error because no estimate can use it; partial missingness and
/// zero variation are warnings with an actionable repair.
fn collect_column_diagnostics(slot: &str, column: &Column, issues: &mut Vec<ValidationIssue>) {
    let summary = column_cell_summary(column);
    if summary.rows == 0 {
        return;
    }
    if summary.missing == summary.rows {
        issues.push(ValidationIssue::error(
            "E_NOT_ENOUGH_OBS",
            "Seluruh nilai variabel hilang sehingga tidak ada observasi yang dapat dipakai.",
            "Every value of the selected variable is missing, so no observation can be used.",
            Some(slot.to_owned()),
            Some(column.name().to_owned()),
        ));
        return;
    }
    if summary.missing > 0 {
        issues.push(ValidationIssue::warning(
            "E_NOT_ENOUGH_OBS",
            "Variabel memiliki nilai hilang sehingga observasi yang dipakai berkurang.",
            "The selected variable has missing values, so fewer observations are used.",
            Some(slot.to_owned()),
            Some(column.name().to_owned()),
            drop_missing_rows_fix(column, summary.missing),
        ));
    }
    if !summary.varies {
        issues.push(ValidationIssue::warning(
            "E_ZERO_VARIANCE",
            "Variabel tidak memiliki variasi antar-observasi.",
            "The selected variable does not vary across observations.",
            Some(slot.to_owned()),
            Some(column.name().to_owned()),
            drop_zero_variance_fix(column),
        ));
    }
}

#[derive(Debug)]
struct ValidationFailure {
    message_id: &'static str,
    message_en: &'static str,
    slot: Option<String>,
    column: Option<String>,
}

fn role_validation_failure(
    message_id: &'static str,
    message_en: &'static str,
    slot: Option<String>,
    column: Option<String>,
) -> ValidationFailure {
    ValidationFailure {
        message_id,
        message_en,
        slot,
        column,
    }
}

fn collect_role_issues(
    descriptor: &MethodDescriptor,
    request: &MethodRequest,
    dataset: &Dataset,
) -> Vec<ValidationIssue> {
    let mut issues = Vec::new();
    for role in request.roles.keys() {
        if !descriptor.slots.iter().any(|slot| &slot.key == role) {
            issues.push(ValidationIssue::error(
                "E_INVALID_REQUEST",
                "Slot peran tidak ditentukan untuk metode ini.",
                "The role slot is not defined for this method.",
                Some(role.clone()),
                None,
            ));
        }
    }
    for slot in &descriptor.slots {
        let variables = request.roles.get(&slot.key);
        let count = variables.map_or(0, Vec::len);
        if slot.required && count < slot.min {
            issues.push(ValidationIssue::error(
                "E_INVALID_REQUEST",
                "Peran variabel wajib belum diisi.",
                "A required variable role is missing.",
                Some(slot.key.clone()),
                None,
            ));
        }
        if count > slot.max {
            issues.push(ValidationIssue::error(
                "E_INVALID_REQUEST",
                "Jumlah variabel melebihi batas untuk peran ini.",
                "Too many variables were selected for this role.",
                Some(slot.key.clone()),
                None,
            ));
        }
        if let Some(variables) = variables {
            for name in variables {
                let Some(column) = dataset.column(name) else {
                    issues.push(ValidationIssue::error(
                        "E_INVALID_REQUEST",
                        "Variabel yang dipilih tidak ditemukan.",
                        "A selected variable was not found.",
                        Some(slot.key.clone()),
                        Some(name.clone()),
                    ));
                    continue;
                };
                if !slot.data_types.contains(&column.data_type())
                    || !slot.measures.contains(&column.measure())
                {
                    issues.push(
                        ValidationIssue::error(
                            "E_INVALID_REQUEST",
                            "Tipe atau tingkat pengukuran variabel tidak sesuai.",
                            "The selected variable has an incompatible type or measurement level.",
                            Some(slot.key.clone()),
                            Some(name.clone()),
                        )
                        .with_fix(incompatible_column_fix(column)),
                    );
                }
            }
        }
    }
    for key in request.options.keys() {
        if !descriptor.options.iter().any(|option| &option.key == key) {
            issues.push(ValidationIssue::error(
                "E_INVALID_REQUEST",
                "Opsi tidak dikenal untuk metode ini.",
                "An option is not defined for this method.",
                None,
                None,
            ));
        }
    }
    for option in &descriptor.options {
        if let Some(value) = request.options.get(&option.key) {
            let valid_type = matches!(
                (option.kind, value),
                (MethodOptionKind::Boolean, MethodOptionValue::Boolean(_))
                    | (MethodOptionKind::Integer, MethodOptionValue::Integer(_))
                    | (MethodOptionKind::Float, MethodOptionValue::Number(_))
                    | (MethodOptionKind::String, MethodOptionValue::String(_))
            );
            if !valid_type {
                issues.push(ValidationIssue::error(
                    "E_INVALID_REQUEST",
                    "Tipe nilai opsi tidak sesuai.",
                    "An option value has the wrong type.",
                    None,
                    None,
                ));
            }
            if matches!(value, MethodOptionValue::Number(number) if !number.is_finite()) {
                issues.push(ValidationIssue::error(
                    "E_INVALID_REQUEST",
                    "Nilai numerik opsi harus berhingga.",
                    "An option number must be finite.",
                    None,
                    None,
                ));
            }
        }
    }
    // Data diagnostics only describe a structurally valid request; reporting
    // them alongside structural errors would bury the repair that matters.
    if issues
        .iter()
        .any(|issue| issue.severity == IssueSeverity::Error)
    {
        return issues;
    }
    for slot in &descriptor.slots {
        if let Some(variables) = request.roles.get(&slot.key) {
            for name in variables {
                if let Some(column) = dataset.column(name) {
                    collect_column_diagnostics(&slot.key, column, &mut issues);
                }
            }
        }
    }
    issues
}

fn validate_sem_model_dataset(
    model: &SemModelSpecification,
    dataset: &Dataset,
) -> Result<(), ValidationFailure> {
    for construct in &model.constructs {
        for indicator in &construct.indicators {
            let column = dataset.column(indicator).ok_or_else(|| {
                role_validation_failure(
                    "Variabel indikator tidak ditemukan pada dataset aktif.",
                    "A model indicator was not found in the active dataset.",
                    Some("model.constructs.indicators".to_owned()),
                    Some(indicator.clone()),
                )
            })?;
            if !matches!(column.data_type(), DataType::F64 | DataType::I64)
                || !matches!(column.measure(), Measure::Scale | Measure::Ordinal)
            {
                return Err(role_validation_failure(
                    "Indikator model harus berupa kolom numerik scale atau ordinal.",
                    "A model indicator must be a numeric scale or ordinal column.",
                    Some("model.constructs.indicators".to_owned()),
                    Some(indicator.clone()),
                ));
            }
        }
    }
    Ok(())
}

fn validation_issue(
    code: &str,
    message_id: &str,
    message_en: &str,
    location: Option<(Option<String>, Option<String>)>,
) -> JsonValue {
    let (slot, column) = match location {
        Some((slot, column)) => (slot, column),
        None => (None, None),
    };
    let issues =
        vec![ValidationIssue::error(code, message_id, message_en, slot, column).to_value()];
    object(vec![
        ("ok", JsonValue::Boolean(false)),
        ("issues", JsonValue::Array(issues)),
    ])
}

fn validation_issue_from_error(error: &BridgeError) -> JsonValue {
    let error_value = error.to_value();
    let code = error_value
        .get("code")
        .and_then(JsonValue::as_str)
        .unwrap_or("E_INVALID_REQUEST");
    let message_id = error_value
        .get("message_id")
        .and_then(JsonValue::as_str)
        .unwrap_or("Permintaan tidak valid.");
    let message_en = error_value
        .get("message_en")
        .and_then(JsonValue::as_str)
        .unwrap_or("The request is invalid.");
    validation_issue(code, message_id, message_en, None)
}

fn render_csv(labels: &[String], rows: &[JsonValue]) -> String {
    let mut output = labels
        .iter()
        .map(|label| csv_field(label))
        .collect::<Vec<_>>()
        .join(",");
    output.push('\n');
    for row in rows {
        if let Some(values) = row.as_array() {
            output.push_str(
                &values
                    .iter()
                    .map(json_cell_text)
                    .map(|value| csv_field(&value))
                    .collect::<Vec<_>>()
                    .join(","),
            );
            output.push('\n');
        }
    }
    output
}

fn csv_field(value: &str) -> String {
    if value.contains(',') || value.contains('"') || value.contains('\n') || value.contains('\r') {
        format!("\"{}\"", value.replace('"', "\"\""))
    } else {
        value.to_owned()
    }
}

fn render_html(labels: &[String], rows: &[JsonValue]) -> String {
    let mut output = String::from("<table><thead><tr>");
    for label in labels {
        output.push_str("<th>");
        output.push_str(&html_escape(label));
        output.push_str("</th>");
    }
    output.push_str("</tr></thead><tbody>");
    for row in rows {
        output.push_str("<tr>");
        if let Some(values) = row.as_array() {
            for value in values {
                output.push_str("<td>");
                output.push_str(&html_escape(&json_cell_text(value)));
                output.push_str("</td>");
            }
        }
        output.push_str("</tr>");
    }
    output.push_str("</tbody></table>");
    output
}

fn render_latex(labels: &[String], rows: &[JsonValue], columns: &[JsonValue]) -> String {
    let alignment = columns
        .iter()
        .map(
            |column| match column.get("align").and_then(JsonValue::as_str) {
                Some("right") => 'r',
                Some("center") => 'c',
                _ => 'l',
            },
        )
        .collect::<String>();
    let mut output = format!("\\begin{{tabular}}{{{alignment}}}\n\\toprule\n");
    output.push_str(
        &labels
            .iter()
            .map(|label| latex_escape(label))
            .collect::<Vec<_>>()
            .join(" & "),
    );
    output.push_str(" \\\\");
    output.push('\n');
    output.push_str("\\midrule\n");
    for row in rows {
        if let Some(values) = row.as_array() {
            output.push_str(
                &values
                    .iter()
                    .map(json_cell_text)
                    .map(|value| latex_escape(&value))
                    .collect::<Vec<_>>()
                    .join(" & "),
            );
            output.push_str(" \\\\");
            output.push('\n');
        }
    }
    output.push_str("\\bottomrule\n\\end{tabular}\n");
    output
}

fn json_cell_text(value: &JsonValue) -> String {
    match value {
        JsonValue::Null => String::new(),
        JsonValue::String(value) => value.clone(),
        _ => value.to_json(),
    }
}

fn html_escape(value: &str) -> String {
    value
        .replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
        .replace('"', "&quot;")
        .replace('\'', "&#39;")
}

fn latex_escape(value: &str) -> String {
    let mut escaped = String::new();
    for character in value.chars() {
        match character {
            '\\' => escaped.push_str("\\textbackslash{}"),
            '&' => escaped.push_str("\\&"),
            '%' => escaped.push_str("\\%"),
            '$' => escaped.push_str("\\$"),
            '#' => escaped.push_str("\\#"),
            '_' => escaped.push_str("\\_"),
            '{' => escaped.push_str("\\{"),
            '}' => escaped.push_str("\\}"),
            '~' => escaped.push_str("\\textasciitilde{}"),
            '^' => escaped.push_str("\\textasciicircum{}"),
            character => escaped.push(character),
        }
    }
    escaped
}

fn dataset_not_found_error(dataset_id: &str) -> BridgeError {
    BridgeError::new(
        "E_DATASET_NOT_FOUND",
        "Dataset tidak ditemukan pada sesi ini.",
        "The dataset was not found in this session.",
        dataset_id,
    )
}

fn data_error(error: DataError) -> BridgeError {
    BridgeError::from(error)
}

fn invalid_export_error(technical: &str) -> BridgeError {
    BridgeError::new(
        "E_INVALID_REQUEST",
        "Struktur tabel yang akan diekspor tidak valid.",
        "The table supplied for export is invalid.",
        technical,
    )
}

fn allocation_error() -> BridgeError {
    BridgeError::new(
        "E_INTERNAL",
        "Memori tidak cukup untuk menyiapkan pekerjaan.",
        "There is not enough memory to prepare the job.",
        "allocation failed",
    )
}

fn cancelled_error() -> BridgeError {
    BridgeError::new(
        "E_CANCELLED",
        "Analisis dibatalkan.",
        "The analysis was cancelled.",
        "cooperative cancellation requested",
    )
}

fn parse_dataset_open_options(options_json: &str) -> Result<bool, BridgeError> {
    let options = parse_json(options_json)?;
    let fields = options.as_object().ok_or_else(|| {
        BridgeError::new(
            "E_INVALID_REQUEST",
            "Opsi pembukaan dataset harus berupa objek JSON.",
            "Dataset-open options must be a JSON object.",
            "options_json must be an object",
        )
    })?;
    let mut has_header = true;
    for (key, value) in fields {
        match key.as_str() {
            "has_header" => {
                has_header = value.as_bool().ok_or_else(|| {
                    BridgeError::new(
                        "E_INVALID_REQUEST",
                        "Opsi has_header harus bernilai boolean.",
                        "The has_header option must be a boolean.",
                        "options_json.has_header is not a boolean",
                    )
                })?;
            }
            _ => {
                return Err(BridgeError::new(
                    "E_INVALID_REQUEST",
                    "Opsi pembukaan dataset tidak dikenal.",
                    "A dataset-open option is not recognized.",
                    &format!("unsupported option: {key}"),
                ));
            }
        }
    }
    Ok(has_header)
}

const MAX_COMPUTE_EXPRESSION_BYTES: usize = 4_096;
const MAX_COMPUTE_EXPRESSION_DEPTH: usize = 64;
const MAX_COMPUTE_EXPRESSION_NODES: usize = 256;
const MAX_COMPUTE_ZSCORE_NODES: usize = 8;
const MAX_COMPUTE_LAG_OFFSET: usize = 1_000_000;
const MAX_EXACT_COMPUTE_INTEGER: i64 = 9_007_199_254_740_992;

#[derive(Debug)]
enum NumericExpression {
    Literal(f64),
    Column(usize),
    Unary {
        operator: UnaryNumericOperator,
        expression: Box<NumericExpression>,
    },
    Binary {
        operator: BinaryNumericOperator,
        left: Box<NumericExpression>,
        right: Box<NumericExpression>,
    },
    Function {
        function: NumericFunction,
        argument: Box<NumericExpression>,
        zscore_index: Option<usize>,
    },
}

#[derive(Debug, Clone, Copy)]
enum UnaryNumericOperator {
    Positive,
    Negative,
}

#[derive(Debug, Clone, Copy)]
enum BinaryNumericOperator {
    Add,
    Subtract,
    Multiply,
    Divide,
    Power,
}

#[derive(Debug, Clone, Copy)]
enum NumericFunction {
    Lag(usize),
    Diff,
    ZScore,
    Abs,
    Exp,
    Ln,
    Log10,
    Sqrt,
}

#[derive(Debug, Clone, Copy)]
struct ZScoreStats {
    scale: f64,
    center_scaled: f64,
    mean_offset_scaled: f64,
    sample_sd_offset_scaled: f64,
}

impl NumericExpression {
    fn evaluate(
        &self,
        dataset: &Dataset,
        row: usize,
        zscore_stats: &[Option<ZScoreStats>],
    ) -> Option<f64> {
        match self {
            Self::Literal(value) => Some(*value),
            Self::Column(index) => dataset
                .columns()
                .get(*index)
                .and_then(|column| numeric_column_value(column, row)),
            Self::Unary {
                operator,
                expression,
            } => {
                let value = expression.evaluate(dataset, row, zscore_stats)?;
                finite_compute_result(match operator {
                    UnaryNumericOperator::Positive => value,
                    UnaryNumericOperator::Negative => -value,
                })
            }
            Self::Binary {
                operator,
                left,
                right,
            } => {
                let left = left.evaluate(dataset, row, zscore_stats)?;
                let right = right.evaluate(dataset, row, zscore_stats)?;
                let result = match operator {
                    BinaryNumericOperator::Add => left + right,
                    BinaryNumericOperator::Subtract => left - right,
                    BinaryNumericOperator::Multiply => left * right,
                    BinaryNumericOperator::Divide if right != 0.0 => left / right,
                    BinaryNumericOperator::Divide => return None,
                    BinaryNumericOperator::Power => left.powf(right),
                };
                finite_compute_result(result)
            }
            Self::Function {
                function,
                argument,
                zscore_index,
            } => {
                let value = match function {
                    NumericFunction::Lag(offset) => {
                        argument.evaluate(dataset, row.checked_sub(*offset)?, zscore_stats)?
                    }
                    NumericFunction::Diff => {
                        let previous_row = row.checked_sub(1)?;
                        let current = argument.evaluate(dataset, row, zscore_stats)?;
                        let previous = argument.evaluate(dataset, previous_row, zscore_stats)?;
                        return finite_compute_result(current - previous);
                    }
                    _ => argument.evaluate(dataset, row, zscore_stats)?,
                };
                let result = match function {
                    NumericFunction::Lag(_) | NumericFunction::Diff => value,
                    NumericFunction::ZScore => {
                        let index = (*zscore_index)?;
                        let stats = zscore_stats.get(index)?.as_ref()?;
                        let offset_scaled = value / stats.scale - stats.center_scaled;
                        return finite_compute_result(
                            (offset_scaled - stats.mean_offset_scaled)
                                / stats.sample_sd_offset_scaled,
                        );
                    }
                    NumericFunction::Abs => value.abs(),
                    NumericFunction::Exp => value.exp(),
                    NumericFunction::Ln if value > 0.0 => value.ln(),
                    NumericFunction::Log10 if value > 0.0 => value.log10(),
                    NumericFunction::Sqrt if value >= 0.0 => value.sqrt(),
                    NumericFunction::Ln | NumericFunction::Log10 | NumericFunction::Sqrt => {
                        return None;
                    }
                };
                finite_compute_result(result)
            }
        }
    }

    fn prepare_zscores(
        &self,
        dataset: &Dataset,
        zscore_stats: &mut [Option<ZScoreStats>],
    ) -> Result<(), BridgeError> {
        match self {
            Self::Literal(_) | Self::Column(_) => Ok(()),
            Self::Unary { expression, .. } => expression.prepare_zscores(dataset, zscore_stats),
            Self::Binary { left, right, .. } => {
                left.prepare_zscores(dataset, zscore_stats)?;
                right.prepare_zscores(dataset, zscore_stats)
            }
            Self::Function {
                function,
                argument,
                zscore_index,
            } => {
                argument.prepare_zscores(dataset, zscore_stats)?;
                if matches!(*function, NumericFunction::ZScore) {
                    let index = (*zscore_index).ok_or_else(|| {
                        BridgeError::new(
                            "E_INTERNAL",
                            "Terjadi ketidaksesuaian internal pada compute.",
                            "An internal compute invariant failed.",
                            "zscore function is missing its parser-assigned index",
                        )
                    })?;
                    if index >= zscore_stats.len() {
                        return Err(BridgeError::new(
                            "E_INTERNAL",
                            "Terjadi ketidaksesuaian internal pada compute.",
                            "An internal compute invariant failed.",
                            "zscore parser index exceeds the allocated statistics table",
                        ));
                    }
                    let calculated = calculate_zscore_stats(argument, dataset, zscore_stats);
                    zscore_stats[index] = calculated;
                }
                Ok(())
            }
        }
    }
}

fn calculate_zscore_stats(
    expression: &NumericExpression,
    dataset: &Dataset,
    zscore_stats: &[Option<ZScoreStats>],
) -> Option<ZScoreStats> {
    let mut scale = 0.0_f64;
    let mut valid_count = 0_usize;
    let mut first_value = None;
    for row in 0..dataset.row_count() {
        if let Some(value) = expression
            .evaluate(dataset, row, zscore_stats)
            .filter(|value| value.is_finite())
        {
            if first_value.is_none() {
                first_value = Some(value);
            }
            scale = scale.max(value.abs());
            valid_count = valid_count.checked_add(1)?;
        }
    }
    if valid_count < 2 || scale == 0.0 {
        return None;
    }
    let center_scaled = first_value? / scale;

    // Scale by the largest magnitude to avoid overflow, then center on an
    // observed value so a large common offset does not erase small variation.
    let mut count = 0_usize;
    let mut mean_offset_scaled = 0.0;
    let mut sum_squared_deviations = 0.0;
    for row in 0..dataset.row_count() {
        if let Some(value) = expression
            .evaluate(dataset, row, zscore_stats)
            .filter(|value| value.is_finite())
        {
            let offset_scaled = value / scale - center_scaled;
            count = count.checked_add(1)?;
            let delta = offset_scaled - mean_offset_scaled;
            mean_offset_scaled += delta / count as f64;
            sum_squared_deviations += delta * (offset_scaled - mean_offset_scaled);
        }
    }
    if count != valid_count {
        return None;
    }
    let sample_variance = sum_squared_deviations / (count - 1) as f64;
    if !sample_variance.is_finite() || sample_variance <= 0.0 {
        return None;
    }
    let sample_sd_offset_scaled = sample_variance.sqrt();
    if !sample_sd_offset_scaled.is_finite() || sample_sd_offset_scaled <= 0.0 {
        return None;
    }
    Some(ZScoreStats {
        scale,
        center_scaled,
        mean_offset_scaled,
        sample_sd_offset_scaled,
    })
}

fn finite_compute_result(value: f64) -> Option<f64> {
    value.is_finite().then_some(value)
}

fn parse_compute_operation(
    fields: &BTreeMap<String, JsonValue>,
    dataset: &Dataset,
) -> Result<DatasetOperation, BridgeError> {
    validate_operation_fields(fields, &["op", "new_column", "expression"])?;
    let new_column = required_operation_string(fields, "new_column")?.to_owned();
    if dataset.column(&new_column).is_some() {
        return Err(invalid_dataset_operation_error(&format!(
            "computed column already exists: {new_column}"
        )));
    }
    let source = required_operation_string(fields, "expression")?;
    let mut parser = NumericExpressionParser::new(source, dataset);
    let expression = parser.parse()?;
    let mut zscore_stats = Vec::new();
    zscore_stats
        .try_reserve_exact(parser.zscore_count)
        .map_err(|_| allocation_error())?;
    zscore_stats.resize(parser.zscore_count, None);
    expression.prepare_zscores(dataset, &mut zscore_stats)?;
    let mut values = Vec::new();
    values
        .try_reserve_exact(dataset.row_count())
        .map_err(|_| allocation_error())?;
    for row in 0..dataset.row_count() {
        values.push(expression.evaluate(dataset, row, &zscore_stats));
    }
    let column = Column::new(new_column, ColumnData::F64(values)).map_err(BridgeError::from)?;
    Ok(DatasetOperation::AddColumn { column })
}

const MAX_RECODE_RULES: usize = 256;
const MAX_DUMMY_LEVELS: usize = 256;
const MAX_DUMMY_OUTPUT_COLUMNS: usize = 256;

fn parse_make_dummies_operation(
    fields: &BTreeMap<String, JsonValue>,
    dataset: &Dataset,
) -> Result<DatasetOperation, BridgeError> {
    validate_operation_fields(
        fields,
        &["op", "column", "prefix", "drop_first", "include_missing"],
    )?;
    let source_name = required_operation_string(fields, "column")?;
    let source = dataset
        .column(source_name)
        .ok_or_else(|| BridgeError::from(DataError::UnknownColumnName(source_name.to_owned())))?;
    let prefix = match fields.get("prefix") {
        Some(JsonValue::String(prefix)) => prefix.as_str(),
        Some(_) => {
            return Err(invalid_dataset_operation_error(
                "prefix must be a string when present",
            ));
        }
        None => source_name,
    };
    if prefix.trim().is_empty() {
        return Err(invalid_dataset_operation_error("prefix must not be blank"));
    }
    let drop_first = match fields.get("drop_first") {
        Some(value) => value
            .as_bool()
            .ok_or_else(|| invalid_dataset_operation_error("drop_first must be a boolean"))?,
        None => false,
    };
    let include_missing = match fields.get("include_missing") {
        Some(value) => value
            .as_bool()
            .ok_or_else(|| invalid_dataset_operation_error("include_missing must be a boolean"))?,
        None => false,
    };

    let mut categories = Vec::new();
    categories
        .try_reserve(MAX_DUMMY_LEVELS)
        .map_err(|_| allocation_error())?;
    let mut category_positions = HashMap::new();
    category_positions
        .try_reserve(MAX_DUMMY_LEVELS)
        .map_err(|_| allocation_error())?;
    let mut row_levels = Vec::new();
    row_levels
        .try_reserve_exact(dataset.row_count())
        .map_err(|_| allocation_error())?;
    for row in 0..dataset.row_count() {
        let Some(value) = dataset.value(source_name, row) else {
            row_levels.push(None);
            continue;
        };
        if source.user_missing().contains(&value) {
            row_levels.push(None);
            continue;
        }
        let value = match value {
            Value::F64(number) => {
                let normalized = if number == 0.0 { 0.0 } else { number };
                Value::F64(normalized)
            }
            value => value,
        };
        let key = value_key(&value);
        let level = match category_positions.get(&key).copied() {
            Some(level) => level,
            None => {
                if categories.len() == MAX_DUMMY_LEVELS {
                    return Err(invalid_dataset_operation_error(&format!(
                        "make_dummies supports at most {MAX_DUMMY_LEVELS} observed levels"
                    )));
                }
                let level = categories.len();
                categories.push(value);
                category_positions.insert(key, level);
                level
            }
        };
        row_levels.push(Some(level));
    }

    let mut indexed_categories = Vec::new();
    indexed_categories
        .try_reserve_exact(categories.len())
        .map_err(|_| allocation_error())?;
    indexed_categories.extend(categories.into_iter().enumerate());
    indexed_categories.sort_unstable_by(|(_, left), (_, right)| compare_dummy_values(left, right));

    let mut old_to_sorted = Vec::new();
    old_to_sorted
        .try_reserve_exact(indexed_categories.len())
        .map_err(|_| allocation_error())?;
    old_to_sorted.resize(indexed_categories.len(), 0);
    let mut sorted_categories = Vec::new();
    sorted_categories
        .try_reserve_exact(indexed_categories.len())
        .map_err(|_| allocation_error())?;
    for (sorted_index, (original_index, value)) in indexed_categories.into_iter().enumerate() {
        old_to_sorted[original_index] = sorted_index;
        sorted_categories.push(value);
    }
    for level in row_levels.iter_mut().flatten() {
        *level = old_to_sorted[*level];
    }

    let dropped_reference = if drop_first && !sorted_categories.is_empty() {
        1
    } else {
        0
    };
    let output_level_count = sorted_categories.len() - dropped_reference;
    let output_count = output_level_count
        .checked_add(if include_missing { 1 } else { 0 })
        .ok_or_else(|| invalid_dataset_operation_error("dummy output count overflowed"))?;
    if output_count == 0 {
        return Err(invalid_dataset_operation_error(
            "make_dummies would not create any output columns",
        ));
    }
    if output_count > MAX_DUMMY_OUTPUT_COLUMNS {
        return Err(invalid_dataset_operation_error(&format!(
            "make_dummies supports at most {MAX_DUMMY_OUTPUT_COLUMNS} output columns"
        )));
    }

    let mut columns = Vec::new();
    columns
        .try_reserve_exact(output_count)
        .map_err(|_| allocation_error())?;
    for (level_index, category) in sorted_categories.iter().enumerate() {
        if drop_first && level_index == 0 {
            continue;
        }
        let mut values = Vec::new();
        values
            .try_reserve_exact(dataset.row_count())
            .map_err(|_| allocation_error())?;
        for row_level in &row_levels {
            values.push(Some(*row_level == Some(level_index)));
        }
        let column_name = format!("{prefix}_level_{}", level_index + 1);
        let label = format!("{source_name} = {category:?}");
        columns.push(
            Column::new(column_name, ColumnData::Bool(values))
                .map_err(BridgeError::from)?
                .with_label(label),
        );
    }
    if include_missing {
        let mut values = Vec::new();
        values
            .try_reserve_exact(dataset.row_count())
            .map_err(|_| allocation_error())?;
        values.extend(row_levels.iter().map(|level| Some(level.is_none())));
        columns.push(
            Column::new(format!("{prefix}_missing"), ColumnData::Bool(values))
                .map_err(BridgeError::from)?
                .with_label(format!("{source_name} = missing")),
        );
    }
    Ok(DatasetOperation::AddColumns { columns })
}

fn parse_split_operation(
    fields: &BTreeMap<String, JsonValue>,
    dataset: &Dataset,
) -> Result<DatasetOperation, BridgeError> {
    validate_operation_fields(fields, &["op", "columns"])?;
    let raw_columns = fields
        .get("columns")
        .and_then(JsonValue::as_array)
        .ok_or_else(|| invalid_dataset_operation_error("columns must be an array of names"))?;
    if raw_columns.len() > MAX_SPLIT_COLUMNS {
        return Err(invalid_dataset_operation_error(&format!(
            "split supports at most {MAX_SPLIT_COLUMNS} columns"
        )));
    }
    let mut columns = Vec::new();
    columns
        .try_reserve_exact(raw_columns.len())
        .map_err(|_| allocation_error())?;
    let mut seen = HashSet::new();
    seen.try_reserve(raw_columns.len())
        .map_err(|_| allocation_error())?;
    for value in raw_columns {
        let name = value.as_str().ok_or_else(|| {
            invalid_dataset_operation_error("every split column must be a string")
        })?;
        if name.trim().is_empty() {
            return Err(invalid_dataset_operation_error(
                "split column names must not be blank",
            ));
        }
        if dataset.column(name).is_none() {
            return Err(BridgeError::from(DataError::UnknownColumnName(
                name.to_owned(),
            )));
        }
        if !seen.insert(name.to_owned()) {
            return Err(invalid_dataset_operation_error(&format!(
                "split column is listed more than once: {name}"
            )));
        }
        columns.push(name.to_owned());
    }
    Ok(DatasetOperation::SetSplitColumns { columns })
}

fn parse_weight_operation(
    fields: &BTreeMap<String, JsonValue>,
) -> Result<DatasetOperation, BridgeError> {
    validate_operation_fields(fields, &["op", "column"])?;
    let column = match fields.get("column") {
        Some(JsonValue::Null) => None,
        Some(JsonValue::String(name)) if !name.trim().is_empty() => Some(name.clone()),
        Some(JsonValue::String(_)) => {
            return Err(invalid_dataset_operation_error(
                "weight column name must not be blank",
            ));
        }
        Some(_) => {
            return Err(invalid_dataset_operation_error(
                "column must be an existing numeric name or null",
            ));
        }
        None => {
            return Err(invalid_dataset_operation_error(
                "column is a required field; use null to clear weights",
            ));
        }
    };
    Ok(DatasetOperation::SetWeightColumn { column })
}

fn compare_dummy_values(left: &Value, right: &Value) -> std::cmp::Ordering {
    use std::cmp::Ordering;

    match (left, right) {
        (Value::F64(left), Value::F64(right)) => left.total_cmp(right),
        (Value::I64(left), Value::I64(right)) => left.cmp(right),
        (Value::Str(left), Value::Str(right)) => left.cmp(right),
        (Value::Bool(left), Value::Bool(right)) => left.cmp(right),
        (Value::Date(left), Value::Date(right)) => left.cmp(right),
        (Value::DateTime(left), Value::DateTime(right)) => left.cmp(right),
        _ => Ordering::Equal,
    }
}

fn parse_sort_by_operation(
    fields: &BTreeMap<String, JsonValue>,
    dataset: &Dataset,
) -> Result<DatasetOperation, BridgeError> {
    validate_operation_fields(fields, &["op", "keys"])?;
    let raw_keys = fields
        .get("keys")
        .and_then(JsonValue::as_array)
        .ok_or_else(|| invalid_dataset_operation_error("keys must be an array of sort keys"))?;
    if !(2..=MAX_SORT_KEYS).contains(&raw_keys.len()) {
        return Err(invalid_dataset_operation_error(&format!(
            "sort_by accepts 2 through {MAX_SORT_KEYS} keys"
        )));
    }
    let mut keys = Vec::new();
    keys.try_reserve_exact(raw_keys.len())
        .map_err(|_| allocation_error())?;
    let mut seen = HashSet::new();
    seen.try_reserve(raw_keys.len())
        .map_err(|_| allocation_error())?;
    for raw_key in raw_keys {
        let key = raw_key
            .as_object()
            .ok_or_else(|| invalid_dataset_operation_error("each sort key must be an object"))?;
        validate_operation_fields(key, &["column", "direction"])?;
        let column = required_operation_string(key, "column")?;
        if column.trim().is_empty() {
            return Err(invalid_dataset_operation_error(
                "sort key column names must not be blank",
            ));
        }
        if dataset.column(column).is_none() {
            return Err(BridgeError::from(DataError::UnknownColumnName(
                column.to_owned(),
            )));
        }
        if !seen.insert(column) {
            return Err(invalid_dataset_operation_error(&format!(
                "sort column is listed more than once: {column}"
            )));
        }
        let descending = match required_operation_string(key, "direction")? {
            "asc" => false,
            "desc" => true,
            other => {
                return Err(invalid_dataset_operation_error(&format!(
                    "unknown sort direction: {other}"
                )));
            }
        };
        keys.push(SortKey {
            column: column.to_owned(),
            descending,
        });
    }
    Ok(DatasetOperation::SortRowsBy { keys })
}

fn parse_filter_comparison(value: &str) -> Result<FilterComparison, BridgeError> {
    match value {
        "eq" => Ok(FilterComparison::Equal),
        "ne" => Ok(FilterComparison::NotEqual),
        "lt" => Ok(FilterComparison::Less),
        "lte" => Ok(FilterComparison::LessOrEqual),
        "gt" => Ok(FilterComparison::Greater),
        "gte" => Ok(FilterComparison::GreaterOrEqual),
        "is_missing" => Ok(FilterComparison::IsMissing),
        "is_not_missing" => Ok(FilterComparison::IsNotMissing),
        other => Err(invalid_dataset_operation_error(&format!(
            "unknown filter comparison: {other}"
        ))),
    }
}

fn parse_filter_operation(
    fields: &BTreeMap<String, JsonValue>,
    dataset: &Dataset,
) -> Result<DatasetOperation, BridgeError> {
    if fields.contains_key("clear") {
        validate_operation_fields(fields, &["op", "clear"])?;
        if fields.get("clear").and_then(JsonValue::as_bool) != Some(true) {
            return Err(invalid_dataset_operation_error(
                "clear must be true when present",
            ));
        }
        return Ok(DatasetOperation::ClearFilter);
    }

    validate_operation_fields(fields, &["op", "column", "comparison", "value"])?;
    let column = required_operation_string(fields, "column")?.to_owned();
    let comparison = parse_filter_comparison(required_operation_string(fields, "comparison")?)?;
    let data_type = dataset_column_type(dataset, &column)?;
    let value = if matches!(
        comparison,
        FilterComparison::IsMissing | FilterComparison::IsNotMissing
    ) {
        if fields.contains_key("value") {
            return Err(invalid_dataset_operation_error(
                "missingness comparisons do not accept a value",
            ));
        }
        None
    } else {
        let raw_value = fields
            .get("value")
            .ok_or_else(|| invalid_dataset_operation_error("comparison requires a typed value"))?;
        Some(
            parse_typed_operation_value(raw_value, data_type, false)?.ok_or_else(|| {
                invalid_dataset_operation_error("comparison value must not be null")
            })?,
        )
    };
    Ok(DatasetOperation::SetFilter {
        column,
        comparison,
        value,
    })
}

fn parse_filter_group_operation(
    fields: &BTreeMap<String, JsonValue>,
    dataset: &Dataset,
) -> Result<DatasetOperation, BridgeError> {
    validate_operation_fields(fields, &["op", "logic", "conditions"])?;
    let logic = match required_operation_string(fields, "logic")? {
        "and" => FilterLogic::And,
        "or" => FilterLogic::Or,
        other => {
            return Err(invalid_dataset_operation_error(&format!(
                "unknown filter-group logic: {other}"
            )));
        }
    };
    let raw_conditions = fields
        .get("conditions")
        .and_then(JsonValue::as_array)
        .ok_or_else(|| invalid_dataset_operation_error("conditions must be an array"))?;
    if !(2..=MAX_FILTER_PREDICATES).contains(&raw_conditions.len()) {
        return Err(invalid_dataset_operation_error(&format!(
            "filter_group accepts 2 through {MAX_FILTER_PREDICATES} conditions"
        )));
    }
    let mut predicates = Vec::new();
    predicates
        .try_reserve_exact(raw_conditions.len())
        .map_err(|_| allocation_error())?;
    for raw_condition in raw_conditions {
        let condition = raw_condition.as_object().ok_or_else(|| {
            invalid_dataset_operation_error("each filter-group condition must be an object")
        })?;
        validate_operation_fields(condition, &["column", "comparison", "value"])?;
        let column = required_operation_string(condition, "column")?.to_owned();
        if column.trim().is_empty() {
            return Err(invalid_dataset_operation_error(
                "filter-group column names must not be blank",
            ));
        }
        let data_type = dataset_column_type(dataset, &column)?;
        let comparison =
            parse_filter_comparison(required_operation_string(condition, "comparison")?)?;
        let value = if matches!(
            comparison,
            FilterComparison::IsMissing | FilterComparison::IsNotMissing
        ) {
            if condition.contains_key("value") {
                return Err(invalid_dataset_operation_error(
                    "missingness comparisons do not accept a value",
                ));
            }
            None
        } else {
            let raw_value = condition.get("value").ok_or_else(|| {
                invalid_dataset_operation_error("comparison requires a typed value")
            })?;
            Some(
                parse_typed_operation_value(raw_value, data_type, false)?.ok_or_else(|| {
                    invalid_dataset_operation_error("comparison value must not be null")
                })?,
            )
        };
        predicates.push(FilterPredicate {
            column,
            comparison,
            value,
        });
    }
    Ok(DatasetOperation::SetFilterGroup { logic, predicates })
}

fn parse_recode_operation(
    fields: &BTreeMap<String, JsonValue>,
    dataset: &Dataset,
) -> Result<DatasetOperation, BridgeError> {
    validate_operation_fields(
        fields,
        &[
            "op",
            "column",
            "new_column",
            "target_type",
            "rules",
            "otherwise",
        ],
    )?;
    let source_name = required_operation_string(fields, "column")?;
    let source_column = dataset
        .column(source_name)
        .ok_or_else(|| BridgeError::from(DataError::UnknownColumnName(source_name.to_owned())))?;
    let source_type = source_column.data_type();
    let new_column = required_operation_string(fields, "new_column")?.to_owned();
    if new_column.trim().is_empty() {
        return Err(invalid_dataset_operation_error(
            "new_column must not be blank",
        ));
    }
    if dataset.column(&new_column).is_some() {
        return Err(invalid_dataset_operation_error(&format!(
            "recoded column already exists: {new_column}"
        )));
    }
    let target_type = parse_recode_data_type(required_operation_string(fields, "target_type")?)?;
    let otherwise_keep = match required_operation_string(fields, "otherwise")? {
        "missing" => false,
        "keep" => true,
        other => {
            return Err(invalid_dataset_operation_error(&format!(
                "unknown recode fallback: {other}"
            )));
        }
    };
    if otherwise_keep && source_type != target_type {
        return Err(invalid_dataset_operation_error(
            "otherwise=keep requires target_type to match the source column type",
        ));
    }

    let raw_rules = fields
        .get("rules")
        .and_then(JsonValue::as_array)
        .ok_or_else(|| invalid_dataset_operation_error("rules must be an array"))?;
    if raw_rules.is_empty() || raw_rules.len() > MAX_RECODE_RULES {
        return Err(invalid_dataset_operation_error(&format!(
            "rules must contain between 1 and {MAX_RECODE_RULES} entries"
        )));
    }
    let mut rules = HashMap::new();
    rules
        .try_reserve(raw_rules.len())
        .map_err(|_| allocation_error())?;
    for raw_rule in raw_rules {
        let rule = raw_rule
            .as_object()
            .ok_or_else(|| invalid_dataset_operation_error("each recode rule must be an object"))?;
        validate_operation_fields(rule, &["from", "to"])?;
        let raw_from = rule
            .get("from")
            .ok_or_else(|| invalid_dataset_operation_error("each rule requires from"))?;
        let from = parse_typed_operation_value(raw_from, source_type, false)?.ok_or_else(|| {
            invalid_dataset_operation_error("a recode rule cannot match system-missing values")
        })?;
        let raw_to = rule.get("to").ok_or_else(|| {
            invalid_dataset_operation_error("each rule requires to; use null for missing")
        })?;
        let to = parse_typed_operation_value(raw_to, target_type, true)?;
        let key = value_key(&from);
        if rules.contains_key(&key) {
            return Err(invalid_dataset_operation_error(
                "recode rules must have unique from values",
            ));
        }
        rules.insert(key, to);
    }

    let mut output = empty_column_data(target_type, dataset.row_count())?;
    for row in 0..dataset.row_count() {
        let recoded = match dataset.value(source_name, row) {
            None => None,
            Some(value) => match rules.get(&value_key(&value)) {
                Some(replacement) => (*replacement).clone(),
                None if otherwise_keep => Some(value),
                None => None,
            },
        };
        push_recode_value(&mut output, recoded)?;
    }

    // An unmapped user-missing code remains missing only when the explicit
    // fallback is `keep`; an explicit rule converts it to its requested value.
    let mut output_user_missing = Vec::new();
    if otherwise_keep {
        output_user_missing
            .try_reserve_exact(source_column.user_missing().len())
            .map_err(|_| allocation_error())?;
        for value in source_column.user_missing() {
            if !rules.contains_key(&value_key(value)) && !output_user_missing.contains(value) {
                output_user_missing.push(value.clone());
            }
        }
    }
    let column = Column::new(new_column, output)
        .map_err(BridgeError::from)?
        .with_user_missing(output_user_missing)
        .map_err(BridgeError::from)?;
    Ok(DatasetOperation::AddColumn { column })
}

fn parse_recode_data_type(name: &str) -> Result<DataType, BridgeError> {
    match name {
        "f64" => Ok(DataType::F64),
        "i64" => Ok(DataType::I64),
        "str" => Ok(DataType::Str),
        "bool" => Ok(DataType::Bool),
        "date" => Ok(DataType::Date),
        "datetime" => Ok(DataType::DateTime),
        other => Err(invalid_dataset_operation_error(&format!(
            "unknown recode target type: {other}"
        ))),
    }
}

fn empty_column_data(data_type: DataType, capacity: usize) -> Result<ColumnData, BridgeError> {
    macro_rules! empty_values {
        ($variant:ident) => {{
            let mut values = Vec::new();
            values
                .try_reserve_exact(capacity)
                .map_err(|_| allocation_error())?;
            ColumnData::$variant(values)
        }};
    }
    Ok(match data_type {
        DataType::F64 => empty_values!(F64),
        DataType::I64 => empty_values!(I64),
        DataType::Str => empty_values!(Str),
        DataType::Bool => empty_values!(Bool),
        DataType::Date => empty_values!(Date),
        DataType::DateTime => empty_values!(DateTime),
    })
}

fn push_recode_value(output: &mut ColumnData, value: Option<Value>) -> Result<(), BridgeError> {
    match (output, value) {
        (ColumnData::F64(values), None) => values.push(None),
        (ColumnData::F64(values), Some(Value::F64(value))) => values.push(Some(value)),
        (ColumnData::I64(values), None) => values.push(None),
        (ColumnData::I64(values), Some(Value::I64(value))) => values.push(Some(value)),
        (ColumnData::Str(values), None) => values.push(None),
        (ColumnData::Str(values), Some(Value::Str(value))) => values.push(Some(value)),
        (ColumnData::Bool(values), None) => values.push(None),
        (ColumnData::Bool(values), Some(Value::Bool(value))) => values.push(Some(value)),
        (ColumnData::Date(values), None) => values.push(None),
        (ColumnData::Date(values), Some(Value::Date(value))) => values.push(Some(value)),
        (ColumnData::DateTime(values), None) => values.push(None),
        (ColumnData::DateTime(values), Some(Value::DateTime(value))) => values.push(Some(value)),
        (output, Some(value)) => {
            return Err(BridgeError::new(
                "E_INTERNAL",
                "Terjadi ketidaksesuaian tipe internal saat recode.",
                "An internal type invariant failed while recoding.",
                &format!("expected {}, got {}", output.data_type(), value.data_type()),
            ));
        }
    }
    Ok(())
}

struct NumericExpressionParser<'a> {
    source: &'a str,
    dataset: &'a Dataset,
    offset: usize,
    node_count: usize,
    zscore_count: usize,
}

impl<'a> NumericExpressionParser<'a> {
    fn new(source: &'a str, dataset: &'a Dataset) -> Self {
        Self {
            source,
            dataset,
            offset: 0,
            node_count: 0,
            zscore_count: 0,
        }
    }

    fn parse(&mut self) -> Result<NumericExpression, BridgeError> {
        if self.source.len() > MAX_COMPUTE_EXPRESSION_BYTES {
            return Err(self.syntax_error("expression exceeds the 4096-byte limit"));
        }
        let expression = self.parse_sum(0)?;
        self.skip_whitespace();
        if self.peek_character().is_some() {
            return Err(self.syntax_error("unexpected trailing input"));
        }
        Ok(expression)
    }

    fn parse_sum(&mut self, depth: usize) -> Result<NumericExpression, BridgeError> {
        let mut expression = self.parse_product(depth)?;
        loop {
            self.skip_whitespace();
            let operator = match self.peek_character() {
                Some('+') => BinaryNumericOperator::Add,
                Some('-') => BinaryNumericOperator::Subtract,
                _ => break,
            };
            self.consume_character();
            let right = self.parse_product(depth)?;
            self.record_node()?;
            expression = NumericExpression::Binary {
                operator,
                left: Box::new(expression),
                right: Box::new(right),
            };
        }
        Ok(expression)
    }

    fn parse_product(&mut self, depth: usize) -> Result<NumericExpression, BridgeError> {
        let mut expression = self.parse_unary(depth)?;
        loop {
            self.skip_whitespace();
            let operator = match self.peek_character() {
                Some('*') => BinaryNumericOperator::Multiply,
                Some('/') => BinaryNumericOperator::Divide,
                _ => break,
            };
            self.consume_character();
            let right = self.parse_unary(depth)?;
            self.record_node()?;
            expression = NumericExpression::Binary {
                operator,
                left: Box::new(expression),
                right: Box::new(right),
            };
        }
        Ok(expression)
    }

    fn parse_unary(&mut self, depth: usize) -> Result<NumericExpression, BridgeError> {
        self.skip_whitespace();
        let operator = match self.peek_character() {
            Some('+') => Some(UnaryNumericOperator::Positive),
            Some('-') => Some(UnaryNumericOperator::Negative),
            _ => None,
        };
        if let Some(operator) = operator {
            self.consume_character();
            let nested_depth = self.next_depth(depth)?;
            let expression = self.parse_unary(nested_depth)?;
            self.record_node()?;
            return Ok(NumericExpression::Unary {
                operator,
                expression: Box::new(expression),
            });
        }
        self.parse_power(depth)
    }

    fn parse_power(&mut self, depth: usize) -> Result<NumericExpression, BridgeError> {
        let expression = self.parse_primary(depth)?;
        self.skip_whitespace();
        if self.peek_character() != Some('^') {
            return Ok(expression);
        }
        self.consume_character();
        let nested_depth = self.next_depth(depth)?;
        let right = self.parse_unary(nested_depth)?;
        self.record_node()?;
        Ok(NumericExpression::Binary {
            operator: BinaryNumericOperator::Power,
            left: Box::new(expression),
            right: Box::new(right),
        })
    }

    fn parse_primary(&mut self, depth: usize) -> Result<NumericExpression, BridgeError> {
        self.skip_whitespace();
        match self.peek_character() {
            Some('(') => {
                self.consume_character();
                let nested_depth = self.next_depth(depth)?;
                let expression = self.parse_sum(nested_depth)?;
                self.skip_whitespace();
                if self.take_character() != Some(')') {
                    return Err(self.syntax_error("expected ')'"));
                }
                Ok(expression)
            }
            Some('`') => {
                let name = self.parse_quoted_identifier()?;
                self.parse_column(&name)
            }
            Some(character) if character.is_ascii_digit() || character == '.' => {
                self.parse_number()
            }
            Some(character) if character.is_ascii_alphabetic() || character == '_' => {
                let name = self.parse_identifier();
                self.skip_whitespace();
                if self.peek_character() == Some('(') {
                    self.parse_function(&name, depth)
                } else {
                    self.parse_column(&name)
                }
            }
            _ => {
                Err(self
                    .syntax_error("expected a number, numeric column, or parenthesized expression"))
            }
        }
    }

    fn parse_number(&mut self) -> Result<NumericExpression, BridgeError> {
        let start = self.offset;
        let mut has_digit = false;
        while self
            .peek_character()
            .is_some_and(|character| character.is_ascii_digit())
        {
            self.consume_character();
            has_digit = true;
        }
        if self.peek_character() == Some('.') {
            self.consume_character();
            while self
                .peek_character()
                .is_some_and(|character| character.is_ascii_digit())
            {
                self.consume_character();
                has_digit = true;
            }
        }
        if !has_digit {
            return Err(self.syntax_error("a decimal point must be part of a number"));
        }
        if matches!(self.peek_character(), Some('e' | 'E')) {
            self.consume_character();
            if matches!(self.peek_character(), Some('+' | '-')) {
                self.consume_character();
            }
            let exponent_start = self.offset;
            while self
                .peek_character()
                .is_some_and(|character| character.is_ascii_digit())
            {
                self.consume_character();
            }
            if self.offset == exponent_start {
                return Err(self.syntax_error("scientific notation requires exponent digits"));
            }
        }
        let value = self.source[start..self.offset]
            .parse::<f64>()
            .map_err(|_| self.syntax_error("invalid numeric literal"))?;
        if !value.is_finite() {
            return Err(self.syntax_error("numeric literals must be finite"));
        }
        self.record_node()?;
        Ok(NumericExpression::Literal(value))
    }

    fn parse_identifier(&mut self) -> String {
        let start = self.offset;
        while self
            .peek_character()
            .is_some_and(|character| character.is_ascii_alphanumeric() || character == '_')
        {
            self.consume_character();
        }
        self.source[start..self.offset].to_owned()
    }

    fn parse_quoted_identifier(&mut self) -> Result<String, BridgeError> {
        self.consume_character();
        let mut name = String::new();
        loop {
            let character = self
                .take_character()
                .ok_or_else(|| self.syntax_error("unterminated backtick-quoted column name"))?;
            if character == '`' {
                if self.peek_character() == Some('`') {
                    self.consume_character();
                    name.push('`');
                } else {
                    break;
                }
            } else {
                name.push(character);
            }
        }
        if name.trim().is_empty() {
            return Err(self.syntax_error("quoted column name must not be empty"));
        }
        Ok(name)
    }

    fn parse_column(&mut self, name: &str) -> Result<NumericExpression, BridgeError> {
        let column_index = self
            .dataset
            .column_index(name)
            .ok_or_else(|| BridgeError::from(DataError::UnknownColumnName(name.to_owned())))?;
        let index = usize::try_from(column_index).map_err(|_| allocation_error())?;
        let column = self
            .dataset
            .columns()
            .get(index)
            .ok_or_else(|| BridgeError::from(DataError::UnknownColumnName(name.to_owned())))?;
        if !matches!(column.data_type(), DataType::F64 | DataType::I64) {
            return Err(BridgeError::new(
                "E_TYPE_MISMATCH",
                "Ekspresi compute hanya menerima kolom numerik.",
                "Compute expressions accept numeric columns only.",
                &format!("column {name} has type {}", column.data_type()),
            ));
        }
        if let ColumnData::I64(values) = column.data() {
            let has_unrepresentable_integer = values.iter().flatten().any(|value| {
                !column.user_missing().contains(&Value::I64(*value))
                    && !(-MAX_EXACT_COMPUTE_INTEGER..=MAX_EXACT_COMPUTE_INTEGER).contains(value)
            });
            if has_unrepresentable_integer {
                return Err(BridgeError::new(
                    "E_TYPE_MISMATCH",
                    "Nilai integer di luar rentang presisi compute.",
                    "The integer column exceeds compute's exact f64 input range.",
                    &format!(
                        "column {name} has a non-missing value outside ±{MAX_EXACT_COMPUTE_INTEGER}"
                    ),
                ));
            }
        }
        self.record_node()?;
        Ok(NumericExpression::Column(index))
    }

    fn parse_function(
        &mut self,
        name: &str,
        depth: usize,
    ) -> Result<NumericExpression, BridgeError> {
        let function = match name.to_ascii_lowercase().as_str() {
            "lag" => NumericFunction::Lag(1),
            "diff" => NumericFunction::Diff,
            "zscore" => NumericFunction::ZScore,
            "abs" => NumericFunction::Abs,
            "exp" => NumericFunction::Exp,
            "ln" => NumericFunction::Ln,
            "log10" => NumericFunction::Log10,
            "sqrt" => NumericFunction::Sqrt,
            _ => {
                return Err(self.syntax_error(&format!("unsupported function: {name}")));
            }
        };
        self.consume_character();
        let nested_depth = self.next_depth(depth)?;
        let argument = self.parse_sum(nested_depth)?;
        self.skip_whitespace();
        let function =
            if matches!(function, NumericFunction::Lag(_)) && self.peek_character() == Some(',') {
                self.consume_character();
                NumericFunction::Lag(self.parse_lag_offset()?)
            } else {
                function
            };
        self.skip_whitespace();
        if self.take_character() != Some(')') {
            return Err(self.syntax_error("expected ')' after function argument"));
        }
        let zscore_index = if matches!(function, NumericFunction::ZScore) {
            if self.zscore_count >= MAX_COMPUTE_ZSCORE_NODES {
                return Err(self.syntax_error("expression exceeds the 8-zscore-node limit"));
            }
            let index = self.zscore_count;
            self.zscore_count += 1;
            Some(index)
        } else {
            None
        };
        self.record_node()?;
        Ok(NumericExpression::Function {
            function,
            argument: Box::new(argument),
            zscore_index,
        })
    }

    fn parse_lag_offset(&mut self) -> Result<usize, BridgeError> {
        self.skip_whitespace();
        let start = self.offset;
        while self
            .peek_character()
            .is_some_and(|character| character.is_ascii_digit())
        {
            self.consume_character();
        }
        if start == self.offset {
            return Err(self.syntax_error("lag offset must be a positive integer literal"));
        }
        let offset = self.source[start..self.offset]
            .parse::<usize>()
            .map_err(|_| self.syntax_error("lag offset is outside the supported range"))?;
        if offset == 0 {
            return Err(self.syntax_error("lag offset must be greater than zero"));
        }
        if offset > MAX_COMPUTE_LAG_OFFSET {
            return Err(self.syntax_error("lag offset exceeds the 1000000-row limit"));
        }
        Ok(offset)
    }

    fn next_depth(&self, depth: usize) -> Result<usize, BridgeError> {
        if depth >= MAX_COMPUTE_EXPRESSION_DEPTH {
            Err(self.syntax_error("expression nesting exceeds the 64-level limit"))
        } else {
            Ok(depth + 1)
        }
    }

    fn record_node(&mut self) -> Result<(), BridgeError> {
        self.node_count += 1;
        if self.node_count > MAX_COMPUTE_EXPRESSION_NODES {
            return Err(self.syntax_error("expression exceeds the 256-node limit"));
        }
        Ok(())
    }

    fn skip_whitespace(&mut self) {
        while self
            .peek_character()
            .is_some_and(|character| character.is_whitespace())
        {
            self.consume_character();
        }
    }

    fn peek_character(&self) -> Option<char> {
        self.source.get(self.offset..)?.chars().next()
    }

    fn consume_character(&mut self) {
        if let Some(character) = self.peek_character() {
            self.offset += character.len_utf8();
        }
    }

    fn take_character(&mut self) -> Option<char> {
        let character = self.peek_character()?;
        self.offset += character.len_utf8();
        Some(character)
    }

    fn syntax_error(&self, detail: &str) -> BridgeError {
        invalid_dataset_operation_error(&format!("invalid compute expression: {detail}"))
    }
}

fn parse_dataset_operation(
    input: &str,
    dataset: &Dataset,
) -> Result<DatasetOperation, BridgeError> {
    let value = parse_json(input)?;
    let fields = value
        .as_object()
        .ok_or_else(|| invalid_dataset_operation_error("the operation must be a JSON object"))?;
    let operation = required_operation_string(fields, "op")?;
    match operation {
        "compute" => parse_compute_operation(fields, dataset),
        "recode" => parse_recode_operation(fields, dataset),
        "set_measure" => {
            validate_operation_fields(fields, &["op", "column", "measure"])?;
            let column = required_operation_string(fields, "column")?.to_owned();
            let measure = match required_operation_string(fields, "measure")? {
                "nominal" => Measure::Nominal,
                "ordinal" => Measure::Ordinal,
                "scale" => Measure::Scale,
                other => {
                    return Err(invalid_dataset_operation_error(&format!(
                        "unknown measure: {other}"
                    )));
                }
            };
            Ok(DatasetOperation::SetMeasure { column, measure })
        }
        "set_value_labels" => {
            validate_operation_fields(fields, &["op", "column", "labels"])?;
            let column = required_operation_string(fields, "column")?.to_owned();
            let label_fields = fields
                .get("labels")
                .and_then(JsonValue::as_object)
                .ok_or_else(|| {
                    invalid_dataset_operation_error("labels must be an object of string values")
                })?;
            let mut labels = BTreeMap::new();
            for (key, value) in label_fields {
                let label = value.as_str().ok_or_else(|| {
                    invalid_dataset_operation_error("every value label must be a string")
                })?;
                labels.insert(key.clone(), label.to_owned());
            }
            Ok(DatasetOperation::SetValueLabels { column, labels })
        }
        "set_user_missing" => {
            validate_operation_fields(fields, &["op", "column", "values"])?;
            let column = required_operation_string(fields, "column")?.to_owned();
            let data_type = dataset_column_type(dataset, &column)?;
            let raw_values = fields
                .get("values")
                .and_then(JsonValue::as_array)
                .ok_or_else(|| {
                    invalid_dataset_operation_error("values must be an array of typed values")
                })?;
            let mut values = Vec::new();
            values
                .try_reserve_exact(raw_values.len())
                .map_err(|_| allocation_error())?;
            for value in raw_values {
                match parse_typed_operation_value(value, data_type, false)? {
                    Some(value) => values.push(value),
                    None => {
                        return Err(invalid_dataset_operation_error(
                            "user-missing codes cannot be null",
                        ));
                    }
                }
            }
            Ok(DatasetOperation::SetUserMissing { column, values })
        }
        "edit_cell" => {
            validate_operation_fields(fields, &["op", "column", "row", "value"])?;
            let column = required_operation_string(fields, "column")?.to_owned();
            let data_type = dataset_column_type(dataset, &column)?;
            let row = fields
                .get("row")
                .and_then(JsonValue::as_u64)
                .and_then(|row| usize::try_from(row).ok())
                .ok_or_else(|| invalid_dataset_operation_error("row must be a usize index"))?;
            let raw_value = fields.get("value").ok_or_else(|| {
                invalid_dataset_operation_error("value is a required field; use null for missing")
            })?;
            let value = parse_typed_operation_value(raw_value, data_type, true)?;
            Ok(DatasetOperation::EditCell { column, row, value })
        }
        "rename" => {
            validate_operation_fields(fields, &["op", "column", "new_name"])?;
            Ok(DatasetOperation::RenameColumn {
                column: required_operation_string(fields, "column")?.to_owned(),
                new_name: required_operation_string(fields, "new_name")?.to_owned(),
            })
        }
        "drop_column" => {
            validate_operation_fields(fields, &["op", "column"])?;
            Ok(DatasetOperation::DropColumn {
                column: required_operation_string(fields, "column")?.to_owned(),
            })
        }
        "sort" => {
            validate_operation_fields(fields, &["op", "column", "direction"])?;
            let column = required_operation_string(fields, "column")?.to_owned();
            let descending = match required_operation_string(fields, "direction")? {
                "asc" => false,
                "desc" => true,
                other => {
                    return Err(invalid_dataset_operation_error(&format!(
                        "unknown sort direction: {other}"
                    )));
                }
            };
            Ok(DatasetOperation::SortRows { column, descending })
        }
        "sort_by" => parse_sort_by_operation(fields, dataset),
        "filter" => parse_filter_operation(fields, dataset),
        "filter_group" => parse_filter_group_operation(fields, dataset),
        "make_dummies" => parse_make_dummies_operation(fields, dataset),
        "split" => parse_split_operation(fields, dataset),
        "weight" => parse_weight_operation(fields),
        other => Err(invalid_dataset_operation_error(&format!(
            "unknown dataset operation: {other}"
        ))),
    }
}

fn required_operation_string<'a>(
    fields: &'a BTreeMap<String, JsonValue>,
    key: &str,
) -> Result<&'a str, BridgeError> {
    fields
        .get(key)
        .and_then(JsonValue::as_str)
        .ok_or_else(|| invalid_dataset_operation_error(&format!("{key} must be a string")))
}

fn validate_operation_fields(
    fields: &BTreeMap<String, JsonValue>,
    allowed: &[&str],
) -> Result<(), BridgeError> {
    if let Some(key) = fields.keys().find(|key| !allowed.contains(&key.as_str())) {
        return Err(invalid_dataset_operation_error(&format!(
            "unknown operation field: {key}"
        )));
    }
    Ok(())
}

fn dataset_column_type(dataset: &Dataset, column: &str) -> Result<DataType, BridgeError> {
    dataset
        .column(column)
        .map(|column| column.data_type())
        .ok_or_else(|| BridgeError::from(DataError::UnknownColumnName(column.to_owned())))
}

fn parse_typed_operation_value(
    value: &JsonValue,
    data_type: DataType,
    allow_system_missing: bool,
) -> Result<Option<Value>, BridgeError> {
    if matches!(value, JsonValue::Null) && allow_system_missing {
        return Ok(None);
    }
    let parsed = match (data_type, value) {
        (DataType::F64, JsonValue::Number(_)) => value.as_f64().map(Value::F64),
        (DataType::I64, JsonValue::Number(_)) => value.as_i64().map(Value::I64),
        (DataType::Str, JsonValue::String(text)) => Some(Value::Str(text.clone())),
        (DataType::Bool, JsonValue::Boolean(boolean)) => Some(Value::Bool(*boolean)),
        (DataType::Date, JsonValue::Number(_)) => value
            .as_i64()
            .and_then(|days| i32::try_from(days).ok())
            .map(Value::Date),
        (DataType::DateTime, JsonValue::Number(_)) => value.as_i64().map(Value::DateTime),
        _ => None,
    };
    parsed.map(Some).ok_or_else(|| {
        BridgeError::new(
            "E_TYPE_MISMATCH",
            "Nilai tidak sesuai dengan tipe kolom.",
            "The value does not match the column type.",
            &format!("expected {data_type}"),
        )
    })
}

fn invalid_dataset_operation_error(technical: &str) -> BridgeError {
    BridgeError::new(
        "E_INVALID_REQUEST",
        "Operasi dataset tidak valid.",
        "The dataset operation is invalid.",
        technical,
    )
}

fn file_io_error(path: &str, operation: &str, error: &std::io::Error) -> BridgeError {
    BridgeError::new(
        "E_FILE_IO",
        "File dataset tidak dapat diakses.",
        "The dataset file could not be accessed.",
        &format!("{operation} {path}: {error}"),
    )
}

fn dataset_name_from_path(path: &str) -> String {
    Path::new(path)
        .file_stem()
        .or_else(|| Path::new(path).file_name())
        .and_then(|name| name.to_str())
        .filter(|name| !name.trim().is_empty())
        .unwrap_or("Imported dataset")
        .to_owned()
}

fn lock_unpoisoned<T>(mutex: &Mutex<T>) -> MutexGuard<'_, T> {
    mutex
        .lock()
        .unwrap_or_else(|poisoned| poisoned.into_inner())
}

fn object(fields: Vec<(&str, JsonValue)>) -> JsonValue {
    let mut value = JsonValue::object();
    for (key, field) in fields {
        let _ = value.insert(key, field);
    }
    value
}

#[cfg(test)]
mod tests {
    use std::collections::HashSet;
    use std::sync::{Arc, Barrier};
    use std::time::{Duration, Instant};

    use super::{
        engine_info, ffi_boundary, ffi_engine_info, ffi_job_poll_boundary, ffi_json_boundary,
        ffi_list_methods, ffi_list_sample_datasets, ffi_new_session, list_methods,
        list_sample_datasets, new_session, parse_json, spawn_job, BridgeError, Job, JsonValue,
        UniFfiBridgeError, MAX_DUMMY_LEVELS, MAX_RECODE_RULES, MAX_SORT_KEYS, MAX_SPLIT_COLUMNS,
    };
    use stat_data::{
        Column, ColumnData, DataError, Dataset, Measure, Value, MAX_FILTER_PREDICATES,
        MAX_SPLIT_GROUPS,
    };
    use stat_engine::EngineError;

    fn demo_dataset() -> Dataset {
        let x = Column::new(
            "x",
            ColumnData::F64(vec![Some(1.0), Some(2.0), Some(3.0), Some(4.0)]),
        )
        .unwrap();
        let y = Column::new(
            "y",
            ColumnData::F64(vec![Some(6.0), Some(6.5), Some(7.0), Some(7.5)]),
        )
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
        Dataset::new("d1", "Demo", 4, vec![x, y, group]).unwrap()
    }

    fn await_job(job: &Job) -> JsonValue {
        for _ in 0..100_000 {
            let poll = parse_json(&job.poll()).unwrap();
            match poll.get("state").and_then(JsonValue::as_str) {
                Some("succeeded") | Some("failed") | Some("cancelled") => return poll,
                _ => std::thread::yield_now(),
            }
        }
        panic!("job did not reach a terminal state");
    }

    fn ffi_error_code(error: &UniFfiBridgeError) -> String {
        parse_json(error.error_json())
            .unwrap()
            .get("code")
            .and_then(JsonValue::as_str)
            .unwrap()
            .to_owned()
    }

    fn bridge_error_code(error: &BridgeError) -> String {
        parse_json(&error.error_json)
            .unwrap()
            .get("code")
            .and_then(JsonValue::as_str)
            .unwrap()
            .to_owned()
    }

    fn validation_issue_code(response: &JsonValue) -> String {
        response
            .get("issues")
            .and_then(JsonValue::as_array)
            .and_then(|issues| issues.first())
            .and_then(|issue| issue.get("code"))
            .and_then(JsonValue::as_str)
            .unwrap()
            .to_owned()
    }

    fn sem_model_request(method_id: &str, profile: &str, model: &JsonValue) -> String {
        super::object(vec![
            ("contract", JsonValue::string("1.0")),
            ("method_id", JsonValue::string(method_id)),
            ("dataset_id", JsonValue::string("d1")),
            ("profile", JsonValue::string(profile)),
            ("roles", JsonValue::object()),
            ("options", JsonValue::object()),
            ("seed", JsonValue::number_u64(55)),
            ("model", model.clone()),
        ])
        .to_json()
    }

    fn replace_json_path(value: &mut JsonValue, path: &[String], replacement: JsonValue) -> bool {
        let Some((head, tail)) = path.split_first() else {
            return false;
        };
        match value {
            JsonValue::Object(fields) => {
                if tail.is_empty() {
                    let _ = fields.insert(head.clone(), replacement);
                    true
                } else {
                    fields
                        .get_mut(head)
                        .is_some_and(|child| replace_json_path(child, tail, replacement))
                }
            }
            JsonValue::Array(items) => {
                let Ok(index) = head.parse::<usize>() else {
                    return false;
                };
                let Some(child) = items.get_mut(index) else {
                    return false;
                };
                if tail.is_empty() {
                    *child = replacement;
                    true
                } else {
                    replace_json_path(child, tail, replacement)
                }
            }
            _ => false,
        }
    }

    fn temp_file_path(extension: &str) -> std::path::PathBuf {
        static NEXT_TEMP_FILE: std::sync::atomic::AtomicUsize =
            std::sync::atomic::AtomicUsize::new(0);
        let sequence = NEXT_TEMP_FILE.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
        std::env::temp_dir().join(format!(
            "statforge-ffi-{}-{sequence}.{extension}",
            std::process::id()
        ))
    }

    #[test]
    fn catalog_and_engine_info_are_valid_json_and_cover_all_registered_ids() {
        let info = parse_json(&engine_info()).unwrap();
        assert_eq!(
            info.get("contract_version").and_then(JsonValue::as_str),
            Some("1.0")
        );
        assert_eq!(
            info.get("methods_implemented")
                .and_then(JsonValue::as_array)
                .unwrap()
                .len(),
            31
        );
        let catalog = parse_json(&list_methods()).unwrap();
        assert_eq!(
            catalog
                .get("methods")
                .and_then(JsonValue::as_array)
                .unwrap()
                .len(),
            283
        );
        let samples = parse_json(&list_sample_datasets()).unwrap();
        assert_eq!(samples.as_array().unwrap().len(), 4);
        assert_eq!(
            samples,
            parse_json(include_str!("../tests/fixtures/sample-catalog-v1.json")).unwrap()
        );
    }

    fn is_full_commit(value: &str) -> bool {
        value.len() == 40 && value.chars().all(|character| character.is_ascii_hexdigit())
    }

    #[test]
    fn engine_info_reports_the_source_commit_recorded_at_build_time() {
        let info = parse_json(&engine_info()).unwrap();
        let reported = info.get("git_sha").and_then(JsonValue::as_str).unwrap();
        assert_eq!(reported, super::SOURCE_SHA);
        match super::SOURCE_SHA_ORIGIN {
            "environment" | "git" => assert!(
                is_full_commit(reported),
                "origin {} must carry a full commit hash, found {reported}",
                super::SOURCE_SHA_ORIGIN
            ),
            "unknown" => assert_eq!(reported, "unknown"),
            other => panic!("unexpected provenance origin {other}"),
        }
    }

    #[test]
    fn a_checked_out_build_records_a_commit_instead_of_the_placeholder() {
        // CI builds from a checkout and a packaged source archive has no `.git`,
        // so the checkout case must resolve a real commit while the archive case
        // may legitimately report `unknown`.
        if std::path::Path::new("../../.git").exists() {
            assert!(
                super::SOURCE_SHA_ORIGIN != "unknown",
                "a checkout must not fall back to the placeholder"
            );
            assert!(is_full_commit(super::SOURCE_SHA));
        }
    }

    #[test]
    fn engine_info_git_sha_matches_the_checked_out_commit() {
        let info = parse_json(&engine_info()).unwrap();
        let reported_sha = info
            .get("git_sha")
            .and_then(JsonValue::as_str)
            .expect("engine_info.git_sha is a string");
        assert_eq!(reported_sha, super::SOURCE_SHA);

        let output = std::process::Command::new("git")
            .args(["rev-parse", "--verify", "HEAD^{commit}"])
            .output();
        if let Ok(output) = output {
            if output.status.success() {
                let checkout_sha = String::from_utf8(output.stdout).unwrap();
                assert_eq!(reported_sha, checkout_sha.trim());
            }
        }
    }

    #[test]
    fn embedded_samples_are_loaded_and_every_versioned_template_is_executable() {
        let catalog = parse_json(&list_sample_datasets()).unwrap();
        let samples = catalog.as_array().unwrap();
        let method_catalog = parse_json(&list_methods()).unwrap();
        let methods = method_catalog
            .get("methods")
            .and_then(JsonValue::as_array)
            .unwrap();
        let session = new_session();
        let mut sample_ids = HashSet::new();
        let mut dataset_ids = HashSet::new();
        let mut template_ids = HashSet::new();

        for sample in samples {
            let sample_id = sample.get("id").and_then(JsonValue::as_str).unwrap();
            assert!(sample_ids.insert(sample_id.to_owned()));
            let suitable_for = sample
                .get("suitable_for")
                .and_then(JsonValue::as_array)
                .unwrap();
            let suitable_for = suitable_for
                .iter()
                .map(|method| method.as_str().unwrap())
                .collect::<HashSet<_>>();
            for method_id in &suitable_for {
                assert!(
                    methods.iter().any(|method| {
                        method.get("id").and_then(JsonValue::as_str) == Some(*method_id)
                    }),
                    "sample {sample_id} references unknown method {method_id}"
                );
            }
            let loaded = parse_json(&session.load_sample_dataset(sample_id).unwrap()).unwrap();
            let dataset_id = loaded
                .get("dataset_id")
                .and_then(JsonValue::as_str)
                .unwrap()
                .to_owned();
            assert!(dataset_ids.insert(dataset_id.clone()));
            assert_eq!(loaded.get("revision").and_then(JsonValue::as_u64), Some(0));
            assert_eq!(
                loaded.get("can_undo").and_then(JsonValue::as_bool),
                Some(false)
            );
            assert_eq!(
                loaded.get("can_redo").and_then(JsonValue::as_bool),
                Some(false)
            );
            let expected_rows = match sample_id {
                "sample.survey_likert_pls" => 32,
                "sample.panel_econ_did" => 48,
                "sample.timeseries_finance" => 36,
                "sample.clinical_experiment" => 30,
                _ => panic!("unregistered sample appeared in the catalog: {sample_id}"),
            };
            assert_eq!(
                loaded.get("n_rows").and_then(JsonValue::as_u64),
                Some(expected_rows)
            );
            assert!(loaded.get("n_cols").and_then(JsonValue::as_u64).unwrap() >= 5);

            let templates = sample
                .get("quick_templates")
                .and_then(JsonValue::as_array)
                .unwrap();
            assert!(!templates.is_empty());
            for template in templates {
                assert_eq!(
                    template.get("sample_id").and_then(JsonValue::as_str),
                    Some(sample_id)
                );
                assert_eq!(
                    template.get("template_version").and_then(JsonValue::as_u64),
                    Some(1)
                );
                let template_id = template
                    .get("template_id")
                    .and_then(JsonValue::as_str)
                    .unwrap();
                assert!(template_ids.insert(template_id));
                let method_id = template
                    .get("method_id")
                    .and_then(JsonValue::as_str)
                    .unwrap();
                assert!(suitable_for.contains(method_id));
                let descriptor = methods
                    .iter()
                    .find(|method| method.get("id").and_then(JsonValue::as_str) == Some(method_id))
                    .unwrap_or_else(|| panic!("template references unknown method {method_id}"));
                assert_eq!(
                    descriptor.get("status").and_then(JsonValue::as_str),
                    Some("implemented"),
                    "quick templates must only target executable methods"
                );

                let request = super::object(vec![
                    ("contract", JsonValue::string("1.0")),
                    ("method_id", JsonValue::string(method_id)),
                    ("dataset_id", JsonValue::string(dataset_id.as_str())),
                    (
                        "profile",
                        template
                            .get("profile")
                            .expect("template profile is required")
                            .clone(),
                    ),
                    (
                        "roles",
                        template
                            .get("roles")
                            .expect("template roles are required")
                            .clone(),
                    ),
                    (
                        "options",
                        template
                            .get("options")
                            .expect("template options are required")
                            .clone(),
                    ),
                    ("seed", JsonValue::number_u64(20_261_216)),
                ])
                .to_json();
                let validation = parse_json(&session.validate_request(&request)).unwrap();
                assert_eq!(
                    validation.get("ok").and_then(JsonValue::as_bool),
                    Some(true),
                    "quick template {template_id} must validate after loading its sample"
                );
                let job = session.run_method(&request).unwrap();
                let poll = await_job(job.as_ref());
                assert_eq!(
                    poll.get("state").and_then(JsonValue::as_str),
                    Some("succeeded"),
                    "quick template {template_id} must execute"
                );
                let result = poll.get("result").expect("successful job has a result");
                assert_eq!(
                    result.get("method_id").and_then(JsonValue::as_str),
                    Some(method_id)
                );
                assert!(!result
                    .get("blocks")
                    .and_then(JsonValue::as_array)
                    .unwrap()
                    .is_empty());
            }
        }

        let expected_sample_ids = [
            "sample.survey_likert_pls",
            "sample.panel_econ_did",
            "sample.timeseries_finance",
            "sample.clinical_experiment",
        ]
        .into_iter()
        .map(String::from)
        .collect::<HashSet<_>>();
        assert_eq!(sample_ids, expected_sample_ids);
        assert_eq!(dataset_ids.len(), 4);
        assert_eq!(template_ids.len(), 7);
        assert_eq!(
            parse_json(
                &session
                    .load_sample_dataset("sample.not_registered")
                    .unwrap_err()
                    .error_json,
            )
            .unwrap()
            .get("code")
            .and_then(JsonValue::as_str),
            Some("E_INVALID_REQUEST")
        );
    }

    #[test]
    fn uniffi_exports_preserve_error_json_nullable_inputs_and_panic_mapping() {
        let info = parse_json(&ffi_engine_info()).unwrap();
        assert_eq!(
            info.get("contract_version").and_then(JsonValue::as_str),
            Some("1.0")
        );
        let catalog = parse_json(&ffi_list_methods()).unwrap();
        assert_eq!(
            catalog
                .get("methods")
                .and_then(JsonValue::as_array)
                .unwrap()
                .len(),
            283
        );
        assert_eq!(
            parse_json(&ffi_list_sample_datasets()).unwrap(),
            parse_json(&list_sample_datasets()).unwrap()
        );

        let session = ffi_new_session().unwrap();
        let expected_error = session
            .dataset_rows("missing", 0, 1, &[])
            .unwrap_err()
            .error_json;
        let missing = session
            .ffi_dataset_rows("missing".to_owned(), 0, 1, Vec::new())
            .unwrap_err();
        assert_eq!(missing.error_json(), expected_error);
        assert_eq!(
            parse_json(missing.error_json())
                .unwrap()
                .get("code")
                .and_then(JsonValue::as_str),
            Some("E_DATASET_NOT_FOUND")
        );
        let script_error = session
            .ffi_run_script("stata".to_owned(), "summarize x".to_owned(), None)
            .unwrap_err();
        assert_eq!(
            parse_json(script_error.error_json())
                .unwrap()
                .get("code")
                .and_then(JsonValue::as_str),
            Some("E_DATASET_NOT_FOUND")
        );

        let caught = ffi_boundary::<()>(|| panic!("test panic")).unwrap_err();
        assert_eq!(
            parse_json(caught.error_json())
                .unwrap()
                .get("code")
                .and_then(JsonValue::as_str),
            Some("E_INTERNAL")
        );
        let global_panic = parse_json(&ffi_json_boundary(|| panic!("test panic"))).unwrap();
        assert_eq!(
            global_panic.get("code").and_then(JsonValue::as_str),
            Some("E_INTERNAL")
        );
        let poll_panic = parse_json(&ffi_job_poll_boundary(|| panic!("test panic"))).unwrap();
        assert_eq!(
            poll_panic.get("state").and_then(JsonValue::as_str),
            Some("failed")
        );
        assert_eq!(
            poll_panic
                .get("error")
                .and_then(|error| error.get("code"))
                .and_then(JsonValue::as_str),
            Some("E_INTERNAL")
        );
        assert!(matches!(caught, UniFfiBridgeError::Json { .. }));
    }

    #[test]
    fn uniffi_session_and_job_adapters_cover_the_charter_surface() {
        let session = ffi_new_session().unwrap();
        let info = parse_json(&session.register_dataset(demo_dataset()).unwrap()).unwrap();
        assert_eq!(info.get("n_rows").and_then(JsonValue::as_u64), Some(4));
        let initial_info = parse_json(&session.ffi_dataset_info("d1".to_owned()).unwrap()).unwrap();
        assert_eq!(
            initial_info.get("dataset_id").and_then(JsonValue::as_str),
            Some("d1")
        );
        assert_eq!(
            initial_info.get("revision").and_then(JsonValue::as_u64),
            Some(0)
        );
        assert_eq!(
            initial_info.get("can_undo").and_then(JsonValue::as_bool),
            Some(false)
        );
        assert_eq!(
            initial_info.get("can_redo").and_then(JsonValue::as_bool),
            Some(false)
        );
        assert_eq!(
            ffi_error_code(&session.ffi_dataset_info("missing".to_owned()).unwrap_err()),
            "E_DATASET_NOT_FOUND"
        );

        let input_path = temp_file_path("csv");
        let output_path = temp_file_path("tsv");
        std::fs::write(&output_path, "stale output").unwrap();
        let input_stem = input_path
            .file_stem()
            .and_then(|stem| stem.to_str())
            .unwrap()
            .to_owned();
        std::fs::write(&input_path, "x,y\r\n1,2.5\r\n2,3.5\r\n").unwrap();
        let opened = parse_json(
            &session
                .ffi_dataset_open(
                    input_path.to_string_lossy().into_owned(),
                    "CSV".to_owned(),
                    "{}".to_owned(),
                )
                .unwrap(),
        )
        .unwrap();
        let imported_id = opened
            .get("dataset_id")
            .and_then(JsonValue::as_str)
            .unwrap()
            .to_owned();
        assert_eq!(
            opened.get("name").and_then(JsonValue::as_str),
            Some(input_stem.as_str())
        );
        assert_eq!(opened.get("n_rows").and_then(JsonValue::as_u64), Some(2));
        let imported_rows = parse_json(
            &session
                .ffi_dataset_rows(imported_id.clone(), 0, 10, Vec::new())
                .unwrap(),
        )
        .unwrap();
        let imported_columns = imported_rows
            .get("columns")
            .and_then(JsonValue::as_array)
            .unwrap();
        assert_eq!(
            imported_columns[0]
                .get("values")
                .and_then(JsonValue::as_array)
                .unwrap()[0]
                .as_i64(),
            Some(1)
        );
        let saved = parse_json(
            &session
                .ffi_dataset_save(
                    imported_id.clone(),
                    output_path.to_string_lossy().into_owned(),
                    "tsv".to_owned(),
                )
                .unwrap(),
        )
        .unwrap();
        assert_eq!(
            saved.get("dataset_id").and_then(JsonValue::as_str),
            Some(imported_id.as_str())
        );
        assert_eq!(saved.get("format").and_then(JsonValue::as_str), Some("tsv"));
        let saved_contents = std::fs::read_to_string(&output_path).unwrap();
        assert_eq!(
            saved.get("bytes_written").and_then(JsonValue::as_u64),
            Some(saved_contents.len() as u64)
        );
        assert_eq!(saved_contents, "x\ty\r\n1\t2.5\r\n2\t3.5\r\n");

        let blocked_output = temp_file_path("dataset-save-directory");
        std::fs::create_dir(&blocked_output).unwrap();
        let marker = blocked_output.join("preserve.txt");
        std::fs::write(&marker, "existing destination").unwrap();
        assert_eq!(
            ffi_error_code(
                &session
                    .ffi_dataset_save(
                        imported_id.clone(),
                        blocked_output.to_string_lossy().into_owned(),
                        "csv".to_owned(),
                    )
                    .unwrap_err()
            ),
            "E_FILE_IO"
        );
        assert_eq!(
            std::fs::read_to_string(&marker).unwrap(),
            "existing destination"
        );
        let output_name = blocked_output.file_name().unwrap().to_string_lossy();
        let temporary_prefix = format!("{output_name}.tmp-{}-", std::process::id());
        assert!(!std::fs::read_dir(blocked_output.parent().unwrap())
            .unwrap()
            .filter_map(Result::ok)
            .any(|entry| entry
                .file_name()
                .to_string_lossy()
                .starts_with(&temporary_prefix)));
        std::fs::remove_file(marker).unwrap();
        std::fs::remove_dir(blocked_output).unwrap();

        assert_eq!(
            ffi_error_code(
                &session
                    .ffi_dataset_open(
                        input_path.to_string_lossy().into_owned(),
                        "sav".to_owned(),
                        "{}".to_owned(),
                    )
                    .unwrap_err()
            ),
            "E_METHOD_NOT_IMPLEMENTED"
        );
        assert_eq!(
            ffi_error_code(
                &session
                    .ffi_dataset_open(
                        input_path.to_string_lossy().into_owned(),
                        "csv".to_owned(),
                        "[]".to_owned(),
                    )
                    .unwrap_err()
            ),
            "E_INVALID_REQUEST"
        );
        assert_eq!(
            ffi_error_code(
                &session
                    .ffi_dataset_open(
                        temp_file_path("csv").to_string_lossy().into_owned(),
                        "csv".to_owned(),
                        "{}".to_owned(),
                    )
                    .unwrap_err()
            ),
            "E_FILE_IO"
        );
        let sample = parse_json(
            &session
                .ffi_load_sample_dataset("sample.survey_likert_pls".to_owned())
                .unwrap(),
        )
        .unwrap();
        assert_eq!(sample.get("n_rows").and_then(JsonValue::as_u64), Some(32));
        assert_eq!(sample.get("revision").and_then(JsonValue::as_u64), Some(0));
        std::fs::remove_file(input_path).unwrap();
        std::fs::remove_file(output_path).unwrap();
        let rows = parse_json(
            &session
                .ffi_dataset_rows("d1".to_owned(), 1, 2, vec![0, 2])
                .unwrap(),
        )
        .unwrap();
        assert_eq!(rows.get("offset").and_then(JsonValue::as_u64), Some(1));
        assert_eq!(
            parse_json(
                &session
                    .ffi_dataset_column_profile("d1".to_owned(), 2)
                    .unwrap(),
            )
            .unwrap()
            .get("n_unique")
            .and_then(JsonValue::as_u64),
            Some(2)
        );
        let edited = parse_json(
            &session
                .ffi_dataset_apply(
                    "d1".to_owned(),
                    r#"{"op":"edit_cell","column":"x","row":0,"value":1.5}"#.to_owned(),
                )
                .unwrap(),
        )
        .unwrap();
        assert_eq!(edited.get("revision").and_then(JsonValue::as_u64), Some(1));
        assert_eq!(
            edited.get("can_undo").and_then(JsonValue::as_bool),
            Some(true)
        );
        let updated_rows = parse_json(
            &session
                .ffi_dataset_rows("d1".to_owned(), 0, 1, vec![0])
                .unwrap(),
        )
        .unwrap();
        assert_eq!(
            updated_rows.get("revision").and_then(JsonValue::as_u64),
            Some(1)
        );
        assert_eq!(
            updated_rows
                .get("columns")
                .and_then(JsonValue::as_array)
                .unwrap()[0]
                .get("values")
                .and_then(JsonValue::as_array)
                .unwrap()[0]
                .as_f64(),
            Some(1.5)
        );
        let undone = parse_json(&session.ffi_dataset_undo("d1".to_owned()).unwrap()).unwrap();
        assert_eq!(undone.get("revision").and_then(JsonValue::as_u64), Some(2));
        assert_eq!(
            undone.get("can_redo").and_then(JsonValue::as_bool),
            Some(true)
        );
        let info_after_undo =
            parse_json(&session.ffi_dataset_info("d1".to_owned()).unwrap()).unwrap();
        assert_eq!(
            info_after_undo.get("revision").and_then(JsonValue::as_u64),
            Some(2)
        );
        assert_eq!(
            info_after_undo.get("can_undo").and_then(JsonValue::as_bool),
            Some(false)
        );
        assert_eq!(
            info_after_undo.get("can_redo").and_then(JsonValue::as_bool),
            Some(true)
        );
        let redone = parse_json(&session.ffi_dataset_redo("d1".to_owned()).unwrap()).unwrap();
        assert_eq!(redone.get("revision").and_then(JsonValue::as_u64), Some(3));
        assert_eq!(
            redone.get("can_undo").and_then(JsonValue::as_bool),
            Some(true)
        );
        let info_after_redo =
            parse_json(&session.ffi_dataset_info("d1".to_owned()).unwrap()).unwrap();
        assert_eq!(
            info_after_redo.get("revision").and_then(JsonValue::as_u64),
            Some(3)
        );
        assert_eq!(
            info_after_redo.get("can_undo").and_then(JsonValue::as_bool),
            Some(true)
        );
        assert_eq!(
            info_after_redo.get("can_redo").and_then(JsonValue::as_bool),
            Some(false)
        );
        let invalid_split = session
            .ffi_dataset_apply(
                "d1".to_owned(),
                r#"{"op":"split","columns":["missing_column"]}"#.to_owned(),
            )
            .unwrap_err();
        assert_eq!(ffi_error_code(&invalid_split), "E_INVALID_REQUEST");
        let no_redo_after_new_change = parse_json(
            &session
                .ffi_dataset_apply(
                    "d1".to_owned(),
                    r#"{"op":"set_measure","column":"group","measure":"ordinal"}"#.to_owned(),
                )
                .unwrap(),
        )
        .unwrap();
        assert_eq!(
            no_redo_after_new_change
                .get("can_redo")
                .and_then(JsonValue::as_bool),
            Some(false)
        );
        let live_info = parse_json(&session.ffi_dataset_info("d1".to_owned()).unwrap()).unwrap();
        assert_eq!(
            live_info.get("revision").and_then(JsonValue::as_u64),
            Some(4)
        );
        assert_eq!(
            live_info.get("can_undo").and_then(JsonValue::as_bool),
            Some(true)
        );
        assert_eq!(
            live_info.get("can_redo").and_then(JsonValue::as_bool),
            Some(false)
        );
        for error in [
            session.ffi_dataset_save("d1".to_owned(), "out.sav".to_owned(), "sav".to_owned()),
            session.ffi_model_import("model.wf1".to_owned(), "wf1".to_owned()),
        ] {
            assert_eq!(
                ffi_error_code(&error.unwrap_err()),
                "E_METHOD_NOT_IMPLEMENTED"
            );
        }
        assert_eq!(
            ffi_error_code(
                &session
                    .ffi_project_save("project.sforge".to_owned(), "{}".to_owned())
                    .unwrap_err()
            ),
            "E_INVALID_REQUEST"
        );
        assert_eq!(
            ffi_error_code(
                &session
                    .ffi_project_open("missing-project.sforge".to_owned())
                    .unwrap_err()
            ),
            "E_FILE_IO"
        );

        let request = r#"{"contract":"1.0","method_id":"general.descriptives.summary","dataset_id":"d1","profile":"neutral","roles":{"variables":["x"]},"options":{},"seed":10}"#;
        assert_eq!(
            parse_json(&session.ffi_validate_request(request.to_owned()).unwrap())
                .unwrap()
                .get("ok")
                .and_then(JsonValue::as_bool),
            Some(true)
        );
        let method_job = session.ffi_run_method(request.to_owned()).unwrap();
        assert_eq!(
            await_job(method_job.as_ref())
                .get("state")
                .and_then(JsonValue::as_str),
            Some("succeeded")
        );
        let explore_request = r#"{"contract":"1.0","method_id":"general.descriptives.explore","dataset_id":"d1","profile":"neutral","roles":{"variables":["x"]},"options":{},"seed":10}"#;
        let explore_poll = await_job(&session.run_method(explore_request).unwrap());
        assert_eq!(
            explore_poll.get("state").and_then(JsonValue::as_str),
            Some("succeeded")
        );
        let explore_blocks = explore_poll
            .get("result")
            .and_then(|result| result.get("blocks"))
            .and_then(JsonValue::as_array)
            .unwrap();
        assert_eq!(explore_blocks.len(), 3);
        assert_eq!(
            explore_blocks[1].get("type").and_then(JsonValue::as_str),
            Some("chart")
        );
        assert_eq!(
            explore_blocks[1]
                .get("chart_kind")
                .and_then(JsonValue::as_str),
            Some("generic")
        );
        assert_eq!(
            explore_blocks[1].get("id").and_then(JsonValue::as_str),
            Some("descriptives.explore.histogram.0")
        );
        assert_eq!(
            explore_blocks[2]
                .get("chart_kind")
                .and_then(JsonValue::as_str),
            Some("qq")
        );
        assert_eq!(
            explore_poll
                .get("result")
                .and_then(|result| result.get("options_effective"))
                .and_then(|options| options.get("histogram_bins"))
                .and_then(JsonValue::as_i64),
            Some(8)
        );
        assert!(explore_blocks[1].get("x_axis").is_some());
        assert!(explore_blocks[1].get("series").is_some());
        let retained_poll = method_job.ffi_poll();
        assert_eq!(retained_poll, method_job.ffi_poll());
        assert_eq!(
            parse_json(&retained_poll)
                .unwrap()
                .get("state")
                .and_then(JsonValue::as_str),
            Some("succeeded")
        );
        let script_job = session
            .ffi_run_script(
                "stata".to_owned(),
                "summarize x".to_owned(),
                Some("d1".to_owned()),
            )
            .unwrap();
        assert_eq!(
            await_job(script_job.as_ref())
                .get("state")
                .and_then(JsonValue::as_str),
            Some("succeeded")
        );
        assert_eq!(
            parse_json(
                &session
                    .ffi_export_table(
                        r#"{"columns":[{"key":"x","label":"X"}],"rows":[[1.0]]}"#.to_owned(),
                        "csv".to_owned(),
                    )
                    .unwrap(),
            )
            .unwrap()
            .get("format")
            .and_then(JsonValue::as_str),
            Some("csv")
        );

        let gate = Arc::new(Barrier::new(2));
        let worker_gate = Arc::clone(&gate);
        let cancel_job = spawn_job(move |cancelled| {
            worker_gate.wait();
            while !cancelled.load(std::sync::atomic::Ordering::Acquire) {
                std::thread::yield_now();
            }
            Err(super::cancelled_error())
        })
        .unwrap();
        gate.wait();
        cancel_job.ffi_cancel().unwrap();
        let cancelled = await_job(cancel_job.as_ref());
        assert_eq!(
            cancelled.get("state").and_then(JsonValue::as_str),
            Some("cancelled")
        );
        assert_eq!(
            cancelled
                .get("error")
                .and_then(|error| error.get("code"))
                .and_then(JsonValue::as_str),
            Some("E_CANCELLED")
        );
    }

    #[test]
    fn every_catalog_entry_has_the_complete_v1_descriptor_shape() {
        let catalog = parse_json(&list_methods()).unwrap();
        let methods = catalog
            .get("methods")
            .and_then(JsonValue::as_array)
            .unwrap();
        let mut ids = HashSet::new();
        let mut implemented = 0usize;
        let mut planned = 0usize;
        let mut p1 = 0usize;
        let mut p2 = 0usize;
        for method in methods {
            for key in [
                "id",
                "tier",
                "family",
                "priority",
                "title_id",
                "title_en",
                "description_id",
                "description_en",
                "status",
                "profiles_supported",
                "slots",
                "options",
                "references",
                "supports_canvas",
            ] {
                assert!(method.get(key).is_some(), "catalog method is missing {key}");
            }
            let id = method.get("id").and_then(JsonValue::as_str).unwrap();
            assert!(ids.insert(id), "duplicate catalog method ID: {id}");
            match method.get("priority").and_then(JsonValue::as_str) {
                Some("P1") => p1 += 1,
                Some("P2") => p2 += 1,
                other => panic!("invalid catalog priority: {other:?}"),
            }
            match method.get("status").and_then(JsonValue::as_str) {
                Some("implemented") => implemented += 1,
                Some("planned") => planned += 1,
                other => panic!("invalid method status: {other:?}"),
            }
            for slot in method.get("slots").and_then(JsonValue::as_array).unwrap() {
                for key in [
                    "key", "label_id", "label_en", "accepts", "min", "max", "required",
                ] {
                    assert!(
                        slot.get(key).is_some(),
                        "slot is missing {key} for method {id}"
                    );
                }
            }
        }
        assert_eq!(methods.len(), 283);
        assert_eq!(ids.len(), 283);
        assert_eq!(p1, 122);
        assert_eq!(p2, 161);
        assert_eq!(implemented, 31);
        assert_eq!(planned, 252);
    }

    #[test]
    fn registered_dataset_rows_and_profiles_obey_the_contract_shapes() {
        let session = new_session();
        let info = parse_json(&session.register_dataset(demo_dataset()).unwrap()).unwrap();
        assert_eq!(info.get("n_rows").and_then(JsonValue::as_u64), Some(4));
        assert_eq!(
            info.get("can_undo").and_then(JsonValue::as_bool),
            Some(false)
        );
        let rows = parse_json(&session.dataset_rows("d1", 1, 2, &[0, 2]).unwrap()).unwrap();
        assert_eq!(rows.get("offset").and_then(JsonValue::as_u64), Some(1));
        assert_eq!(rows.get("row_count").and_then(JsonValue::as_u64), Some(2));
        let missing_rows = parse_json(&session.dataset_rows("d1", 3, 1, &[2]).unwrap()).unwrap();
        let missing_column = &missing_rows
            .get("columns")
            .and_then(JsonValue::as_array)
            .unwrap()[0];
        assert!(matches!(
            missing_column
                .get("values")
                .and_then(JsonValue::as_array)
                .unwrap()[0],
            JsonValue::Null
        ));
        assert_eq!(
            missing_column
                .get("user_missing_flags")
                .and_then(JsonValue::as_array)
                .unwrap()[0]
                .as_bool(),
            Some(false)
        );
        let profile = parse_json(&session.dataset_column_profile("d1", 2).unwrap()).unwrap();
        assert_eq!(profile.get("n_unique").and_then(JsonValue::as_u64), Some(2));
        assert_eq!(
            profile.get("missing_count").and_then(JsonValue::as_u64),
            Some(1)
        );
    }

    #[test]
    fn column_profile_and_table_exports_match_the_v1_fixture() {
        let fixture = parse_json(include_str!("../tests/fixtures/profile-export-v1.json")).unwrap();
        let score = Column::new(
            "score",
            ColumnData::F64(vec![Some(1.0), None, Some(3.0), Some(99.0)]),
        )
        .unwrap()
        .with_user_missing(vec![Value::F64(99.0)])
        .unwrap();
        let group = Column::new(
            "group",
            ColumnData::Str(vec![
                Some("red".to_owned()),
                Some("blue".to_owned()),
                Some("red".to_owned()),
                None,
            ]),
        )
        .unwrap()
        .with_user_missing(vec![Value::Str("blue".to_owned())])
        .unwrap();
        let dataset = Dataset::new("profile-v1", "Profile fixture", 4, vec![score, group]).unwrap();
        let session = new_session();
        session.register_dataset(dataset).unwrap();

        let expected_profiles = fixture.get("profile").unwrap();
        for (column_index, key) in [(0, "score"), (1, "group")] {
            let profile = parse_json(
                &session
                    .dataset_column_profile("profile-v1", column_index)
                    .unwrap(),
            )
            .unwrap();
            assert_eq!(
                &profile,
                expected_profiles.get(key).unwrap(),
                "profile shape/value drift for {key}"
            );
        }

        let table = r#"{
            "columns": [
                {"key":"value","label":"Nilai, Δ","align":"right","format":"text","decimals":0},
                {"key":"name","label":"東京","align":"left","format":"text","decimals":0}
            ],
            "rows": [["a,b","café"],["<script>","x\"y"]]
        }"#;
        let expected_exports = fixture.get("exports").unwrap();
        for (format, key) in [
            ("csv", "csv"),
            ("html", "html"),
            ("latex_booktabs", "latex_booktabs"),
        ] {
            let exported = parse_json(&session.export_table(table, format).unwrap()).unwrap();
            assert_eq!(
                &exported,
                expected_exports.get(key).unwrap(),
                "export envelope/content drift for {format}"
            );
        }

        let error_codes = fixture.get("errors").unwrap();
        let unsupported =
            parse_json(&session.export_table(table, "pdf").unwrap_err().error_json).unwrap();
        assert_eq!(
            unsupported.get("code"),
            error_codes.get("unsupported_format")
        );
        let invalid = parse_json(
            &session
                .export_table(r#"{"columns":[{"key":"value"}],"rows":[[1,2]]}"#, "csv")
                .unwrap_err()
                .error_json,
        )
        .unwrap();
        assert_eq!(invalid.get("code"), error_codes.get("invalid_table"));
    }

    #[test]
    fn dataset_mutation_json_is_typed_atomic_and_reversible() {
        let session = new_session();
        session.register_dataset(demo_dataset()).unwrap();

        let measure = parse_json(
            &session
                .dataset_apply(
                    "d1",
                    r#"{"op":"set_measure","column":"group","measure":"ordinal"}"#,
                )
                .unwrap(),
        )
        .unwrap();
        assert_eq!(measure.get("revision").and_then(JsonValue::as_u64), Some(1));
        assert_eq!(
            measure.get("can_undo").and_then(JsonValue::as_bool),
            Some(true)
        );
        assert_eq!(
            measure
                .get("columns")
                .and_then(JsonValue::as_array)
                .unwrap()[2]
                .get("measure")
                .and_then(JsonValue::as_str),
            Some("ordinal")
        );

        let labels = parse_json(
            &session
                .dataset_apply(
                    "d1",
                    r#"{"op":"set_value_labels","column":"group","labels":{"A":"Control","B":"Treatment"}}"#,
                )
                .unwrap(),
        )
        .unwrap();
        assert_eq!(labels.get("revision").and_then(JsonValue::as_u64), Some(2));

        let user_missing = parse_json(
            &session
                .dataset_apply(
                    "d1",
                    r#"{"op":"set_user_missing","column":"x","values":[4.0]}"#,
                )
                .unwrap(),
        )
        .unwrap();
        assert_eq!(
            user_missing.get("revision").and_then(JsonValue::as_u64),
            Some(3)
        );
        assert_eq!(
            user_missing
                .get("columns")
                .and_then(JsonValue::as_array)
                .unwrap()[0]
                .get("n_missing")
                .and_then(JsonValue::as_u64),
            Some(1)
        );

        let edited = parse_json(
            &session
                .dataset_apply(
                    "d1",
                    r#"{"op":"edit_cell","column":"x","row":0,"value":5.0}"#,
                )
                .unwrap(),
        )
        .unwrap();
        assert_eq!(edited.get("revision").and_then(JsonValue::as_u64), Some(4));

        let renamed = parse_json(
            &session
                .dataset_apply(
                    "d1",
                    r#"{"op":"rename","column":"group","new_name":"cohort"}"#,
                )
                .unwrap(),
        )
        .unwrap();
        assert_eq!(renamed.get("revision").and_then(JsonValue::as_u64), Some(5));
        let dropped = parse_json(
            &session
                .dataset_apply("d1", r#"{"op":"drop_column","column":"cohort"}"#)
                .unwrap(),
        )
        .unwrap();
        assert_eq!(dropped.get("revision").and_then(JsonValue::as_u64), Some(6));
        assert_eq!(dropped.get("n_cols").and_then(JsonValue::as_u64), Some(2));

        let restored = parse_json(&session.dataset_undo("d1").unwrap()).unwrap();
        assert_eq!(
            restored.get("revision").and_then(JsonValue::as_u64),
            Some(7)
        );
        assert_eq!(
            restored.get("can_redo").and_then(JsonValue::as_bool),
            Some(true)
        );
        assert_eq!(
            restored
                .get("columns")
                .and_then(JsonValue::as_array)
                .unwrap()[2]
                .get("name")
                .and_then(JsonValue::as_str),
            Some("cohort")
        );
        let unrenamed = parse_json(&session.dataset_undo("d1").unwrap()).unwrap();
        assert_eq!(
            unrenamed.get("revision").and_then(JsonValue::as_u64),
            Some(8)
        );
        assert_eq!(
            unrenamed
                .get("columns")
                .and_then(JsonValue::as_array)
                .unwrap()[2]
                .get("name")
                .and_then(JsonValue::as_str),
            Some("group")
        );

        let wrong_type = session
            .dataset_apply(
                "d1",
                r#"{"op":"set_user_missing","column":"x","values":["four"]}"#,
            )
            .unwrap_err();
        assert_eq!(
            parse_json(&wrong_type.error_json)
                .unwrap()
                .get("code")
                .and_then(JsonValue::as_str),
            Some("E_TYPE_MISMATCH")
        );
        let unknown_field = session
            .dataset_apply(
                "d1",
                r#"{"op":"set_measure","column":"group","measure":"scale","silently_ignore":true}"#,
            )
            .unwrap_err();
        assert_eq!(
            parse_json(&unknown_field.error_json)
                .unwrap()
                .get("code")
                .and_then(JsonValue::as_str),
            Some("E_INVALID_REQUEST")
        );
        assert_eq!(
            parse_json(&session.dataset_rows("d1", 0, 1, &[0]).unwrap())
                .unwrap()
                .get("revision")
                .and_then(JsonValue::as_u64),
            Some(8),
            "failed operations must not advance the revision"
        );
    }

    #[test]
    fn recode_adds_a_typed_column_and_is_undoable_and_redoable() {
        let session = new_session();
        session.register_dataset(demo_dataset()).unwrap();
        let applied = parse_json(
            &session
                .dataset_apply(
                    "d1",
                    r#"{"op":"recode","column":"group","new_column":"group_code","target_type":"i64","rules":[{"from":"A","to":10},{"from":"B","to":20}],"otherwise":"missing"}"#,
                )
                .unwrap(),
        )
        .unwrap();
        assert_eq!(applied.get("revision").and_then(JsonValue::as_u64), Some(1));
        assert_eq!(applied.get("n_cols").and_then(JsonValue::as_u64), Some(4));
        let code_column = &applied
            .get("columns")
            .and_then(JsonValue::as_array)
            .unwrap()[3];
        assert_eq!(
            code_column.get("name").and_then(JsonValue::as_str),
            Some("group_code")
        );
        assert_eq!(
            code_column.get("dtype").and_then(JsonValue::as_str),
            Some("i64")
        );
        assert_eq!(
            code_column.get("measure").and_then(JsonValue::as_str),
            Some("scale")
        );
        assert_eq!(
            code_column
                .get("value_labels")
                .and_then(JsonValue::as_object)
                .unwrap()
                .len(),
            0
        );
        assert_eq!(
            code_column
                .get("user_missing")
                .and_then(JsonValue::as_array)
                .unwrap()
                .len(),
            0
        );
        assert_eq!(
            code_column.get("n_missing").and_then(JsonValue::as_u64),
            Some(1)
        );
        let rows = parse_json(&session.dataset_rows("d1", 0, 4, &[3]).unwrap()).unwrap();
        let code = &rows.get("columns").and_then(JsonValue::as_array).unwrap()[0];
        assert_eq!(
            code.get("values")
                .and_then(JsonValue::as_array)
                .unwrap()
                .iter()
                .map(JsonValue::as_i64)
                .collect::<Vec<_>>(),
            vec![Some(10), Some(10), Some(20), None]
        );
        assert_eq!(
            code.get("user_missing_flags")
                .and_then(JsonValue::as_array)
                .unwrap()
                .iter()
                .map(JsonValue::as_bool)
                .collect::<Vec<_>>(),
            vec![Some(false); 4]
        );

        let undone = parse_json(&session.dataset_undo("d1").unwrap()).unwrap();
        assert_eq!(undone.get("revision").and_then(JsonValue::as_u64), Some(2));
        assert_eq!(undone.get("n_cols").and_then(JsonValue::as_u64), Some(3));
        assert_eq!(
            undone.get("can_redo").and_then(JsonValue::as_bool),
            Some(true)
        );
        let redone = parse_json(&session.dataset_redo("d1").unwrap()).unwrap();
        assert_eq!(redone.get("revision").and_then(JsonValue::as_u64), Some(3));
        assert_eq!(redone.get("n_cols").and_then(JsonValue::as_u64), Some(4));
        let rows_after_redo = parse_json(&session.dataset_rows("d1", 0, 4, &[3]).unwrap()).unwrap();
        assert_eq!(
            rows_after_redo.get("columns"),
            rows.get("columns"),
            "redo restores the recoded values even though the revision advances"
        );
        assert_eq!(
            rows_after_redo.get("revision").and_then(JsonValue::as_u64),
            Some(3)
        );
    }

    #[test]
    fn recode_supports_each_declared_storage_type_without_coercion() {
        let session = new_session();
        session.register_dataset(demo_dataset()).unwrap();
        let cases = [
            ("f64", "1.5", JsonValue::Number("1.5".to_owned())),
            ("i64", "2", JsonValue::Number("2".to_owned())),
            ("str", "\"mapped\"", JsonValue::string("mapped")),
            ("bool", "true", JsonValue::Boolean(true)),
            ("date", "3", JsonValue::Number("3".to_owned())),
            ("datetime", "1234", JsonValue::Number("1234".to_owned())),
        ];
        for (index, (target_type, target_json, expected)) in cases.into_iter().enumerate() {
            let new_column = format!("recode_{index}");
            let request = format!(
                r#"{{"op":"recode","column":"group","new_column":"{new_column}","target_type":"{target_type}","rules":[{{"from":"A","to":{target_json}}}],"otherwise":"missing"}}"#
            );
            let info = parse_json(&session.dataset_apply("d1", &request).unwrap()).unwrap();
            let column_info =
                &info.get("columns").and_then(JsonValue::as_array).unwrap()[index + 3];
            assert_eq!(
                column_info.get("dtype").and_then(JsonValue::as_str),
                Some(target_type)
            );
            let rows = parse_json(
                &session
                    .dataset_rows("d1", 0, 1, &[(index + 3) as u32])
                    .unwrap(),
            )
            .unwrap();
            assert_eq!(
                rows.get("columns").and_then(JsonValue::as_array).unwrap()[0]
                    .get("values")
                    .and_then(JsonValue::as_array)
                    .unwrap()[0],
                expected,
                "recode target type {target_type} must preserve its JSON value type"
            );
        }
    }

    #[test]
    fn recode_matches_typed_sources_without_cross_type_coercion() {
        let dataset = Dataset::new(
            "recode.typed",
            "Typed recode",
            4,
            vec![
                Column::new(
                    "float_source",
                    ColumnData::F64(vec![Some(1.5), Some(-0.0), Some(2.5), None]),
                )
                .unwrap(),
                Column::new(
                    "integer_source",
                    ColumnData::I64(vec![Some(1), Some(2), Some(-9), None]),
                )
                .unwrap(),
                Column::new(
                    "text_source",
                    ColumnData::Str(vec![
                        Some("A".to_owned()),
                        Some("B".to_owned()),
                        Some("C".to_owned()),
                        None,
                    ]),
                )
                .unwrap(),
                Column::new(
                    "boolean_source",
                    ColumnData::Bool(vec![Some(true), Some(false), Some(true), None]),
                )
                .unwrap(),
                Column::new(
                    "date_source",
                    ColumnData::Date(vec![Some(10), Some(11), Some(-1), None]),
                )
                .unwrap(),
                Column::new(
                    "datetime_source",
                    ColumnData::DateTime(vec![Some(1000), Some(2000), Some(-1), None]),
                )
                .unwrap(),
            ],
        )
        .unwrap();
        let session = new_session();
        session.register_dataset(dataset).unwrap();
        let cases = [
            (
                "float_source",
                "0.0",
                "str",
                "\"zero\"",
                JsonValue::string("zero"),
            ),
            (
                "integer_source",
                "2",
                "bool",
                "true",
                JsonValue::Boolean(true),
            ),
            (
                "text_source",
                "\"B\"",
                "date",
                "3",
                JsonValue::Number("3".to_owned()),
            ),
            (
                "boolean_source",
                "false",
                "datetime",
                "1234",
                JsonValue::Number("1234".to_owned()),
            ),
            (
                "date_source",
                "11",
                "i64",
                "42",
                JsonValue::Number("42".to_owned()),
            ),
            (
                "datetime_source",
                "2000",
                "f64",
                "2.5",
                JsonValue::Number("2.5".to_owned()),
            ),
        ];
        for (index, (source, from_json, target_type, to_json, expected)) in
            cases.into_iter().enumerate()
        {
            let new_column = format!("typed_recode_{index}");
            let request = format!(
                r#"{{"op":"recode","column":"{source}","new_column":"{new_column}","target_type":"{target_type}","rules":[{{"from":{from_json},"to":{to_json}}}],"otherwise":"missing"}}"#
            );
            session.dataset_apply("recode.typed", &request).unwrap();
            let rows = parse_json(
                &session
                    .dataset_rows("recode.typed", 0, 2, &[(index + 6) as u32])
                    .unwrap(),
            )
            .unwrap();
            assert_eq!(
                rows.get("columns").and_then(JsonValue::as_array).unwrap()[0]
                    .get("values")
                    .and_then(JsonValue::as_array)
                    .unwrap()[1],
                expected,
                "typed source {source} must match its exact from value"
            );
        }
    }

    #[test]
    fn recode_fallbacks_and_explicit_user_missing_rules_are_preserved() {
        let code = Column::new(
            "code",
            ColumnData::I64(vec![Some(1), Some(2), Some(99), None]),
        )
        .unwrap()
        .with_user_missing(vec![Value::I64(99)])
        .unwrap();
        let dataset = Dataset::new("recode.missing", "Recode missing", 4, vec![code]).unwrap();
        let session = new_session();
        session.register_dataset(dataset).unwrap();

        session
            .dataset_apply(
                "recode.missing",
                r#"{"op":"recode","column":"code","new_column":"only_one","target_type":"i64","rules":[{"from":1,"to":10}],"otherwise":"missing"}"#,
            )
            .unwrap();
        let only_one =
            parse_json(&session.dataset_rows("recode.missing", 0, 4, &[1]).unwrap()).unwrap();
        assert_eq!(
            only_one
                .get("columns")
                .and_then(JsonValue::as_array)
                .unwrap()[0]
                .get("values")
                .and_then(JsonValue::as_array)
                .unwrap()
                .iter()
                .map(JsonValue::as_i64)
                .collect::<Vec<_>>(),
            vec![Some(10), None, None, None]
        );

        session
            .dataset_apply(
                "recode.missing",
                r#"{"op":"recode","column":"code","new_column":"keep_copy","target_type":"i64","rules":[{"from":1,"to":10}],"otherwise":"keep"}"#,
            )
            .unwrap();
        let keep_copy =
            parse_json(&session.dataset_rows("recode.missing", 0, 4, &[2]).unwrap()).unwrap();
        let kept = &keep_copy
            .get("columns")
            .and_then(JsonValue::as_array)
            .unwrap()[0];
        assert_eq!(
            kept.get("values")
                .and_then(JsonValue::as_array)
                .unwrap()
                .iter()
                .map(JsonValue::as_i64)
                .collect::<Vec<_>>(),
            vec![Some(10), Some(2), Some(99), None]
        );
        assert_eq!(
            kept.get("user_missing_flags")
                .and_then(JsonValue::as_array)
                .unwrap()
                .iter()
                .map(JsonValue::as_bool)
                .collect::<Vec<_>>(),
            vec![Some(false), Some(false), Some(true), Some(false)]
        );

        session
            .dataset_apply(
                "recode.missing",
                r#"{"op":"recode","column":"code","new_column":"mapped_missing","target_type":"i64","rules":[{"from":99,"to":0}],"otherwise":"keep"}"#,
            )
            .unwrap();
        let mapped_missing =
            parse_json(&session.dataset_rows("recode.missing", 0, 4, &[3]).unwrap()).unwrap();
        let mapped = &mapped_missing
            .get("columns")
            .and_then(JsonValue::as_array)
            .unwrap()[0];
        assert_eq!(
            mapped
                .get("values")
                .and_then(JsonValue::as_array)
                .unwrap()
                .iter()
                .map(JsonValue::as_i64)
                .collect::<Vec<_>>(),
            vec![Some(1), Some(2), Some(0), None]
        );
        assert_eq!(
            mapped
                .get("user_missing_flags")
                .and_then(JsonValue::as_array)
                .unwrap()
                .iter()
                .map(JsonValue::as_bool)
                .collect::<Vec<_>>(),
            vec![Some(false); 4]
        );
        let mapped_info = parse_json(&session.dataset_info("recode.missing").unwrap()).unwrap();
        assert_eq!(
            mapped_info
                .get("columns")
                .and_then(JsonValue::as_array)
                .unwrap()[3]
                .get("n_missing")
                .and_then(JsonValue::as_u64),
            Some(1),
            "an explicitly recoded user-missing code becomes an ordinary output value"
        );

        session
            .dataset_apply(
                "recode.missing",
                r#"{"op":"recode","column":"code","new_column":"explicit_null","target_type":"i64","rules":[{"from":2,"to":null}],"otherwise":"keep"}"#,
            )
            .unwrap();
        let explicit_null =
            parse_json(&session.dataset_rows("recode.missing", 0, 4, &[4]).unwrap()).unwrap();
        let null_values = explicit_null
            .get("columns")
            .and_then(JsonValue::as_array)
            .unwrap()[0]
            .get("values")
            .and_then(JsonValue::as_array)
            .unwrap();
        assert_eq!(
            null_values
                .iter()
                .map(JsonValue::as_i64)
                .collect::<Vec<_>>(),
            vec![Some(1), None, Some(99), None]
        );
        assert_eq!(null_values[1], JsonValue::Null);
        assert_eq!(
            explicit_null
                .get("columns")
                .and_then(JsonValue::as_array)
                .unwrap()[0]
                .get("user_missing_flags")
                .and_then(JsonValue::as_array)
                .unwrap()
                .iter()
                .map(JsonValue::as_bool)
                .collect::<Vec<_>>(),
            vec![Some(false), Some(false), Some(true), Some(false)]
        );

        session
            .dataset_apply(
                "recode.missing",
                r#"{"op":"recode","column":"code","new_column":"missing_to_null","target_type":"i64","rules":[{"from":99,"to":null}],"otherwise":"keep"}"#,
            )
            .unwrap();
        let missing_to_null =
            parse_json(&session.dataset_rows("recode.missing", 0, 4, &[5]).unwrap()).unwrap();
        assert_eq!(
            missing_to_null
                .get("columns")
                .and_then(JsonValue::as_array)
                .unwrap()[0]
                .get("user_missing_flags")
                .and_then(JsonValue::as_array)
                .unwrap()
                .iter()
                .map(JsonValue::as_bool)
                .collect::<Vec<_>>(),
            vec![Some(false); 4]
        );
    }

    #[test]
    fn invalid_recode_rules_fail_without_mutating_dataset_or_revision() {
        let session = new_session();
        session.register_dataset(demo_dataset()).unwrap();
        let before_info = parse_json(&session.dataset_info("d1").unwrap()).unwrap();
        let before_rows = parse_json(&session.dataset_rows("d1", 0, 4, &[]).unwrap()).unwrap();
        let mut invalid_requests = vec![
            (
                r#"{"op":"recode","column":"group","new_column":"bad","target_type":"i64","rules":[],"otherwise":"missing"}"#.to_owned(),
                "E_INVALID_REQUEST",
            ),
            (
                r#"{"op":"recode","column":"group","new_column":"bad","target_type":"i64","rules":[{"from":"A","to":1},{"from":"A","to":2}],"otherwise":"missing"}"#.to_owned(),
                "E_INVALID_REQUEST",
            ),
            (
                r#"{"op":"recode","column":"group","new_column":"bad","target_type":"i64","rules":[{"from":1,"to":1}],"otherwise":"missing"}"#.to_owned(),
                "E_TYPE_MISMATCH",
            ),
            (
                r#"{"op":"recode","column":"group","new_column":"bad","target_type":"i64","rules":[{"from":"A","to":"one"}],"otherwise":"missing"}"#.to_owned(),
                "E_TYPE_MISMATCH",
            ),
            (
                r#"{"op":"recode","column":"group","new_column":"bad","target_type":"i64","rules":[{"from":"A","to":1}],"otherwise":"keep"}"#.to_owned(),
                "E_INVALID_REQUEST",
            ),
            (
                r#"{"op":"recode","column":"group","new_column":"bad","target_type":"mystery","rules":[{"from":"A","to":1}],"otherwise":"missing"}"#.to_owned(),
                "E_INVALID_REQUEST",
            ),
            (
                r#"{"op":"recode","column":"group","new_column":"bad","target_type":"i64","rules":[{"from":"A"}],"otherwise":"missing"}"#.to_owned(),
                "E_INVALID_REQUEST",
            ),
            (
                r#"{"op":"recode","column":"group","new_column":"bad","target_type":"i64","rules":[{"from":"A","to":1}],"otherwise":"missing","ignored":true}"#.to_owned(),
                "E_INVALID_REQUEST",
            ),
            (
                r#"{"op":"recode","column":"group","new_column":"bad","target_type":"i64","rules":[{"from":"A","to":1},{"from":"a","to":2}],"otherwise":"invalid"}"#.to_owned(),
                "E_INVALID_REQUEST",
            ),
            (
                r#"{"op":"recode","column":"group","new_column":" ","target_type":"i64","rules":[{"from":"A","to":1}],"otherwise":"missing"}"#.to_owned(),
                "E_INVALID_REQUEST",
            ),
            (
                r#"{"op":"recode","column":"group","new_column":"x","target_type":"i64","rules":[{"from":"A","to":1}],"otherwise":"missing"}"#.to_owned(),
                "E_INVALID_REQUEST",
            ),
            (
                r#"{"op":"recode","column":"group","new_column":"bad","target_type":"i64","rules":[{"from":null,"to":1}],"otherwise":"missing"}"#.to_owned(),
                "E_TYPE_MISMATCH",
            ),
        ];
        let too_many_rules = (0..=MAX_RECODE_RULES)
            .map(|value| format!(r#"{{"from":"v{value}","to":{value}}}"#))
            .collect::<Vec<_>>()
            .join(",");
        invalid_requests.push((
            format!(
                r#"{{"op":"recode","column":"group","new_column":"bad","target_type":"i64","rules":[{too_many_rules}],"otherwise":"missing"}}"#
            ),
            "E_INVALID_REQUEST",
        ));
        let negative_zero_rules = r#"{"op":"recode","column":"x","new_column":"bad","target_type":"f64","rules":[{"from":0.0,"to":1.0},{"from":-0.0,"to":2.0}],"otherwise":"missing"}"#;
        invalid_requests.push((negative_zero_rules.to_owned(), "E_INVALID_REQUEST"));

        for (request, expected_code) in invalid_requests {
            let error = session.dataset_apply("d1", &request).unwrap_err();
            assert_eq!(
                parse_json(&error.error_json)
                    .unwrap()
                    .get("code")
                    .and_then(JsonValue::as_str),
                Some(expected_code),
                "request should reject atomically: {request}"
            );
            assert_eq!(
                parse_json(&session.dataset_info("d1").unwrap()).unwrap(),
                before_info,
                "invalid recode must not mutate metadata or revision"
            );
            assert_eq!(
                parse_json(&session.dataset_rows("d1", 0, 4, &[]).unwrap()).unwrap(),
                before_rows,
                "invalid recode must not mutate cell data"
            );
        }

        let max_rules = (0..MAX_RECODE_RULES)
            .map(|value| format!(r#"{{"from":"v{value}","to":{value}}}"#))
            .collect::<Vec<_>>()
            .join(",");
        let request = format!(
            r#"{{"op":"recode","column":"group","new_column":"max_rules","target_type":"i64","rules":[{max_rules}],"otherwise":"missing"}}"#
        );
        let accepted = parse_json(&session.dataset_apply("d1", &request).unwrap()).unwrap();
        assert_eq!(
            accepted.get("revision").and_then(JsonValue::as_u64),
            Some(1)
        );
        assert_eq!(accepted.get("n_cols").and_then(JsonValue::as_u64), Some(4));
        assert_eq!(
            accepted
                .get("columns")
                .and_then(JsonValue::as_array)
                .unwrap()[3]
                .get("n_missing")
                .and_then(JsonValue::as_u64),
            Some(4)
        );
    }

    #[test]
    fn session_mutation_history_is_bounded_and_keeps_revisions_monotonic() {
        let session = new_session();
        session.register_dataset(demo_dataset()).unwrap();
        let first = parse_json(
            &session
                .dataset_apply(
                    "d1",
                    r#"{"op":"set_measure","column":"group","measure":"ordinal"}"#,
                )
                .unwrap(),
        )
        .unwrap();
        assert_eq!(first.get("revision").and_then(JsonValue::as_u64), Some(1));

        for version in 0..32 {
            let operation = format!(
                r#"{{"op":"set_value_labels","column":"group","labels":{{"A":"version {version}"}}}}"#
            );
            let info = parse_json(&session.dataset_apply("d1", &operation).unwrap()).unwrap();
            assert_eq!(
                info.get("revision").and_then(JsonValue::as_u64),
                Some(version as u64 + 2)
            );
        }

        for expected_revision in 34..=65 {
            let info = parse_json(&session.dataset_undo("d1").unwrap()).unwrap();
            assert_eq!(
                info.get("revision").and_then(JsonValue::as_u64),
                Some(expected_revision)
            );
        }
        let oldest_retained_state = parse_json(&session.dataset_info("d1").unwrap()).unwrap();
        assert_eq!(
            oldest_retained_state
                .get("can_undo")
                .and_then(JsonValue::as_bool),
            Some(false)
        );
        assert_eq!(
            oldest_retained_state
                .get("can_redo")
                .and_then(JsonValue::as_bool),
            Some(true)
        );
        let group = &oldest_retained_state
            .get("columns")
            .and_then(JsonValue::as_array)
            .unwrap()[2];
        assert_eq!(
            group.get("measure").and_then(JsonValue::as_str),
            Some("ordinal")
        );
        assert!(group
            .get("value_labels")
            .and_then(JsonValue::as_object)
            .unwrap()
            .is_empty());
        let unavailable_undo = session.dataset_undo("d1").unwrap_err();
        assert_eq!(
            parse_json(&unavailable_undo.error_json)
                .unwrap()
                .get("code")
                .and_then(JsonValue::as_str),
            Some("E_INVALID_REQUEST")
        );
        assert_eq!(
            parse_json(&session.dataset_info("d1").unwrap()).unwrap(),
            oldest_retained_state,
            "an exhausted undo stack must not change the live dataset or revision"
        );

        for expected_revision in 66..=97 {
            let info = parse_json(&session.dataset_redo("d1").unwrap()).unwrap();
            assert_eq!(
                info.get("revision").and_then(JsonValue::as_u64),
                Some(expected_revision)
            );
        }
        let newest_state = parse_json(&session.dataset_info("d1").unwrap()).unwrap();
        assert_eq!(
            newest_state.get("revision").and_then(JsonValue::as_u64),
            Some(97)
        );
        assert_eq!(
            newest_state.get("can_undo").and_then(JsonValue::as_bool),
            Some(true)
        );
        assert_eq!(
            newest_state.get("can_redo").and_then(JsonValue::as_bool),
            Some(false)
        );
        let group = &newest_state
            .get("columns")
            .and_then(JsonValue::as_array)
            .unwrap()[2];
        assert_eq!(
            group
                .get("value_labels")
                .and_then(|labels| labels.get("A"))
                .and_then(JsonValue::as_str),
            Some("version 31")
        );
        let unavailable_redo = session.dataset_redo("d1").unwrap_err();
        assert_eq!(
            parse_json(&unavailable_redo.error_json)
                .unwrap()
                .get("code")
                .and_then(JsonValue::as_str),
            Some("E_INVALID_REQUEST")
        );
        assert_eq!(
            parse_json(&session.dataset_info("d1").unwrap()).unwrap(),
            newest_state,
            "an exhausted redo stack must not change the live dataset or revision"
        );
    }

    #[test]
    fn method_job_returns_stable_result_and_human_readable_error_json() {
        let session = new_session();
        session.register_dataset(demo_dataset()).unwrap();
        let request = r#"{"contract":"1.0","method_id":"general.descriptives.summary","dataset_id":"d1","profile":"neutral","roles":{"variables":["x"]},"options":{},"seed":10}"#;
        let job = session.run_method(request).unwrap();
        let poll = await_job(&job);
        assert_eq!(
            poll.get("state").and_then(JsonValue::as_str),
            Some("succeeded")
        );
        let result = poll.get("result").unwrap();
        for key in [
            "contract",
            "method_id",
            "profile",
            "seed",
            "engine_version",
            "options_effective",
            "warnings",
            "blocks",
            "references",
        ] {
            assert!(result.get(key).is_some(), "result is missing {key}");
        }
        assert_eq!(
            result.get("method_id").and_then(JsonValue::as_str),
            Some("general.descriptives.summary")
        );
        assert_eq!(job.poll(), job.poll());

        let lilliefors = r#"{"contract":"1.0","method_id":"general.assumptions.ks_lilliefors","dataset_id":"d1","profile":"neutral","roles":{"variables":["x"]},"options":{},"seed":10}"#;
        let succeeded = await_job(&session.run_method(lilliefors).unwrap());
        assert_eq!(
            succeeded.get("state").and_then(JsonValue::as_str),
            Some("succeeded")
        );
        let result = succeeded.get("result").unwrap();
        assert_eq!(
            result.get("method_id").and_then(JsonValue::as_str),
            Some("general.assumptions.ks_lilliefors")
        );
    }

    #[test]
    fn dataset_sort_reorders_rows_stably_and_round_trips_through_undo_redo() {
        let session = new_session();
        session.register_dataset(demo_dataset()).unwrap();

        let invalid = session
            .dataset_apply("d1", r#"{"op":"sort","column":"x","direction":"down"}"#)
            .unwrap_err();
        assert_eq!(
            parse_json(&invalid.error_json)
                .unwrap()
                .get("code")
                .and_then(JsonValue::as_str),
            Some("E_INVALID_REQUEST")
        );
        assert_eq!(
            parse_json(&session.dataset_info("d1").unwrap())
                .unwrap()
                .get("revision")
                .and_then(JsonValue::as_u64),
            Some(0)
        );

        let initial_rows = parse_json(&session.dataset_rows("d1", 0, 4, &[0, 1]).unwrap()).unwrap();
        let initial_columns = initial_rows.get("columns").unwrap().clone();
        let applied = parse_json(
            &session
                .dataset_apply("d1", r#"{"op":"sort","column":"x","direction":"desc"}"#)
                .unwrap(),
        )
        .unwrap();
        assert_eq!(applied.get("revision").and_then(JsonValue::as_u64), Some(1));

        let sorted_rows = parse_json(&session.dataset_rows("d1", 0, 4, &[0, 1]).unwrap()).unwrap();
        let sorted_columns_snapshot = sorted_rows.get("columns").unwrap().clone();
        let sorted_columns = sorted_rows
            .get("columns")
            .and_then(JsonValue::as_array)
            .unwrap();
        let sorted_x = sorted_columns[0]
            .get("values")
            .and_then(JsonValue::as_array)
            .unwrap();
        let sorted_y = sorted_columns[1]
            .get("values")
            .and_then(JsonValue::as_array)
            .unwrap();
        assert_eq!(
            sorted_x.iter().map(JsonValue::as_f64).collect::<Vec<_>>(),
            vec![Some(4.0), Some(3.0), Some(2.0), Some(1.0)]
        );
        assert_eq!(
            sorted_y.iter().map(JsonValue::as_f64).collect::<Vec<_>>(),
            vec![Some(7.5), Some(7.0), Some(6.5), Some(6.0)]
        );

        let undone = parse_json(&session.dataset_undo("d1").unwrap()).unwrap();
        assert_eq!(undone.get("revision").and_then(JsonValue::as_u64), Some(2));
        let restored_rows =
            parse_json(&session.dataset_rows("d1", 0, 4, &[0, 1]).unwrap()).unwrap();
        assert_eq!(restored_rows.get("columns"), Some(&initial_columns));

        let redone = parse_json(&session.dataset_redo("d1").unwrap()).unwrap();
        assert_eq!(redone.get("revision").and_then(JsonValue::as_u64), Some(3));
        let redone_rows = parse_json(&session.dataset_rows("d1", 0, 4, &[0, 1]).unwrap()).unwrap();
        assert_eq!(redone_rows.get("columns"), Some(&sorted_columns_snapshot));
    }

    #[test]
    fn dataset_multi_key_sort_parser_is_strict_atomic_and_reversible() {
        let session = new_session();
        session.register_dataset(demo_dataset()).unwrap();
        let initial_info = parse_json(&session.dataset_info("d1").unwrap()).unwrap();
        let initial_rows = parse_json(&session.dataset_rows("d1", 0, 4, &[0, 2]).unwrap()).unwrap();
        let invalid_requests = [
            r#"{"op":"sort_by"}"#,
            r#"{"op":"sort_by","keys":"x"}"#,
            r#"{"op":"sort_by","keys":[]}"#,
            r#"{"op":"sort_by","keys":[{"column":"x","direction":"asc"}]}"#,
            r#"{"op":"sort_by","keys":[null,{"column":"y","direction":"asc"}]}"#,
            r#"{"op":"sort_by","keys":[{"column":" ","direction":"asc"},{"column":"y","direction":"asc"}]}"#,
            r#"{"op":"sort_by","keys":[{"column":"missing","direction":"asc"},{"column":"y","direction":"asc"}]}"#,
            r#"{"op":"sort_by","keys":[{"column":"x","direction":"asc"},{"column":"x","direction":"desc"}]}"#,
            r#"{"op":"sort_by","keys":[{"column":"x","direction":"down"},{"column":"y","direction":"asc"}]}"#,
            r#"{"op":"sort_by","keys":[{"column":"x","direction":"asc","extra":true},{"column":"y","direction":"asc"}]}"#,
            r#"{"op":"sort_by","keys":[{"column":"x","direction":"asc"},{"column":"y","direction":"asc"}],"extra":true}"#,
        ];
        for request in invalid_requests {
            let error = session.dataset_apply("d1", request).unwrap_err();
            assert_eq!(bridge_error_code(&error), "E_INVALID_REQUEST", "{request}");
            assert_eq!(
                parse_json(&session.dataset_info("d1").unwrap()).unwrap(),
                initial_info,
                "invalid sort_by request changed dataset info: {request}"
            );
            assert_eq!(
                parse_json(&session.dataset_rows("d1", 0, 4, &[0, 2]).unwrap()).unwrap(),
                initial_rows,
                "invalid sort_by request changed dataset rows: {request}"
            );
        }
        let too_many = format!(
            "{{\"op\":\"sort_by\",\"keys\":[{}]}}",
            (0..=MAX_SORT_KEYS)
                .map(|_| r#"{"column":"x","direction":"asc"}"#)
                .collect::<Vec<_>>()
                .join(",")
        );
        let error = session.dataset_apply("d1", &too_many).unwrap_err();
        assert_eq!(bridge_error_code(&error), "E_INVALID_REQUEST");
        assert_eq!(
            parse_json(&session.dataset_info("d1").unwrap()).unwrap(),
            initial_info
        );

        let applied = parse_json(
            &session
                .dataset_apply(
                    "d1",
                    r#"{"op":"sort_by","keys":[{"column":"group","direction":"asc"},{"column":"x","direction":"desc"}]}"#,
                )
                .unwrap(),
        )
        .unwrap();
        assert_eq!(applied.get("revision").and_then(JsonValue::as_u64), Some(1));
        let sorted_rows = parse_json(&session.dataset_rows("d1", 0, 4, &[0, 2]).unwrap()).unwrap();
        let columns = sorted_rows
            .get("columns")
            .and_then(JsonValue::as_array)
            .unwrap();
        assert_eq!(
            columns[0]
                .get("values")
                .and_then(JsonValue::as_array)
                .unwrap()
                .iter()
                .map(JsonValue::as_f64)
                .collect::<Vec<_>>(),
            vec![Some(2.0), Some(1.0), Some(3.0), Some(4.0)]
        );
        assert_eq!(
            columns[1]
                .get("values")
                .and_then(JsonValue::as_array)
                .unwrap()
                .iter()
                .map(JsonValue::as_str)
                .collect::<Vec<_>>(),
            vec![Some("A"), Some("A"), Some("B"), None]
        );

        let undone = parse_json(&session.dataset_undo("d1").unwrap()).unwrap();
        assert_eq!(undone.get("revision").and_then(JsonValue::as_u64), Some(2));
        let restored_rows =
            parse_json(&session.dataset_rows("d1", 0, 4, &[0, 2]).unwrap()).unwrap();
        assert_eq!(restored_rows.get("columns"), initial_rows.get("columns"));
        let redone = parse_json(&session.dataset_redo("d1").unwrap()).unwrap();
        assert_eq!(redone.get("revision").and_then(JsonValue::as_u64), Some(3));
        let redone_rows = parse_json(&session.dataset_rows("d1", 0, 4, &[0, 2]).unwrap()).unwrap();
        assert_eq!(redone_rows.get("columns"), sorted_rows.get("columns"));
    }

    #[test]
    fn compute_uses_safe_numeric_expressions_missing_rules_and_reversible_history() {
        let session = new_session();
        let x = Column::new(
            "x",
            ColumnData::F64(vec![Some(1.0), Some(2.0), None, Some(4.0)]),
        )
        .unwrap()
        .with_user_missing(vec![Value::F64(4.0)])
        .unwrap();
        let count = Column::new(
            "count",
            ColumnData::I64(vec![Some(10), Some(20), Some(30), Some(40)]),
        )
        .unwrap();
        let income = Column::new(
            "income total",
            ColumnData::F64(vec![Some(0.5), Some(1.0), Some(1.5), Some(2.0)]),
        )
        .unwrap();
        let dataset = Dataset::new("compute", "Compute test", 4, vec![x, count, income]).unwrap();
        session.register_dataset(dataset).unwrap();

        let info = parse_json(
            &session
                .dataset_apply(
                    "compute",
                    r#"{"op":"compute","new_column":"derived","expression":"ln(x) + `income total` * 2 + count / 10"}"#,
                )
                .unwrap(),
        )
        .unwrap();
        assert_eq!(info.get("revision").and_then(JsonValue::as_u64), Some(1));
        assert_eq!(info.get("n_cols").and_then(JsonValue::as_u64), Some(4));
        let rows = parse_json(&session.dataset_rows("compute", 0, 4, &[3]).unwrap()).unwrap();
        let values = rows.get("columns").and_then(JsonValue::as_array).unwrap()[0]
            .get("values")
            .and_then(JsonValue::as_array)
            .unwrap();
        assert_eq!(values[0].as_f64(), Some(2.0));
        assert!((values[1].as_f64().unwrap() - (2.0 + 2.0 + 2.0_f64.ln())).abs() < 1.0e-12);
        assert_eq!(values[2], JsonValue::Null);
        assert_eq!(values[3], JsonValue::Null);
        assert_eq!(
            rows.get("columns").and_then(JsonValue::as_array).unwrap()[0]
                .get("user_missing_flags")
                .and_then(JsonValue::as_array)
                .unwrap()
                .iter()
                .map(JsonValue::as_bool)
                .collect::<Vec<_>>(),
            vec![Some(false); 4]
        );

        let undone = parse_json(&session.dataset_undo("compute").unwrap()).unwrap();
        assert_eq!(undone.get("revision").and_then(JsonValue::as_u64), Some(2));
        assert_eq!(undone.get("n_cols").and_then(JsonValue::as_u64), Some(3));
        let redone = parse_json(&session.dataset_redo("compute").unwrap()).unwrap();
        assert_eq!(redone.get("revision").and_then(JsonValue::as_u64), Some(3));
        assert_eq!(redone.get("n_cols").and_then(JsonValue::as_u64), Some(4));
        let redone_rows =
            parse_json(&session.dataset_rows("compute", 0, 4, &[3]).unwrap()).unwrap();
        assert_eq!(redone_rows.get("columns"), rows.get("columns"));
    }

    #[test]
    fn compute_supports_escaped_backticks_and_case_insensitive_functions() {
        let session = new_session();
        let column = Column::new("tax`rate", ColumnData::F64(vec![Some(4.0)])).unwrap();
        let dataset = Dataset::new("quoted", "Quoted identifier", 1, vec![column]).unwrap();
        session.register_dataset(dataset).unwrap();
        session
            .dataset_apply(
                "quoted",
                r#"{"op":"compute","new_column":"logged","expression":"LN(ABS(`tax``rate`))"}"#,
            )
            .unwrap();
        let rows = parse_json(&session.dataset_rows("quoted", 0, 1, &[1]).unwrap()).unwrap();
        let value = rows.get("columns").and_then(JsonValue::as_array).unwrap()[0]
            .get("values")
            .and_then(JsonValue::as_array)
            .unwrap()[0]
            .as_f64()
            .unwrap();
        assert!((value - 4.0_f64.ln()).abs() < 1.0e-12);
    }

    #[test]
    fn compute_power_is_right_associative_with_standard_precedence_and_missing_rules() {
        let session = new_session();
        let x = Column::new(
            "x",
            ColumnData::F64(vec![
                Some(2.0),
                Some(-2.0),
                Some(0.0),
                Some(16.0),
                Some(9.0),
                Some(-9.0),
                Some(1.0e308),
                None,
            ]),
        )
        .unwrap()
        .with_user_missing(vec![Value::F64(-9.0)])
        .unwrap();
        session
            .register_dataset(Dataset::new("power", "Power test", 8, vec![x]).unwrap())
            .unwrap();

        for (name, expression) in [
            ("square", "x^2"),
            ("negative_square", "-x^2"),
            ("square_negative", "(-x)^2"),
            ("fractional_power", "x^0.5"),
            ("precedence", "2 + 3 * 2^2"),
            ("right_associative", "2^3^2"),
            ("negative_exponent", "2^-2"),
            ("zero_zero", "0^0"),
            ("zero_negative_exponent", "0^-1"),
        ] {
            let request =
                format!(r#"{{"op":"compute","new_column":"{name}","expression":"{expression}"}}"#);
            session.dataset_apply("power", &request).unwrap();
        }

        let rows = parse_json(
            &session
                .dataset_rows("power", 0, 8, &[1, 2, 3, 4, 5, 6, 7, 8])
                .unwrap(),
        )
        .unwrap();
        let columns = rows.get("columns").and_then(JsonValue::as_array).unwrap();
        let expected = [
            vec![
                Some(4.0),
                Some(4.0),
                Some(0.0),
                Some(256.0),
                Some(81.0),
                None,
                None,
                None,
            ],
            vec![
                Some(-4.0),
                Some(-4.0),
                Some(0.0),
                Some(-256.0),
                Some(-81.0),
                None,
                None,
                None,
            ],
            vec![
                Some(4.0),
                Some(4.0),
                Some(0.0),
                Some(256.0),
                Some(81.0),
                None,
                None,
                None,
            ],
            vec![
                Some(2.0_f64.sqrt()),
                None,
                Some(0.0),
                Some(4.0),
                Some(3.0),
                None,
                Some(1.0e154),
                None,
            ],
            vec![Some(14.0); 8],
            vec![Some(512.0); 8],
            vec![Some(0.25); 8],
            vec![Some(1.0); 8],
            vec![None; 8],
        ];
        for (column, expected_values) in columns.iter().zip(expected) {
            let values = column
                .get("values")
                .and_then(JsonValue::as_array)
                .unwrap()
                .iter()
                .map(JsonValue::as_f64)
                .collect::<Vec<_>>();
            assert_eq!(values.len(), expected_values.len());
            for (actual, expected) in values.iter().zip(expected_values) {
                match (actual, expected) {
                    (Some(actual), Some(expected)) => {
                        let tolerance = 2.0e-15 * expected.abs().max(1.0);
                        assert!((actual - expected).abs() <= tolerance);
                    }
                    (None, None) => {}
                    pair => panic!("unexpected power result: {pair:?}"),
                }
            }
            assert_eq!(
                column
                    .get("user_missing_flags")
                    .and_then(JsonValue::as_array)
                    .unwrap()
                    .iter()
                    .map(JsonValue::as_bool)
                    .collect::<Vec<_>>(),
                vec![Some(false); 8]
            );
        }
        let info = parse_json(&session.dataset_info("power").unwrap()).unwrap();
        assert_eq!(info.get("revision").and_then(JsonValue::as_u64), Some(9));
        assert_eq!(info.get("n_cols").and_then(JsonValue::as_u64), Some(10));
    }

    #[test]
    fn compute_lag_reads_previous_stored_case_and_propagates_missing() {
        let session = new_session();
        let x = Column::new(
            "x",
            ColumnData::F64(vec![
                Some(1.0),
                Some(2.0),
                None,
                Some(4.0),
                Some(99.0),
                Some(6.0),
            ]),
        )
        .unwrap()
        .with_user_missing(vec![Value::F64(99.0)])
        .unwrap();
        let dataset = Dataset::new("lag", "Lag test", 6, vec![x]).unwrap();
        session.register_dataset(dataset).unwrap();

        session
            .dataset_apply(
                "lag",
                r#"{"op":"filter","column":"x","comparison":"gt","value":1.0}"#,
            )
            .unwrap();
        session
            .dataset_apply("lag", r#"{"op":"split","columns":["x"]}"#)
            .unwrap();
        for (new_column, expression) in [
            ("lag_x", "lag(x)"),
            ("lag_expr", "LAG(x + 10)"),
            ("lag_x_2", "lag(x, 2)"),
            ("lag_expr_2", "LAG(x + 10, 2)"),
        ] {
            let request = format!(
                r#"{{"op":"compute","new_column":"{new_column}","expression":"{expression}"}}"#
            );
            session.dataset_apply("lag", &request).unwrap();
        }

        let rows = parse_json(&session.dataset_rows("lag", 0, 6, &[1, 2, 3, 4]).unwrap()).unwrap();
        let columns = rows.get("columns").and_then(JsonValue::as_array).unwrap();
        for (column_index, expected) in [
            (0, vec![None, Some(1.0), Some(2.0), None, Some(4.0), None]),
            (
                1,
                vec![None, Some(11.0), Some(12.0), None, Some(14.0), None],
            ),
            (2, vec![None, None, Some(1.0), Some(2.0), None, Some(4.0)]),
            (
                3,
                vec![None, None, Some(11.0), Some(12.0), None, Some(14.0)],
            ),
        ] {
            let values = columns[column_index]
                .get("values")
                .and_then(JsonValue::as_array)
                .unwrap();
            assert_eq!(
                values.iter().map(JsonValue::as_f64).collect::<Vec<_>>(),
                expected
            );
            assert_eq!(
                columns[column_index]
                    .get("user_missing_flags")
                    .and_then(JsonValue::as_array)
                    .unwrap()
                    .iter()
                    .map(JsonValue::as_bool)
                    .collect::<Vec<_>>(),
                vec![Some(false); 6]
            );
        }

        let info = parse_json(&session.dataset_info("lag").unwrap()).unwrap();
        assert_eq!(info.get("revision").and_then(JsonValue::as_u64), Some(6));
        assert_eq!(info.get("n_cols").and_then(JsonValue::as_u64), Some(5));
        assert_eq!(
            info.get("filter_active").and_then(JsonValue::as_bool),
            Some(true)
        );
        assert_eq!(
            info.get("split_cols")
                .and_then(JsonValue::as_array)
                .unwrap()
                .iter()
                .map(JsonValue::as_u64)
                .collect::<Vec<_>>(),
            vec![Some(0)]
        );
    }

    #[test]
    fn compute_lag_offsets_are_bounded_positive_integer_literals_and_atomic() {
        let session = new_session();
        let dataset = Dataset::new(
            "lag.offset",
            "Lag offset bounds",
            3,
            vec![Column::new("x", ColumnData::F64(vec![Some(1.0), Some(2.0), Some(3.0)])).unwrap()],
        )
        .unwrap();
        session.register_dataset(dataset).unwrap();

        let maximum_offset = super::MAX_COMPUTE_LAG_OFFSET;
        let maximum_request = format!(
            r#"{{"op":"compute","new_column":"maximum_lag","expression":"lag(x, {maximum_offset})"}}"#
        );
        let maximum_result = parse_json(
            &session
                .dataset_apply("lag.offset", &maximum_request)
                .unwrap(),
        )
        .unwrap();
        assert_eq!(
            maximum_result.get("revision").and_then(JsonValue::as_u64),
            Some(1)
        );
        let maximum_rows =
            parse_json(&session.dataset_rows("lag.offset", 0, 3, &[1]).unwrap()).unwrap();
        assert_eq!(
            maximum_rows
                .get("columns")
                .and_then(JsonValue::as_array)
                .unwrap()[0]
                .get("values")
                .and_then(JsonValue::as_array)
                .unwrap()
                .iter()
                .map(JsonValue::as_f64)
                .collect::<Vec<_>>(),
            vec![None, None, None]
        );
        let explicit_one_request =
            r#"{"op":"compute","new_column":"one_lag","expression":"lag(x, 1)"}"#;
        session
            .dataset_apply("lag.offset", explicit_one_request)
            .unwrap();
        let rows_before_invalid =
            parse_json(&session.dataset_rows("lag.offset", 0, 3, &[1, 2]).unwrap()).unwrap();
        assert_eq!(
            rows_before_invalid
                .get("columns")
                .and_then(JsonValue::as_array)
                .unwrap()[1]
                .get("values")
                .and_then(JsonValue::as_array)
                .unwrap()
                .iter()
                .map(JsonValue::as_f64)
                .collect::<Vec<_>>(),
            vec![None, Some(1.0), Some(2.0)]
        );
        let info_before_invalid = parse_json(&session.dataset_info("lag.offset").unwrap()).unwrap();

        let mut invalid_expressions = vec![
            "lag(x, 0)".to_owned(),
            "lag(x, -1)".to_owned(),
            "lag(x, +2)".to_owned(),
            "lag(x, 1.5)".to_owned(),
            "abs(x, 2)".to_owned(),
        ];
        invalid_expressions.push(format!("lag(x, {})", maximum_offset + 1));
        for (index, expression) in invalid_expressions.iter().enumerate() {
            let request = format!(
                r#"{{"op":"compute","new_column":"invalid_{index}","expression":"{expression}"}}"#
            );
            let error = session.dataset_apply("lag.offset", &request).unwrap_err();
            assert_eq!(
                bridge_error_code(&error),
                "E_INVALID_REQUEST",
                "{expression}"
            );
            assert_eq!(
                parse_json(&session.dataset_info("lag.offset").unwrap()).unwrap(),
                info_before_invalid,
                "invalid lag expression mutated dataset info: {expression}"
            );
            assert_eq!(
                parse_json(&session.dataset_rows("lag.offset", 0, 3, &[1, 2]).unwrap()).unwrap(),
                rows_before_invalid,
                "invalid lag expression mutated dataset rows: {expression}"
            );
        }
    }

    #[test]
    fn compute_diff_uses_raw_adjacent_rows_even_with_filter_and_split() {
        let session = new_session();
        let x = Column::new(
            "x",
            ColumnData::F64(vec![
                Some(1.0),
                Some(2.0),
                None,
                Some(4.0),
                Some(99.0),
                Some(6.0),
            ]),
        )
        .unwrap()
        .with_user_missing(vec![Value::F64(99.0)])
        .unwrap();
        session
            .register_dataset(Dataset::new("diff", "Diff test", 6, vec![x]).unwrap())
            .unwrap();

        session
            .dataset_apply(
                "diff",
                r#"{"op":"filter","column":"x","comparison":"gt","value":1.0}"#,
            )
            .unwrap();
        session
            .dataset_apply("diff", r#"{"op":"split","columns":["x"]}"#)
            .unwrap();
        session
            .dataset_apply(
                "diff",
                r#"{"op":"compute","new_column":"difference","expression":"diff(x)"}"#,
            )
            .unwrap();
        session
            .dataset_apply(
                "diff",
                r#"{"op":"compute","new_column":"difference_expr","expression":"DIFF(x + 10)"}"#,
            )
            .unwrap();

        let rows = parse_json(&session.dataset_rows("diff", 0, 6, &[1, 2]).unwrap()).unwrap();
        let columns = rows.get("columns").and_then(JsonValue::as_array).unwrap();
        for column in columns {
            assert_eq!(
                column
                    .get("values")
                    .and_then(JsonValue::as_array)
                    .unwrap()
                    .iter()
                    .map(JsonValue::as_f64)
                    .collect::<Vec<_>>(),
                vec![None, Some(1.0), None, None, None, None]
            );
            assert_eq!(
                column
                    .get("user_missing_flags")
                    .and_then(JsonValue::as_array)
                    .unwrap()
                    .iter()
                    .map(JsonValue::as_bool)
                    .collect::<Vec<_>>(),
                vec![Some(false); 6]
            );
        }

        let info = parse_json(&session.dataset_info("diff").unwrap()).unwrap();
        assert_eq!(info.get("revision").and_then(JsonValue::as_u64), Some(4));
        assert_eq!(info.get("n_cols").and_then(JsonValue::as_u64), Some(3));
        assert_eq!(
            info.get("filter_active").and_then(JsonValue::as_bool),
            Some(true)
        );
        assert_eq!(
            info.get("split_cols")
                .and_then(JsonValue::as_array)
                .unwrap()
                .iter()
                .map(JsonValue::as_u64)
                .collect::<Vec<_>>(),
            vec![Some(0)]
        );
    }

    #[test]
    fn compute_diff_maps_non_finite_differences_to_system_missing() {
        let session = new_session();
        let x = Column::new("x", ColumnData::F64(vec![Some(-1.0e308), Some(1.0e308)])).unwrap();
        session
            .register_dataset(Dataset::new("diff.overflow", "Diff overflow", 2, vec![x]).unwrap())
            .unwrap();
        session
            .dataset_apply(
                "diff.overflow",
                r#"{"op":"compute","new_column":"delta","expression":"diff(x)"}"#,
            )
            .unwrap();

        let rows = parse_json(&session.dataset_rows("diff.overflow", 0, 2, &[1]).unwrap()).unwrap();
        let column = &rows.get("columns").and_then(JsonValue::as_array).unwrap()[0];
        assert_eq!(
            column
                .get("values")
                .and_then(JsonValue::as_array)
                .unwrap()
                .iter()
                .map(JsonValue::as_f64)
                .collect::<Vec<_>>(),
            vec![None, None]
        );
        assert_eq!(
            column
                .get("user_missing_flags")
                .and_then(JsonValue::as_array)
                .unwrap()
                .iter()
                .map(JsonValue::as_bool)
                .collect::<Vec<_>>(),
            vec![Some(false); 2]
        );
    }

    #[test]
    fn compute_zscore_uses_sample_scale_and_raw_rows_with_analysis_configuration() {
        let session = new_session();
        let x = Column::new(
            "x",
            ColumnData::F64(vec![
                Some(1.0),
                Some(2.0),
                None,
                Some(4.0),
                Some(99.0),
                Some(6.0),
            ]),
        )
        .unwrap()
        .with_user_missing(vec![Value::F64(99.0)])
        .unwrap();
        let weights = Column::new(
            "weights",
            ColumnData::I64(vec![Some(1), Some(8), Some(2), Some(9), Some(3), Some(4)]),
        )
        .unwrap();
        session
            .register_dataset(Dataset::new("zscore", "Z-score test", 6, vec![x, weights]).unwrap())
            .unwrap();

        session
            .dataset_apply(
                "zscore",
                r#"{"op":"filter","column":"x","comparison":"gt","value":1.0}"#,
            )
            .unwrap();
        session
            .dataset_apply("zscore", r#"{"op":"split","columns":["x"]}"#)
            .unwrap();
        session
            .dataset_apply("zscore", r#"{"op":"weight","column":"weights"}"#)
            .unwrap();
        session
            .dataset_apply(
                "zscore",
                r#"{"op":"compute","new_column":"z","expression":"zscore(x)"}"#,
            )
            .unwrap();
        session
            .dataset_apply(
                "zscore",
                r#"{"op":"compute","new_column":"abs_z","expression":"ABS(ZSCORE(x + 10))"}"#,
            )
            .unwrap();
        session
            .dataset_apply(
                "zscore",
                r#"{"op":"compute","new_column":"nested_z","expression":"zscore(zscore(x))"}"#,
            )
            .unwrap();

        let rows = parse_json(&session.dataset_rows("zscore", 0, 6, &[2, 3, 4]).unwrap()).unwrap();
        let columns = rows.get("columns").and_then(JsonValue::as_array).unwrap();
        let sample_sd = (59.0_f64 / 12.0).sqrt();
        let expected = [
            Some(-2.25 / sample_sd),
            Some(-1.25 / sample_sd),
            None,
            Some(0.75 / sample_sd),
            None,
            Some(2.75 / sample_sd),
        ];
        let expected_abs = expected.map(|value| value.map(f64::abs));
        for (column, expected_values) in columns.iter().zip([expected, expected_abs, expected]) {
            let actual = column
                .get("values")
                .and_then(JsonValue::as_array)
                .unwrap()
                .iter()
                .map(JsonValue::as_f64)
                .collect::<Vec<_>>();
            for (actual, expected) in actual.iter().zip(expected_values) {
                match (actual, expected) {
                    (Some(actual), Some(expected)) => {
                        assert!((actual - expected).abs() < 1.0e-12);
                    }
                    (None, None) => {}
                    other => panic!("unexpected z-score cell: {other:?}"),
                }
            }
            assert_eq!(
                column
                    .get("user_missing_flags")
                    .and_then(JsonValue::as_array)
                    .unwrap()
                    .iter()
                    .map(JsonValue::as_bool)
                    .collect::<Vec<_>>(),
                vec![Some(false); 6]
            );
        }

        let info = parse_json(&session.dataset_info("zscore").unwrap()).unwrap();
        assert_eq!(info.get("revision").and_then(JsonValue::as_u64), Some(6));
        assert_eq!(info.get("n_cols").and_then(JsonValue::as_u64), Some(5));
        assert_eq!(
            info.get("filter_active").and_then(JsonValue::as_bool),
            Some(true)
        );
        assert_eq!(info.get("weight_col").and_then(JsonValue::as_u64), Some(1));
        assert_eq!(
            info.get("split_cols")
                .and_then(JsonValue::as_array)
                .unwrap()
                .iter()
                .map(JsonValue::as_u64)
                .collect::<Vec<_>>(),
            vec![Some(0)]
        );
    }

    #[test]
    fn compute_zscore_excludes_undefined_expression_rows_from_its_sample() {
        let session = new_session();
        let x = Column::new("x", ColumnData::F64(vec![Some(1.0), Some(2.0), Some(4.0)])).unwrap();
        let dataset = Dataset::new("zscore.undefined", "Undefined z-score", 3, vec![x]).unwrap();
        session.register_dataset(dataset).unwrap();
        session
            .dataset_apply(
                "zscore.undefined",
                r#"{"op":"compute","new_column":"z","expression":"zscore(1 / (x - 2))"}"#,
            )
            .unwrap();

        let rows = parse_json(
            &session
                .dataset_rows("zscore.undefined", 0, 3, &[1])
                .unwrap(),
        )
        .unwrap();
        let values = rows.get("columns").and_then(JsonValue::as_array).unwrap()[0]
            .get("values")
            .and_then(JsonValue::as_array)
            .unwrap()
            .iter()
            .map(JsonValue::as_f64)
            .collect::<Vec<_>>();
        let inverse_sqrt_two = 1.0 / 2.0_f64.sqrt();
        assert!((values[0].unwrap() + inverse_sqrt_two).abs() < 1.0e-12);
        assert_eq!(values[1], None);
        assert!((values[2].unwrap() - inverse_sqrt_two).abs() < 1.0e-12);
    }

    #[test]
    fn compute_zscore_maps_degenerate_inputs_to_missing_and_handles_extreme_scale() {
        let session = new_session();
        let constant = Column::new(
            "constant",
            ColumnData::F64(vec![Some(5.0), Some(5.0), None]),
        )
        .unwrap();
        let missing = Column::new("all_missing", ColumnData::F64(vec![None; 3])).unwrap();
        let one_valid =
            Column::new("one_valid", ColumnData::F64(vec![Some(2.0), None, None])).unwrap();
        session
            .register_dataset(
                Dataset::new(
                    "zscore.degenerate",
                    "Degenerate z-score",
                    3,
                    vec![constant, missing, one_valid],
                )
                .unwrap(),
            )
            .unwrap();
        for (name, expression) in [
            ("constant_z", "zscore(constant)"),
            ("missing_z", "zscore(all_missing)"),
            ("one_valid_z", "zscore(one_valid)"),
        ] {
            let request =
                format!(r#"{{"op":"compute","new_column":"{name}","expression":"{expression}"}}"#);
            session
                .dataset_apply("zscore.degenerate", &request)
                .unwrap();
        }
        let degenerate_rows = parse_json(
            &session
                .dataset_rows("zscore.degenerate", 0, 3, &[3, 4, 5])
                .unwrap(),
        )
        .unwrap();
        let degenerate_columns = degenerate_rows
            .get("columns")
            .and_then(JsonValue::as_array)
            .unwrap();
        for column in degenerate_columns {
            assert_eq!(
                column
                    .get("values")
                    .and_then(JsonValue::as_array)
                    .unwrap()
                    .iter()
                    .map(JsonValue::as_f64)
                    .collect::<Vec<_>>(),
                vec![None; 3]
            );
        }

        let extreme_session = new_session();
        let extreme = Column::new(
            "x",
            ColumnData::F64(vec![Some(-1.0e308), Some(0.0), Some(1.0e308)]),
        )
        .unwrap();
        extreme_session
            .register_dataset(
                Dataset::new("zscore.extreme", "Extreme z-score", 3, vec![extreme]).unwrap(),
            )
            .unwrap();
        extreme_session
            .dataset_apply(
                "zscore.extreme",
                r#"{"op":"compute","new_column":"z","expression":"zscore(x)"}"#,
            )
            .unwrap();
        let extreme_rows = parse_json(
            &extreme_session
                .dataset_rows("zscore.extreme", 0, 3, &[1])
                .unwrap(),
        )
        .unwrap();
        assert_eq!(
            extreme_rows
                .get("columns")
                .and_then(JsonValue::as_array)
                .unwrap()[0]
                .get("values")
                .and_then(JsonValue::as_array)
                .unwrap()
                .iter()
                .map(JsonValue::as_f64)
                .collect::<Vec<_>>(),
            vec![Some(-1.0), Some(0.0), Some(1.0)]
        );

        let near_constant_session = new_session();
        let low = 1.0e308_f64;
        let next = f64::from_bits(low.to_bits() + 1);
        assert!(next > low);
        let near_constant = Column::new("x", ColumnData::F64(vec![Some(low), Some(next)])).unwrap();
        near_constant_session
            .register_dataset(
                Dataset::new(
                    "zscore.near_constant",
                    "Near-constant",
                    2,
                    vec![near_constant],
                )
                .unwrap(),
            )
            .unwrap();
        near_constant_session
            .dataset_apply(
                "zscore.near_constant",
                r#"{"op":"compute","new_column":"z","expression":"zscore(x)"}"#,
            )
            .unwrap();
        let near_constant_rows = parse_json(
            &near_constant_session
                .dataset_rows("zscore.near_constant", 0, 2, &[1])
                .unwrap(),
        )
        .unwrap();
        let near_constant_values = near_constant_rows
            .get("columns")
            .and_then(JsonValue::as_array)
            .unwrap()[0]
            .get("values")
            .and_then(JsonValue::as_array)
            .unwrap()
            .iter()
            .map(JsonValue::as_f64)
            .collect::<Vec<_>>();
        let inverse_sqrt_two = 1.0 / 2.0_f64.sqrt();
        assert!((near_constant_values[0].unwrap() + inverse_sqrt_two).abs() < 1.0e-12);
        assert!((near_constant_values[1].unwrap() - inverse_sqrt_two).abs() < 1.0e-12);
    }

    #[test]
    fn compute_maps_undefined_row_arithmetic_to_system_missing() {
        let session = new_session();
        session.register_dataset(demo_dataset()).unwrap();
        let quotient = parse_json(
            &session
                .dataset_apply(
                    "d1",
                    r#"{"op":"compute","new_column":"quotient","expression":"1 / (x - 2)"}"#,
                )
                .unwrap(),
        )
        .unwrap();
        assert_eq!(
            quotient.get("revision").and_then(JsonValue::as_u64),
            Some(1)
        );
        let quotient_rows = parse_json(&session.dataset_rows("d1", 0, 4, &[3]).unwrap()).unwrap();
        let quotient_values = quotient_rows
            .get("columns")
            .and_then(JsonValue::as_array)
            .unwrap()[0]
            .get("values")
            .and_then(JsonValue::as_array)
            .unwrap();
        assert_eq!(
            quotient_values
                .iter()
                .map(JsonValue::as_f64)
                .collect::<Vec<_>>(),
            vec![Some(-1.0), None, Some(1.0), Some(0.5)]
        );

        let undefined = parse_json(
            &session
                .dataset_apply(
                    "d1",
                    r#"{"op":"compute","new_column":"undefined","expression":"sqrt(-1)"}"#,
                )
                .unwrap(),
        )
        .unwrap();
        assert_eq!(
            undefined.get("revision").and_then(JsonValue::as_u64),
            Some(2)
        );
        let undefined_rows = parse_json(&session.dataset_rows("d1", 0, 4, &[4]).unwrap()).unwrap();
        assert_eq!(
            undefined_rows
                .get("columns")
                .and_then(JsonValue::as_array)
                .unwrap()[0]
                .get("values")
                .and_then(JsonValue::as_array)
                .unwrap()
                .iter()
                .map(JsonValue::as_f64)
                .collect::<Vec<_>>(),
            vec![None; 4]
        );

        let overflow = parse_json(
            &session
                .dataset_apply(
                    "d1",
                    r#"{"op":"compute","new_column":"overflow","expression":"exp(x * 1000)"}"#,
                )
                .unwrap(),
        )
        .unwrap();
        assert_eq!(
            overflow.get("revision").and_then(JsonValue::as_u64),
            Some(3)
        );
        let overflow_rows = parse_json(&session.dataset_rows("d1", 0, 4, &[5]).unwrap()).unwrap();
        assert_eq!(
            overflow_rows
                .get("columns")
                .and_then(JsonValue::as_array)
                .unwrap()[0]
                .get("values")
                .and_then(JsonValue::as_array)
                .unwrap()
                .iter()
                .map(JsonValue::as_f64)
                .collect::<Vec<_>>(),
            vec![None; 4]
        );
    }

    #[test]
    fn compute_rejects_expression_resource_limits_and_inexact_large_integers() {
        let session = new_session();
        session.register_dataset(demo_dataset()).unwrap();
        let too_deep = format!("{}1{}", "(".repeat(65), ")".repeat(65));
        let too_deep_power = (0..=super::MAX_COMPUTE_EXPRESSION_DEPTH + 1)
            .map(|_| "2")
            .collect::<Vec<_>>()
            .join("^");
        let too_many_nodes = (0..130).map(|_| "1").collect::<Vec<_>>().join("+");
        let too_many_zscores = (0..=super::MAX_COMPUTE_ZSCORE_NODES)
            .map(|_| "zscore(x)")
            .collect::<Vec<_>>()
            .join("+");
        let too_long = "1".repeat(super::MAX_COMPUTE_EXPRESSION_BYTES + 1);
        for (new_column, expression) in [
            ("deep", too_deep),
            ("deep_power", too_deep_power),
            ("nodes", too_many_nodes),
            ("zscore_nodes", too_many_zscores),
            ("long", too_long),
        ] {
            let request = format!(
                r#"{{"op":"compute","new_column":"{new_column}","expression":"{expression}"}}"#
            );
            let error = session.dataset_apply("d1", &request).unwrap_err();
            assert_eq!(
                parse_json(&error.error_json)
                    .unwrap()
                    .get("code")
                    .and_then(JsonValue::as_str),
                Some("E_INVALID_REQUEST")
            );
        }

        let max_zscores = (0..super::MAX_COMPUTE_ZSCORE_NODES)
            .map(|_| "zscore(x)")
            .collect::<Vec<_>>()
            .join("+");
        let max_zscore_request = format!(
            r#"{{"op":"compute","new_column":"max_zscores","expression":"{max_zscores}"}}"#
        );
        let applied =
            parse_json(&session.dataset_apply("d1", &max_zscore_request).unwrap()).unwrap();
        assert_eq!(applied.get("revision").and_then(JsonValue::as_u64), Some(1));
        let max_zscore_values = parse_json(&session.dataset_rows("d1", 0, 4, &[3]).unwrap())
            .unwrap()
            .get("columns")
            .and_then(JsonValue::as_array)
            .unwrap()[0]
            .get("values")
            .and_then(JsonValue::as_array)
            .unwrap()
            .iter()
            .map(JsonValue::as_f64)
            .collect::<Vec<_>>();
        assert!(max_zscore_values[0].is_some());
        assert!(max_zscore_values[1].is_some());

        let large_integer =
            Column::new("wide", ColumnData::I64(vec![Some(9_007_199_254_740_993)])).unwrap();
        session
            .register_dataset(Dataset::new("wide", "Wide integer", 1, vec![large_integer]).unwrap())
            .unwrap();
        let error = session
            .dataset_apply(
                "wide",
                r#"{"op":"compute","new_column":"rounded","expression":"wide + 0"}"#,
            )
            .unwrap_err();
        assert_eq!(
            parse_json(&error.error_json)
                .unwrap()
                .get("code")
                .and_then(JsonValue::as_str),
            Some("E_TYPE_MISMATCH")
        );
        assert_eq!(
            parse_json(&session.dataset_info("wide").unwrap())
                .unwrap()
                .get("n_cols")
                .and_then(JsonValue::as_u64),
            Some(1)
        );
    }

    #[test]
    fn invalid_compute_expressions_are_rejected_without_dataset_mutation() {
        let session = new_session();
        session.register_dataset(demo_dataset()).unwrap();
        let before_info = parse_json(&session.dataset_info("d1").unwrap()).unwrap();
        let before_rows = parse_json(&session.dataset_rows("d1", 0, 4, &[]).unwrap()).unwrap();
        let requests = [
            (
                r#"{"op":"compute","new_column":"broken","expression":"x +"}"#,
                "E_INVALID_REQUEST",
            ),
            (
                r#"{"op":"compute","new_column":"unknown","expression":"missing + 1"}"#,
                "E_INVALID_REQUEST",
            ),
            (
                r#"{"op":"compute","new_column":"nonnumeric","expression":"group + 1"}"#,
                "E_TYPE_MISMATCH",
            ),
            (
                r#"{"op":"compute","new_column":"unsupported_offset","expression":"diff(x, 1)"}"#,
                "E_INVALID_REQUEST",
            ),
            (
                r#"{"op":"compute","new_column":"extra_field","expression":"x","extra":true}"#,
                "E_INVALID_REQUEST",
            ),
            (
                r#"{"op":"compute","new_column":"x","expression":"x + 1"}"#,
                "E_INVALID_REQUEST",
            ),
            (
                r#"{"op":"compute","new_column":"malicious","expression":"x); panic!()"}"#,
                "E_INVALID_REQUEST",
            ),
        ];
        for (request, expected_code) in requests {
            let error = session.dataset_apply("d1", request).unwrap_err();
            assert_eq!(
                parse_json(&error.error_json)
                    .unwrap()
                    .get("code")
                    .and_then(JsonValue::as_str),
                Some(expected_code)
            );
            assert_eq!(
                parse_json(&session.dataset_info("d1").unwrap()).unwrap(),
                before_info
            );
            assert_eq!(
                parse_json(&session.dataset_rows("d1", 0, 4, &[]).unwrap()).unwrap(),
                before_rows
            );
        }
    }

    #[test]
    fn make_dummies_generates_ordered_boolean_columns_for_every_storage_type() {
        let cases = vec![
            (
                "f64",
                ColumnData::F64(vec![Some(2.0), Some(1.0), Some(-0.0), Some(0.0), None]),
                vec![
                    vec![false, false, true, true, false],
                    vec![false, true, false, false, false],
                    vec![true, false, false, false, false],
                    vec![false, false, false, false, true],
                ],
            ),
            (
                "i64",
                ColumnData::I64(vec![Some(2), Some(1), Some(1), None]),
                vec![
                    vec![false, true, true, false],
                    vec![true, false, false, false],
                    vec![false, false, false, true],
                ],
            ),
            (
                "str",
                ColumnData::Str(vec![
                    Some("b".to_owned()),
                    Some("a".to_owned()),
                    Some("b".to_owned()),
                    None,
                ]),
                vec![
                    vec![false, true, false, false],
                    vec![true, false, true, false],
                    vec![false, false, false, true],
                ],
            ),
            (
                "bool",
                ColumnData::Bool(vec![Some(true), Some(false), Some(true), None]),
                vec![
                    vec![false, true, false, false],
                    vec![true, false, true, false],
                    vec![false, false, false, true],
                ],
            ),
            (
                "date",
                ColumnData::Date(vec![Some(2), Some(1), None]),
                vec![
                    vec![false, true, false],
                    vec![true, false, false],
                    vec![false, false, true],
                ],
            ),
            (
                "datetime",
                ColumnData::DateTime(vec![Some(2), Some(1), None]),
                vec![
                    vec![false, true, false],
                    vec![true, false, false],
                    vec![false, false, true],
                ],
            ),
        ];

        for (name, data, expected_columns) in cases {
            let dataset_id = format!("dummy.{name}");
            let row_count = data.len();
            let dataset = Dataset::new(
                dataset_id.clone(),
                "Dummy type coverage",
                row_count,
                vec![Column::new("key", data).unwrap()],
            )
            .unwrap();
            let session = new_session();
            session.register_dataset(dataset).unwrap();
            let info = parse_json(
                &session
                    .dataset_apply(
                        &dataset_id,
                        r#"{"op":"make_dummies","column":"key","prefix":"dummy","include_missing":true}"#,
                    )
                    .unwrap(),
            )
            .unwrap();
            assert_eq!(
                info.get("revision").and_then(JsonValue::as_u64),
                Some(1),
                "wrong revision for {name}"
            );
            assert_eq!(
                info.get("n_cols").and_then(JsonValue::as_u64),
                Some((expected_columns.len() + 1) as u64),
                "wrong output-column count for {name}"
            );
            let info_columns = info.get("columns").and_then(JsonValue::as_array).unwrap();
            for index in 1..info_columns.len() {
                assert_eq!(
                    info_columns[index].get("dtype").and_then(JsonValue::as_str),
                    Some("bool"),
                    "wrong dummy dtype for {name}"
                );
                assert_eq!(
                    info_columns[index]
                        .get("measure")
                        .and_then(JsonValue::as_str),
                    Some("nominal"),
                    "wrong dummy measure for {name}"
                );
                let expected_name = if index == info_columns.len() - 1 {
                    "dummy_missing".to_owned()
                } else {
                    format!("dummy_level_{index}")
                };
                assert_eq!(
                    info_columns[index].get("name").and_then(JsonValue::as_str),
                    Some(expected_name.as_str()),
                    "wrong dummy name for {name}"
                );
            }
            let selected_columns = (1..=expected_columns.len() as u32).collect::<Vec<_>>();
            let window = parse_json(
                &session
                    .dataset_rows(&dataset_id, 0, row_count as u32, &selected_columns)
                    .unwrap(),
            )
            .unwrap();
            let output_columns = window.get("columns").and_then(JsonValue::as_array).unwrap();
            assert_eq!(output_columns.len(), expected_columns.len());
            for (actual, expected) in output_columns.iter().zip(expected_columns) {
                let actual_values = actual
                    .get("values")
                    .and_then(JsonValue::as_array)
                    .unwrap()
                    .iter()
                    .map(JsonValue::as_bool)
                    .collect::<Vec<_>>();
                assert_eq!(
                    actual_values,
                    expected.into_iter().map(Some).collect::<Vec<_>>(),
                    "wrong dummy values for {name}"
                );
                assert_eq!(
                    actual
                        .get("user_missing_flags")
                        .and_then(JsonValue::as_array)
                        .unwrap()
                        .iter()
                        .map(JsonValue::as_bool)
                        .collect::<Vec<_>>(),
                    vec![Some(false); row_count],
                    "dummy columns must not carry user-missing metadata for {name}"
                );
            }
        }
    }

    #[test]
    fn make_dummies_excludes_user_missing_and_round_trips_as_one_history_action() {
        let group = Column::new(
            "group",
            ColumnData::Str(vec![
                Some("B".to_owned()),
                Some("A".to_owned()),
                Some("C".to_owned()),
                Some("B".to_owned()),
                None,
            ]),
        )
        .unwrap()
        .with_user_missing(vec![Value::Str("C".to_owned())])
        .unwrap();
        let dataset = Dataset::new("dummy.group", "Dummy groups", 5, vec![group]).unwrap();
        let session = new_session();
        session.register_dataset(dataset).unwrap();

        let first = parse_json(
            &session
                .dataset_apply(
                    "dummy.group",
                    r#"{"op":"make_dummies","column":"group","prefix":"grp","include_missing":true}"#,
                )
                .unwrap(),
        )
        .unwrap();
        assert_eq!(first.get("revision").and_then(JsonValue::as_u64), Some(1));
        assert_eq!(first.get("n_cols").and_then(JsonValue::as_u64), Some(4));
        let info_columns = first.get("columns").and_then(JsonValue::as_array).unwrap();
        assert_eq!(
            info_columns[1].get("label").and_then(JsonValue::as_str),
            Some("group = Str(\"A\")")
        );
        assert_eq!(
            info_columns[3].get("label").and_then(JsonValue::as_str),
            Some("group = missing")
        );
        let window = parse_json(
            &session
                .dataset_rows("dummy.group", 0, 5, &[1, 2, 3])
                .unwrap(),
        )
        .unwrap();
        let values = window.get("columns").and_then(JsonValue::as_array).unwrap();
        let expected = [
            vec![
                Some(false),
                Some(true),
                Some(false),
                Some(false),
                Some(false),
            ],
            vec![
                Some(true),
                Some(false),
                Some(false),
                Some(true),
                Some(false),
            ],
            vec![
                Some(false),
                Some(false),
                Some(true),
                Some(false),
                Some(true),
            ],
        ];
        for (column, expected_values) in values.iter().zip(expected) {
            assert_eq!(
                column
                    .get("values")
                    .and_then(JsonValue::as_array)
                    .unwrap()
                    .iter()
                    .map(JsonValue::as_bool)
                    .collect::<Vec<_>>(),
                expected_values
            );
        }

        let undone = parse_json(&session.dataset_undo("dummy.group").unwrap()).unwrap();
        assert_eq!(undone.get("revision").and_then(JsonValue::as_u64), Some(2));
        assert_eq!(undone.get("n_cols").and_then(JsonValue::as_u64), Some(1));
        assert_eq!(
            undone.get("can_redo").and_then(JsonValue::as_bool),
            Some(true)
        );
        let redone = parse_json(&session.dataset_redo("dummy.group").unwrap()).unwrap();
        assert_eq!(redone.get("revision").and_then(JsonValue::as_u64), Some(3));
        assert_eq!(redone.get("n_cols").and_then(JsonValue::as_u64), Some(4));
        let undone_again = parse_json(&session.dataset_undo("dummy.group").unwrap()).unwrap();
        assert_eq!(
            undone_again.get("revision").and_then(JsonValue::as_u64),
            Some(4)
        );
        let reduced = parse_json(
            &session
                .dataset_apply(
                    "dummy.group",
                    r#"{"op":"make_dummies","column":"group","prefix":"ref","drop_first":true,"include_missing":true}"#,
                )
                .unwrap(),
        )
        .unwrap();
        assert_eq!(reduced.get("revision").and_then(JsonValue::as_u64), Some(5));
        assert_eq!(reduced.get("n_cols").and_then(JsonValue::as_u64), Some(3));
        assert_eq!(
            reduced.get("can_redo").and_then(JsonValue::as_bool),
            Some(false)
        );
        let reduced_columns = reduced
            .get("columns")
            .and_then(JsonValue::as_array)
            .unwrap();
        assert_eq!(
            reduced_columns[1].get("name").and_then(JsonValue::as_str),
            Some("ref_level_2")
        );
        assert_eq!(
            reduced_columns[2].get("name").and_then(JsonValue::as_str),
            Some("ref_missing")
        );
        let reduced_window =
            parse_json(&session.dataset_rows("dummy.group", 0, 5, &[1, 2]).unwrap()).unwrap();
        let reduced_values = reduced_window
            .get("columns")
            .and_then(JsonValue::as_array)
            .unwrap();
        assert_eq!(
            reduced_values[0]
                .get("values")
                .and_then(JsonValue::as_array)
                .unwrap()
                .iter()
                .map(JsonValue::as_bool)
                .collect::<Vec<_>>(),
            vec![
                Some(true),
                Some(false),
                Some(false),
                Some(true),
                Some(false),
            ]
        );
        assert_eq!(
            reduced_values[1]
                .get("values")
                .and_then(JsonValue::as_array)
                .unwrap()
                .iter()
                .map(JsonValue::as_bool)
                .collect::<Vec<_>>(),
            vec![
                Some(false),
                Some(false),
                Some(true),
                Some(false),
                Some(true),
            ]
        );
    }

    #[test]
    fn make_dummies_rejects_invalid_shapes_collisions_and_level_overflow_atomically() {
        let session = new_session();
        session.register_dataset(demo_dataset()).unwrap();
        let before_info = parse_json(&session.dataset_info("d1").unwrap()).unwrap();
        let before_rows = parse_json(&session.dataset_rows("d1", 0, 4, &[]).unwrap()).unwrap();
        let requests = [
            (
                r#"{"op":"make_dummies","column":"group","prefix":" "}"#,
                "E_INVALID_REQUEST",
            ),
            (
                r#"{"op":"make_dummies","column":"group","prefix":"dummy","drop_first":"true"}"#,
                "E_INVALID_REQUEST",
            ),
            (
                r#"{"op":"make_dummies","column":"group","prefix":"dummy","include_missing":null}"#,
                "E_INVALID_REQUEST",
            ),
            (
                r#"{"op":"make_dummies","column":"group","prefix":"dummy","unexpected":1}"#,
                "E_INVALID_REQUEST",
            ),
            (
                r#"{"op":"make_dummies","column":"absent"}"#,
                "E_INVALID_REQUEST",
            ),
        ];
        for (request, expected_code) in requests {
            let error = session.dataset_apply("d1", request).unwrap_err();
            assert_eq!(
                parse_json(&error.error_json)
                    .unwrap()
                    .get("code")
                    .and_then(JsonValue::as_str),
                Some(expected_code)
            );
            assert_eq!(
                parse_json(&session.dataset_info("d1").unwrap()).unwrap(),
                before_info
            );
            assert_eq!(
                parse_json(&session.dataset_rows("d1", 0, 4, &[]).unwrap()).unwrap(),
                before_rows
            );
        }

        let collision_session = new_session();
        let source = Column::new(
            "group",
            ColumnData::Str(vec![Some("A".to_owned()), Some("B".to_owned())]),
        )
        .unwrap();
        let existing = Column::new(
            "dummy_level_1",
            ColumnData::Bool(vec![Some(false), Some(false)]),
        )
        .unwrap();
        collision_session
            .register_dataset(
                Dataset::new("dummy.collision", "Collision", 2, vec![source, existing]).unwrap(),
            )
            .unwrap();
        let collision_info =
            parse_json(&collision_session.dataset_info("dummy.collision").unwrap()).unwrap();
        let collision_error = collision_session
            .dataset_apply(
                "dummy.collision",
                r#"{"op":"make_dummies","column":"group","prefix":"dummy"}"#,
            )
            .unwrap_err();
        assert_eq!(
            parse_json(&collision_error.error_json)
                .unwrap()
                .get("code")
                .and_then(JsonValue::as_str),
            Some("E_INVALID_REQUEST")
        );
        assert_eq!(
            parse_json(&collision_session.dataset_info("dummy.collision").unwrap()).unwrap(),
            collision_info
        );

        let level_count = MAX_DUMMY_LEVELS + 1;
        let values = (0..level_count)
            .map(|level| Some(level as i64))
            .collect::<Vec<_>>();
        let too_many_session = new_session();
        too_many_session
            .register_dataset(
                Dataset::new(
                    "dummy.too_many",
                    "Too many levels",
                    level_count,
                    vec![Column::new("key", ColumnData::I64(values)).unwrap()],
                )
                .unwrap(),
            )
            .unwrap();
        let too_many_info =
            parse_json(&too_many_session.dataset_info("dummy.too_many").unwrap()).unwrap();
        let too_many_error = too_many_session
            .dataset_apply("dummy.too_many", r#"{"op":"make_dummies","column":"key"}"#)
            .unwrap_err();
        assert_eq!(
            parse_json(&too_many_error.error_json)
                .unwrap()
                .get("code")
                .and_then(JsonValue::as_str),
            Some("E_INVALID_REQUEST")
        );
        assert_eq!(
            parse_json(&too_many_session.dataset_info("dummy.too_many").unwrap()).unwrap(),
            too_many_info
        );
    }

    #[test]
    fn dataset_operation_and_fix_contract_fixture_is_enforced() {
        let fixture = parse_json(include_str!(
            "../tests/fixtures/dataset-operation-fix-contract.json"
        ))
        .unwrap();
        assert_eq!(
            fixture.get("contract").and_then(JsonValue::as_str),
            Some("1.0")
        );
        let session = new_session();
        session.register_dataset(demo_dataset()).unwrap();

        for case in fixture
            .get("supported_operations")
            .and_then(JsonValue::as_array)
            .unwrap()
        {
            let request = case.get("request").unwrap();
            let expected_revision = case.get("revision").and_then(JsonValue::as_u64).unwrap();
            let info =
                parse_json(&session.dataset_apply("d1", &request.to_json()).unwrap()).unwrap();
            assert_eq!(
                info.get("revision").and_then(JsonValue::as_u64),
                Some(expected_revision)
            );
            if let Some(expected_weight_col) = case.get("weight_col") {
                assert_eq!(info.get("weight_col"), Some(expected_weight_col));
            }
        }
        let info_after_supported = parse_json(&session.dataset_info("d1").unwrap()).unwrap();
        let info_columns = info_after_supported
            .get("columns")
            .and_then(JsonValue::as_array)
            .unwrap();
        assert_eq!(
            info_after_supported
                .get("n_cols")
                .and_then(JsonValue::as_u64),
            Some(12)
        );
        assert_eq!(
            info_after_supported
                .get("filter_active")
                .and_then(JsonValue::as_bool),
            Some(true)
        );
        assert_eq!(
            info_after_supported
                .get("split_cols")
                .and_then(JsonValue::as_array)
                .unwrap()
                .iter()
                .map(JsonValue::as_u64)
                .collect::<Vec<_>>(),
            vec![Some(3)]
        );
        assert_eq!(
            info_columns[0].get("n_missing").and_then(JsonValue::as_u64),
            Some(2)
        );
        assert_eq!(
            info_columns[3].get("name").and_then(JsonValue::as_str),
            Some("group_code")
        );
        assert_eq!(
            info_columns[3].get("dtype").and_then(JsonValue::as_str),
            Some("i64")
        );
        assert_eq!(
            info_columns[3].get("measure").and_then(JsonValue::as_str),
            Some("scale")
        );
        assert!(info_columns[3]
            .get("value_labels")
            .and_then(JsonValue::as_object)
            .unwrap()
            .is_empty());
        assert!(info_columns[3]
            .get("user_missing")
            .and_then(JsonValue::as_array)
            .unwrap()
            .is_empty());
        assert_eq!(
            info_columns[3].get("n_missing").and_then(JsonValue::as_u64),
            Some(1)
        );
        for (index, expected_name) in [
            (4, "group_code_level_1"),
            (5, "group_code_level_2"),
            (6, "group_code_missing"),
        ] {
            assert_eq!(
                info_columns[index].get("name").and_then(JsonValue::as_str),
                Some(expected_name)
            );
            assert_eq!(
                info_columns[index].get("dtype").and_then(JsonValue::as_str),
                Some("bool")
            );
            assert_eq!(
                info_columns[index]
                    .get("measure")
                    .and_then(JsonValue::as_str),
                Some("nominal")
            );
            assert_eq!(
                info_columns[index]
                    .get("n_missing")
                    .and_then(JsonValue::as_u64),
                Some(0)
            );
        }
        assert_eq!(
            info_columns[7].get("name").and_then(JsonValue::as_str),
            Some("lag_x")
        );
        assert_eq!(
            info_columns[7].get("dtype").and_then(JsonValue::as_str),
            Some("f64")
        );
        assert_eq!(
            info_columns[7].get("n_missing").and_then(JsonValue::as_u64),
            Some(2)
        );
        assert_eq!(
            info_columns[8].get("name").and_then(JsonValue::as_str),
            Some("diff_x")
        );
        assert_eq!(
            info_columns[8].get("dtype").and_then(JsonValue::as_str),
            Some("f64")
        );
        assert_eq!(
            info_columns[8].get("n_missing").and_then(JsonValue::as_u64),
            Some(3)
        );
        assert_eq!(
            info_columns[9].get("name").and_then(JsonValue::as_str),
            Some("zscore_x")
        );
        assert_eq!(
            info_columns[9].get("dtype").and_then(JsonValue::as_str),
            Some("f64")
        );
        assert_eq!(
            info_columns[9].get("measure").and_then(JsonValue::as_str),
            Some("scale")
        );
        assert_eq!(
            info_columns[9].get("n_missing").and_then(JsonValue::as_u64),
            Some(2)
        );
        let zscore_window = parse_json(&session.dataset_rows("d1", 0, 4, &[9]).unwrap()).unwrap();
        let zscore_column = &zscore_window
            .get("columns")
            .and_then(JsonValue::as_array)
            .unwrap()[0];
        let inverse_sqrt_two = 1.0 / 2.0_f64.sqrt();
        let zscore_values = zscore_column
            .get("values")
            .and_then(JsonValue::as_array)
            .unwrap()
            .iter()
            .map(JsonValue::as_f64)
            .collect::<Vec<_>>();
        assert!((zscore_values[0].unwrap() + inverse_sqrt_two).abs() < 1.0e-12);
        assert!((zscore_values[1].unwrap() - inverse_sqrt_two).abs() < 1.0e-12);
        assert_eq!(&zscore_values[2..], &[None, None]);
        assert_eq!(
            zscore_column
                .get("user_missing_flags")
                .and_then(JsonValue::as_array)
                .unwrap()
                .iter()
                .map(JsonValue::as_bool)
                .collect::<Vec<_>>(),
            vec![Some(false); 4]
        );
        assert_eq!(
            info_columns[10].get("name").and_then(JsonValue::as_str),
            Some("square_x")
        );
        assert_eq!(
            info_columns[10].get("dtype").and_then(JsonValue::as_str),
            Some("f64")
        );
        assert_eq!(
            info_columns[10].get("measure").and_then(JsonValue::as_str),
            Some("scale")
        );
        assert_eq!(
            info_columns[10]
                .get("n_missing")
                .and_then(JsonValue::as_u64),
            Some(2)
        );
        assert_eq!(
            info_columns[11].get("name").and_then(JsonValue::as_str),
            Some("lag_two_x")
        );
        assert_eq!(
            info_columns[11].get("dtype").and_then(JsonValue::as_str),
            Some("f64")
        );
        assert_eq!(
            info_columns[11]
                .get("n_missing")
                .and_then(JsonValue::as_u64),
            Some(2)
        );
        let square_window = parse_json(&session.dataset_rows("d1", 0, 4, &[10]).unwrap()).unwrap();
        let square_column = &square_window
            .get("columns")
            .and_then(JsonValue::as_array)
            .unwrap()[0];
        assert_eq!(
            square_column
                .get("values")
                .and_then(JsonValue::as_array)
                .unwrap()
                .iter()
                .map(JsonValue::as_f64)
                .collect::<Vec<_>>(),
            vec![Some(9.0), Some(25.0), None, None]
        );
        assert_eq!(
            square_column
                .get("user_missing_flags")
                .and_then(JsonValue::as_array)
                .unwrap()
                .iter()
                .map(JsonValue::as_bool)
                .collect::<Vec<_>>(),
            vec![Some(false); 4]
        );
        let lag_two_window = parse_json(&session.dataset_rows("d1", 0, 4, &[11]).unwrap()).unwrap();
        let lag_two_column = &lag_two_window
            .get("columns")
            .and_then(JsonValue::as_array)
            .unwrap()[0];
        assert_eq!(
            lag_two_column
                .get("values")
                .and_then(JsonValue::as_array)
                .unwrap()
                .iter()
                .map(JsonValue::as_f64)
                .collect::<Vec<_>>(),
            vec![None, None, Some(3.0), Some(5.0)]
        );
        assert_eq!(
            lag_two_column
                .get("user_missing_flags")
                .and_then(JsonValue::as_array)
                .unwrap()
                .iter()
                .map(JsonValue::as_bool)
                .collect::<Vec<_>>(),
            vec![Some(false); 4]
        );

        let rows_after_supported =
            parse_json(&session.dataset_rows("d1", 0, 4, &[0, 1, 2]).unwrap()).unwrap();
        let x_window = &rows_after_supported
            .get("columns")
            .and_then(JsonValue::as_array)
            .unwrap()[0];
        let sorted_x = x_window
            .get("values")
            .and_then(JsonValue::as_array)
            .unwrap();
        assert_eq!(
            sorted_x.iter().map(JsonValue::as_f64).collect::<Vec<_>>(),
            vec![Some(3.0), Some(5.0), None, Some(4.0)]
        );
        let computed = &rows_after_supported
            .get("columns")
            .and_then(JsonValue::as_array)
            .unwrap()[2];
        assert_eq!(
            computed
                .get("values")
                .and_then(JsonValue::as_array)
                .unwrap()
                .iter()
                .map(JsonValue::as_f64)
                .collect::<Vec<_>>(),
            vec![Some(10.0), Some(11.0), None, None]
        );
        assert_eq!(
            computed
                .get("user_missing_flags")
                .and_then(JsonValue::as_array)
                .unwrap()
                .iter()
                .map(JsonValue::as_bool)
                .collect::<Vec<_>>(),
            vec![Some(false); 4]
        );
        assert_eq!(
            x_window
                .get("user_missing_flags")
                .and_then(JsonValue::as_array)
                .unwrap()
                .iter()
                .map(JsonValue::as_bool)
                .collect::<Vec<_>>(),
            vec![Some(false), Some(false), Some(false), Some(true)]
        );
        let y_window = &rows_after_supported
            .get("columns")
            .and_then(JsonValue::as_array)
            .unwrap()[1];
        assert_eq!(
            y_window
                .get("values")
                .and_then(JsonValue::as_array)
                .unwrap()
                .iter()
                .map(JsonValue::as_f64)
                .collect::<Vec<_>>(),
            vec![Some(7.0), Some(6.0), Some(6.5), Some(7.5)]
        );
        let group_code = parse_json(&session.dataset_rows("d1", 0, 4, &[3]).unwrap()).unwrap();
        assert_eq!(
            group_code
                .get("columns")
                .and_then(JsonValue::as_array)
                .unwrap()[0]
                .get("values")
                .and_then(JsonValue::as_array)
                .unwrap()
                .iter()
                .map(JsonValue::as_i64)
                .collect::<Vec<_>>(),
            vec![Some(1), Some(0), Some(0), None]
        );
        assert_eq!(
            group_code
                .get("columns")
                .and_then(JsonValue::as_array)
                .unwrap()[0]
                .get("user_missing_flags")
                .and_then(JsonValue::as_array)
                .unwrap()
                .iter()
                .map(JsonValue::as_bool)
                .collect::<Vec<_>>(),
            vec![Some(false); 4]
        );
        let dummy_window =
            parse_json(&session.dataset_rows("d1", 0, 4, &[4, 5, 6]).unwrap()).unwrap();
        let dummy_columns = dummy_window
            .get("columns")
            .and_then(JsonValue::as_array)
            .unwrap();
        let dummy_expected = [
            vec![Some(false), Some(true), Some(true), Some(false)],
            vec![Some(true), Some(false), Some(false), Some(false)],
            vec![Some(false), Some(false), Some(false), Some(true)],
        ];
        for (column, expected_values) in dummy_columns.iter().zip(dummy_expected) {
            assert_eq!(
                column
                    .get("values")
                    .and_then(JsonValue::as_array)
                    .unwrap()
                    .iter()
                    .map(JsonValue::as_bool)
                    .collect::<Vec<_>>(),
                expected_values
            );
        }
        let lag_window = parse_json(&session.dataset_rows("d1", 0, 4, &[7, 8]).unwrap()).unwrap();
        let lag_columns = lag_window
            .get("columns")
            .and_then(JsonValue::as_array)
            .unwrap();
        let lag_column = &lag_columns[0];
        assert_eq!(
            lag_column.get("name").and_then(JsonValue::as_str),
            Some("lag_x")
        );
        assert_eq!(
            lag_column
                .get("values")
                .and_then(JsonValue::as_array)
                .unwrap()
                .iter()
                .map(JsonValue::as_f64)
                .collect::<Vec<_>>(),
            vec![None, Some(3.0), Some(5.0), None]
        );
        assert_eq!(
            lag_column
                .get("user_missing_flags")
                .and_then(JsonValue::as_array)
                .unwrap()
                .iter()
                .map(JsonValue::as_bool)
                .collect::<Vec<_>>(),
            vec![Some(false); 4]
        );
        let diff_column = &lag_columns[1];
        assert_eq!(
            diff_column.get("name").and_then(JsonValue::as_str),
            Some("diff_x")
        );
        assert_eq!(
            diff_column
                .get("values")
                .and_then(JsonValue::as_array)
                .unwrap()
                .iter()
                .map(JsonValue::as_f64)
                .collect::<Vec<_>>(),
            vec![None, Some(2.0), None, None]
        );
        assert_eq!(
            diff_column
                .get("user_missing_flags")
                .and_then(JsonValue::as_array)
                .unwrap()
                .iter()
                .map(JsonValue::as_bool)
                .collect::<Vec<_>>(),
            vec![Some(false); 4]
        );

        let fix_contract = fixture.get("validation_fix").unwrap();
        assert!(fix_contract
            .get("allowed_action_ids")
            .and_then(JsonValue::as_array)
            .unwrap()
            .is_empty());
        let expected_suggested_actions = fix_contract.get("error_suggested_actions").unwrap();
        assert!(fixture
            .get("recognized_not_implemented")
            .and_then(JsonValue::as_array)
            .unwrap()
            .is_empty());
        for case in fixture
            .get("invalid_operations")
            .and_then(JsonValue::as_array)
            .unwrap()
        {
            let request = case.get("request").unwrap();
            let expected_code = case.get("error_code").and_then(JsonValue::as_str).unwrap();
            let error = session.dataset_apply("d1", &request.to_json()).unwrap_err();
            assert_eq!(
                parse_json(&error.error_json)
                    .unwrap()
                    .get("code")
                    .and_then(JsonValue::as_str),
                Some(expected_code)
            );
        }
        for case in fixture
            .get("unknown_operations")
            .and_then(JsonValue::as_array)
            .unwrap()
        {
            let request = case.get("request").unwrap();
            let expected_code = case.get("error_code").and_then(JsonValue::as_str).unwrap();
            let error = session.dataset_apply("d1", &request.to_json()).unwrap_err();
            let error_value = parse_json(&error.error_json).unwrap();
            assert_eq!(
                error_value.get("code").and_then(JsonValue::as_str),
                Some(expected_code)
            );
            assert_eq!(
                error_value.get("suggested_actions"),
                Some(expected_suggested_actions)
            );
        }
        let unapproved_fix = fix_contract.get("unapproved_fix_payload").unwrap();
        let unapproved_fix_error = session
            .dataset_apply("d1", &unapproved_fix.get("request").unwrap().to_json())
            .unwrap_err();
        let unapproved_fix_error_value = parse_json(&unapproved_fix_error.error_json).unwrap();
        assert_eq!(
            unapproved_fix_error_value
                .get("code")
                .and_then(JsonValue::as_str),
            unapproved_fix.get("error_code").and_then(JsonValue::as_str)
        );
        assert_eq!(
            unapproved_fix_error_value.get("suggested_actions"),
            Some(expected_suggested_actions)
        );
        assert_eq!(
            parse_json(&session.dataset_info("d1").unwrap()).unwrap(),
            info_after_supported
        );
        assert_eq!(
            parse_json(&session.dataset_rows("d1", 0, 4, &[0, 1, 2]).unwrap()).unwrap(),
            rows_after_supported
        );

        let validation_request = r#"{"contract":"1.0","method_id":"general.descriptives.summary","dataset_id":"d1","profile":"neutral","roles":{"variables":["missing"]},"options":{},"seed":1}"#;
        let validation = parse_json(&session.validate_request(validation_request)).unwrap();
        let issue = &validation
            .get("issues")
            .and_then(JsonValue::as_array)
            .unwrap()[0];
        assert_eq!(issue.get("fix"), fix_contract.get("issue_fix"));
    }

    #[test]
    fn split_operation_parser_is_strict_and_history_is_reversible() {
        let session = new_session();
        session.register_dataset(demo_dataset()).unwrap();
        let initial = parse_json(&session.dataset_info("d1").unwrap()).unwrap();
        let invalid_requests = [
            r#"{"op":"split"}"#,
            r#"{"op":"split","columns":"group"}"#,
            r#"{"op":"split","columns":[null]}"#,
            r#"{"op":"split","columns":[" "]}"#,
            r#"{"op":"split","columns":["missing"]}"#,
            r#"{"op":"split","columns":["group","group"]}"#,
            r#"{"op":"split","columns":["group"],"extra":true}"#,
        ];
        for request in invalid_requests {
            let error = session.dataset_apply("d1", request).unwrap_err();
            assert_eq!(bridge_error_code(&error), "E_INVALID_REQUEST", "{request}");
            assert_eq!(
                parse_json(&session.dataset_info("d1").unwrap()).unwrap(),
                initial,
                "invalid split request mutated dataset state: {request}"
            );
        }
        let too_many = format!(
            "{{\"op\":\"split\",\"columns\":[{}]}}",
            (0..=MAX_SPLIT_COLUMNS)
                .map(|index| format!("\"g{index}\""))
                .collect::<Vec<_>>()
                .join(",")
        );
        let error = session.dataset_apply("d1", &too_many).unwrap_err();
        assert_eq!(bridge_error_code(&error), "E_INVALID_REQUEST");
        assert_eq!(
            parse_json(&session.dataset_info("d1").unwrap()).unwrap(),
            initial
        );

        let applied = parse_json(
            &session
                .dataset_apply("d1", r#"{"op":"split","columns":["group","x"]}"#)
                .unwrap(),
        )
        .unwrap();
        assert_eq!(applied.get("revision").and_then(JsonValue::as_u64), Some(1));
        assert_eq!(
            applied
                .get("split_cols")
                .and_then(JsonValue::as_array)
                .unwrap()
                .iter()
                .map(JsonValue::as_u64)
                .collect::<Vec<_>>(),
            vec![Some(2), Some(0)]
        );

        let undone = parse_json(&session.dataset_undo("d1").unwrap()).unwrap();
        assert_eq!(undone.get("revision").and_then(JsonValue::as_u64), Some(2));
        assert!(undone
            .get("split_cols")
            .and_then(JsonValue::as_array)
            .unwrap()
            .is_empty());
        let redone = parse_json(&session.dataset_redo("d1").unwrap()).unwrap();
        assert_eq!(redone.get("revision").and_then(JsonValue::as_u64), Some(3));
        assert_eq!(
            redone
                .get("split_cols")
                .and_then(JsonValue::as_array)
                .unwrap()
                .iter()
                .map(JsonValue::as_u64)
                .collect::<Vec<_>>(),
            vec![Some(2), Some(0)]
        );
        let cleared = parse_json(
            &session
                .dataset_apply("d1", r#"{"op":"split","columns":[]}"#)
                .unwrap(),
        )
        .unwrap();
        assert_eq!(cleared.get("revision").and_then(JsonValue::as_u64), Some(4));
        assert!(cleared
            .get("split_cols")
            .and_then(JsonValue::as_array)
            .unwrap()
            .is_empty());
        let restored = parse_json(&session.dataset_undo("d1").unwrap()).unwrap();
        assert_eq!(
            restored.get("revision").and_then(JsonValue::as_u64),
            Some(5)
        );
        assert_eq!(
            restored
                .get("split_cols")
                .and_then(JsonValue::as_array)
                .unwrap()
                .iter()
                .map(JsonValue::as_u64)
                .collect::<Vec<_>>(),
            vec![Some(2), Some(0)]
        );
    }

    #[test]
    fn split_grouped_summary_ols_and_scripts_emit_deterministic_group_context() {
        let dataset = Dataset::new(
            "split.ols",
            "Split OLS",
            9,
            vec![
                Column::new(
                    "region",
                    ColumnData::Str(vec![
                        Some("A".to_owned()),
                        Some("A".to_owned()),
                        Some("A".to_owned()),
                        Some("B".to_owned()),
                        Some("B".to_owned()),
                        Some("B".to_owned()),
                        None,
                        None,
                        None,
                    ]),
                )
                .unwrap(),
                Column::new(
                    "x",
                    ColumnData::F64(vec![
                        Some(1.0),
                        Some(2.0),
                        Some(3.0),
                        Some(1.0),
                        Some(2.0),
                        Some(3.0),
                        Some(1.0),
                        Some(2.0),
                        Some(3.0),
                    ]),
                )
                .unwrap(),
                Column::new(
                    "y",
                    ColumnData::F64(vec![
                        Some(3.0),
                        Some(5.0),
                        Some(7.0),
                        Some(0.0),
                        Some(3.0),
                        Some(6.0),
                        Some(5.0),
                        Some(6.0),
                        Some(7.0),
                    ]),
                )
                .unwrap(),
            ],
        )
        .unwrap();
        let session = new_session();
        session.register_dataset(dataset).unwrap();
        let split_info = parse_json(
            &session
                .dataset_apply("split.ols", r#"{"op":"split","columns":["region"]}"#)
                .unwrap(),
        )
        .unwrap();
        assert_eq!(
            split_info.get("revision").and_then(JsonValue::as_u64),
            Some(1)
        );

        let summary_request = r#"{"contract":"1.0","method_id":"general.descriptives.summary","dataset_id":"split.ols","profile":"neutral","roles":{"variables":["x"]},"options":{},"seed":7}"#;
        let summary_poll = await_job(session.run_method(summary_request).unwrap().as_ref());
        assert_eq!(
            summary_poll.get("state").and_then(JsonValue::as_str),
            Some("succeeded")
        );
        let summary_result = summary_poll.get("result").unwrap();
        let summary_blocks = summary_result
            .get("blocks")
            .and_then(JsonValue::as_array)
            .unwrap();
        assert_eq!(summary_blocks.len(), 3);
        for (index, expected_region) in [Some("A"), Some("B"), None].into_iter().enumerate() {
            let block = &summary_blocks[index];
            let expected_id = format!("split_group_{}_descriptives.summary", index + 1);
            assert_eq!(
                block.get("id").and_then(JsonValue::as_str),
                Some(expected_id.as_str())
            );
            let group = block.get("split_group").unwrap();
            assert_eq!(
                group.get("index").and_then(JsonValue::as_u64),
                Some((index + 1) as u64)
            );
            let key = group
                .get("keys")
                .and_then(|keys| keys.get("region"))
                .unwrap();
            match expected_region {
                Some(expected) => assert_eq!(key.as_str(), Some(expected)),
                None => assert!(matches!(key, JsonValue::Null)),
            }
            assert_eq!(
                block.get("rows").and_then(JsonValue::as_array).unwrap()[0]
                    .as_array()
                    .unwrap()[1]
                    .as_u64(),
                Some(3)
            );
        }

        session
            .dataset_apply(
                "split.ols",
                r#"{"op":"filter","column":"x","comparison":"gt","value":1.0}"#,
            )
            .unwrap();
        let filtered_poll = await_job(session.run_method(summary_request).unwrap().as_ref());
        assert_eq!(
            filtered_poll.get("state").and_then(JsonValue::as_str),
            Some("succeeded")
        );
        for block in filtered_poll
            .get("result")
            .and_then(|result| result.get("blocks"))
            .and_then(JsonValue::as_array)
            .unwrap()
        {
            assert_eq!(
                block.get("rows").and_then(JsonValue::as_array).unwrap()[0]
                    .as_array()
                    .unwrap()[1]
                    .as_u64(),
                Some(2),
                "Split Group must use the active filter selection"
            );
        }
        session
            .dataset_apply("split.ols", r#"{"op":"filter","clear":true}"#)
            .unwrap();

        let ols_request = r#"{"contract":"1.0","method_id":"general.reg.ols","dataset_id":"split.ols","profile":"neutral","roles":{"dependent":["y"],"predictors":["x"]},"options":{"include_intercept":true},"seed":7}"#;
        let ols_poll = await_job(session.run_method(ols_request).unwrap().as_ref());
        assert_eq!(
            ols_poll.get("state").and_then(JsonValue::as_str),
            Some("succeeded")
        );
        let ols_blocks = ols_poll
            .get("result")
            .and_then(|result| result.get("blocks"))
            .and_then(JsonValue::as_array)
            .unwrap();
        assert_eq!(ols_blocks.len(), 6);
        let expected_coefficients = [(1.0, 2.0), (-3.0, 3.0), (4.0, 1.0)];
        for (group_index, (expected_intercept, expected_slope)) in
            expected_coefficients.into_iter().enumerate()
        {
            let block = &ols_blocks[group_index * 2];
            let expected_id = format!("split_group_{}_ols.coefficients", group_index + 1);
            assert_eq!(
                block.get("id").and_then(JsonValue::as_str),
                Some(expected_id.as_str())
            );
            let rows = block.get("rows").and_then(JsonValue::as_array).unwrap();
            let intercept = rows[0].as_array().unwrap()[1].as_f64().unwrap();
            let slope = rows[1].as_array().unwrap()[1].as_f64().unwrap();
            assert!((intercept - expected_intercept).abs() < 1.0e-10);
            assert!((slope - expected_slope).abs() < 1.0e-10);
        }

        let script_poll = await_job(
            session
                .run_script("stata", "summarize x", "split.ols")
                .unwrap()
                .as_ref(),
        );
        assert_eq!(
            script_poll.get("state").and_then(JsonValue::as_str),
            Some("succeeded")
        );
        let script_result = script_poll.get("result").unwrap();
        let script_blocks = script_result
            .get("blocks")
            .and_then(JsonValue::as_array)
            .unwrap();
        assert_eq!(script_blocks.len(), 3);
        assert!(script_blocks[0]
            .get("id")
            .and_then(JsonValue::as_str)
            .unwrap()
            .starts_with("script_command_1_split_group_1_"));
        assert_eq!(
            script_blocks[0]
                .get("split_group")
                .and_then(|group| group.get("index"))
                .and_then(JsonValue::as_u64),
            Some(1)
        );
        let before_clear_split = parse_json(&session.dataset_info("split.ols").unwrap()).unwrap();
        assert_eq!(
            before_clear_split
                .get("revision")
                .and_then(JsonValue::as_u64),
            Some(3)
        );
        let cleared_split = parse_json(
            &session
                .dataset_apply("split.ols", r#"{"op":"split","columns":[]}"#)
                .unwrap(),
        )
        .unwrap();
        assert!(cleared_split
            .get("split_cols")
            .and_then(JsonValue::as_array)
            .unwrap()
            .is_empty());
        let plain_poll = await_job(session.run_method(summary_request).unwrap().as_ref());
        assert_eq!(
            plain_poll.get("state").and_then(JsonValue::as_str),
            Some("succeeded")
        );
        let plain_blocks = plain_poll
            .get("result")
            .and_then(|result| result.get("blocks"))
            .and_then(JsonValue::as_array)
            .unwrap();
        assert_eq!(plain_blocks.len(), 1);
        assert!(plain_blocks[0].get("split_group").is_none());
    }

    #[test]
    fn split_with_empty_filter_does_not_fall_back_to_unsplit_rows() {
        let dataset = Dataset::new(
            "split.empty_filter",
            "Empty filtered split",
            3,
            vec![
                Column::new(
                    "group",
                    ColumnData::Str(vec![
                        Some("A".to_owned()),
                        Some("A".to_owned()),
                        Some("B".to_owned()),
                    ]),
                )
                .unwrap(),
                Column::new("x", ColumnData::F64(vec![Some(1.0), Some(2.0), Some(3.0)])).unwrap(),
            ],
        )
        .unwrap();
        let session = new_session();
        session.register_dataset(dataset).unwrap();
        session
            .dataset_apply(
                "split.empty_filter",
                r#"{"op":"split","columns":["group"]}"#,
            )
            .unwrap();
        session
            .dataset_apply(
                "split.empty_filter",
                r#"{"op":"filter","column":"x","comparison":"gt","value":10.0}"#,
            )
            .unwrap();
        let request = r#"{"contract":"1.0","method_id":"general.descriptives.summary","dataset_id":"split.empty_filter","profile":"neutral","roles":{"variables":["x"]},"options":{},"seed":1}"#;
        let poll = await_job(session.run_method(request).unwrap().as_ref());
        assert_eq!(
            poll.get("state").and_then(JsonValue::as_str),
            Some("failed")
        );
        assert_eq!(
            poll.get("error")
                .and_then(|error| error.get("code"))
                .and_then(JsonValue::as_str),
            Some("E_NOT_ENOUGH_OBS")
        );
        assert!(poll.get("result").is_none());
        let info = parse_json(&session.dataset_info("split.empty_filter").unwrap()).unwrap();
        assert_eq!(info.get("revision").and_then(JsonValue::as_u64), Some(2));
        assert_eq!(
            info.get("filter_active").and_then(JsonValue::as_bool),
            Some(true)
        );
    }

    #[test]
    fn a_failed_split_group_does_not_publish_prior_group_results() {
        let dataset = Dataset::new(
            "split.partial_failure",
            "Split partial failure",
            4,
            vec![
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
                Column::new("x", ColumnData::F64(vec![Some(1.0), Some(2.0), None, None])).unwrap(),
            ],
        )
        .unwrap();
        let session = new_session();
        session.register_dataset(dataset).unwrap();
        session
            .dataset_apply(
                "split.partial_failure",
                r#"{"op":"split","columns":["group"]}"#,
            )
            .unwrap();
        let request = r#"{"contract":"1.0","method_id":"general.descriptives.summary","dataset_id":"split.partial_failure","profile":"neutral","roles":{"variables":["x"]},"options":{},"seed":1}"#;
        let poll = await_job(session.run_method(request).unwrap().as_ref());
        assert_eq!(
            poll.get("state").and_then(JsonValue::as_str),
            Some("failed")
        );
        assert_eq!(
            poll.get("error")
                .and_then(|error| error.get("code"))
                .and_then(JsonValue::as_str),
            Some("E_NOT_ENOUGH_OBS")
        );
        assert!(poll.get("result").is_none());
        assert_eq!(
            parse_json(&session.dataset_info("split.partial_failure").unwrap())
                .unwrap()
                .get("revision")
                .and_then(JsonValue::as_u64),
            Some(1)
        );
    }

    #[test]
    fn split_group_limit_fails_the_job_without_partial_result() {
        let row_count = MAX_SPLIT_GROUPS + 1;
        let keys = (0..row_count)
            .map(|value| Some(value as i64))
            .collect::<Vec<_>>();
        let scores = (0..row_count)
            .map(|value| Some(value as f64))
            .collect::<Vec<_>>();
        let dataset = Dataset::new(
            "split.too_many",
            "Too many split groups",
            row_count,
            vec![
                Column::new("key", ColumnData::I64(keys)).unwrap(),
                Column::new("x", ColumnData::F64(scores)).unwrap(),
            ],
        )
        .unwrap();
        let session = new_session();
        session.register_dataset(dataset).unwrap();
        session
            .dataset_apply("split.too_many", r#"{"op":"split","columns":["key"]}"#)
            .unwrap();
        let request = r#"{"contract":"1.0","method_id":"general.descriptives.summary","dataset_id":"split.too_many","profile":"neutral","roles":{"variables":["x"]},"options":{},"seed":1}"#;
        let poll = await_job(session.run_method(request).unwrap().as_ref());
        assert_eq!(
            poll.get("state").and_then(JsonValue::as_str),
            Some("failed")
        );
        assert_eq!(
            poll.get("error")
                .and_then(|error| error.get("code"))
                .and_then(JsonValue::as_str),
            Some("E_INVALID_REQUEST")
        );
        assert!(poll.get("result").is_none());
        assert_eq!(
            parse_json(&session.dataset_info("split.too_many").unwrap())
                .unwrap()
                .get("revision")
                .and_then(JsonValue::as_u64),
            Some(1),
            "failed split analysis must not mutate the dataset"
        );
    }

    #[test]
    fn case_filter_has_a_strict_typed_contract_and_affects_analysis_jobs() {
        let session = new_session();
        session.register_dataset(demo_dataset()).unwrap();
        let marked_missing = parse_json(
            &session
                .dataset_apply(
                    "d1",
                    r#"{"op":"set_user_missing","column":"x","values":[4.0]}"#,
                )
                .unwrap(),
        )
        .unwrap();
        assert_eq!(
            marked_missing.get("revision").and_then(JsonValue::as_u64),
            Some(1)
        );

        for (request, expected_code) in [
            (
                r#"{"op":"filter","column":"x","comparison":"gt"}"#,
                "E_INVALID_REQUEST",
            ),
            (
                r#"{"op":"filter","column":"x","comparison":"gt","value":"1"}"#,
                "E_TYPE_MISMATCH",
            ),
            (
                r#"{"op":"filter","column":"x","comparison":"gt","value":null}"#,
                "E_TYPE_MISMATCH",
            ),
            (
                r#"{"op":"filter","column":"x","comparison":"is_missing","value":null}"#,
                "E_INVALID_REQUEST",
            ),
            (
                r#"{"op":"filter","column":"x","comparison":"greater","value":1.0}"#,
                "E_INVALID_REQUEST",
            ),
            (r#"{"op":"filter","clear":false}"#, "E_INVALID_REQUEST"),
            (
                r#"{"op":"filter","clear":true,"column":"x"}"#,
                "E_INVALID_REQUEST",
            ),
            (
                r#"{"op":"filter","column":"x","comparison":"gt","value":1.0,"extra":true}"#,
                "E_INVALID_REQUEST",
            ),
            (r#"{"op":"filter","clear":true}"#, "E_INVALID_REQUEST"),
        ] {
            let error = session.dataset_apply("d1", request).unwrap_err();
            assert_eq!(
                parse_json(&error.error_json)
                    .unwrap()
                    .get("code")
                    .and_then(JsonValue::as_str),
                Some(expected_code),
                "unexpected error code for {request}"
            );
        }
        let unchanged = parse_json(&session.dataset_info("d1").unwrap()).unwrap();
        assert_eq!(
            unchanged.get("revision").and_then(JsonValue::as_u64),
            Some(1)
        );
        assert_eq!(
            unchanged.get("filter_active").and_then(JsonValue::as_bool),
            Some(false)
        );

        let filter = parse_json(
            &session
                .dataset_apply(
                    "d1",
                    r#"{"op":"filter","column":"x","comparison":"gt","value":1.0}"#,
                )
                .unwrap(),
        )
        .unwrap();
        assert_eq!(filter.get("revision").and_then(JsonValue::as_u64), Some(2));
        assert_eq!(
            filter.get("filter_active").and_then(JsonValue::as_bool),
            Some(true)
        );
        assert_eq!(filter.get("n_rows").and_then(JsonValue::as_u64), Some(4));

        let raw_rows = parse_json(&session.dataset_rows("d1", 0, 4, &[0]).unwrap()).unwrap();
        assert_eq!(
            raw_rows.get("row_count").and_then(JsonValue::as_u64),
            Some(4)
        );
        assert_eq!(
            raw_rows
                .get("columns")
                .and_then(JsonValue::as_array)
                .unwrap()[0]
                .get("values")
                .and_then(JsonValue::as_array)
                .unwrap()
                .last()
                .and_then(JsonValue::as_f64),
            Some(4.0),
            "filtering must not delete or renumber stored cases"
        );
        let raw_profile = parse_json(&session.dataset_column_profile("d1", 0).unwrap()).unwrap();
        assert_eq!(
            raw_profile.get("missing_count").and_then(JsonValue::as_u64),
            Some(1)
        );
        let raw_stats = raw_profile.get("stats").unwrap();
        assert_eq!(raw_stats.get("n").and_then(JsonValue::as_u64), Some(3));
        assert_eq!(raw_stats.get("mean").and_then(JsonValue::as_f64), Some(2.0));

        let request = r#"{"contract":"1.0","method_id":"general.descriptives.summary","dataset_id":"d1","profile":"neutral","roles":{"variables":["x"]},"options":{},"seed":1}"#;
        let summarize_mean = || {
            let poll = await_job(&session.run_method(request).unwrap());
            assert_eq!(
                poll.get("state").and_then(JsonValue::as_str),
                Some("succeeded")
            );
            let row = poll
                .get("result")
                .and_then(|result| result.get("blocks"))
                .and_then(JsonValue::as_array)
                .unwrap()[0]
                .get("rows")
                .and_then(JsonValue::as_array)
                .unwrap()[0]
                .as_array()
                .unwrap();
            (row[1].as_u64().unwrap(), row[3].as_f64().unwrap())
        };
        assert_eq!(summarize_mean(), (2, 2.5));

        let script_poll = await_job(&session.run_script("stata", "summarize x", "d1").unwrap());
        assert_eq!(
            script_poll.get("state").and_then(JsonValue::as_str),
            Some("succeeded")
        );
        let script_result = script_poll.get("result").unwrap();
        assert_eq!(
            script_result.get("dataset_id").and_then(JsonValue::as_str),
            Some("d1")
        );
        assert_eq!(
            script_result
                .get("dataset_revision")
                .and_then(JsonValue::as_u64),
            Some(2)
        );
        let script_row = script_poll
            .get("result")
            .and_then(|result| result.get("blocks"))
            .and_then(JsonValue::as_array)
            .unwrap()[0]
            .get("rows")
            .and_then(JsonValue::as_array)
            .unwrap()[0]
            .as_array()
            .unwrap();
        assert_eq!(script_row[1].as_u64(), Some(2));
        assert_eq!(script_row[3].as_f64(), Some(2.5));

        let undone = parse_json(&session.dataset_undo("d1").unwrap()).unwrap();
        assert_eq!(undone.get("revision").and_then(JsonValue::as_u64), Some(3));
        assert_eq!(
            undone.get("filter_active").and_then(JsonValue::as_bool),
            Some(false)
        );
        assert_eq!(summarize_mean(), (3, 2.0));
        let redone = parse_json(&session.dataset_redo("d1").unwrap()).unwrap();
        assert_eq!(redone.get("revision").and_then(JsonValue::as_u64), Some(4));
        assert_eq!(
            redone.get("filter_active").and_then(JsonValue::as_bool),
            Some(true)
        );
        assert_eq!(summarize_mean(), (2, 2.5));

        let cleared = parse_json(
            &session
                .dataset_apply("d1", r#"{"op":"filter","clear":true}"#)
                .unwrap(),
        )
        .unwrap();
        assert_eq!(cleared.get("revision").and_then(JsonValue::as_u64), Some(5));
        assert_eq!(
            cleared.get("filter_active").and_then(JsonValue::as_bool),
            Some(false)
        );
        assert_eq!(summarize_mean(), (3, 2.0));
        let undo_clear = parse_json(&session.dataset_undo("d1").unwrap()).unwrap();
        assert_eq!(
            undo_clear.get("revision").and_then(JsonValue::as_u64),
            Some(6)
        );
        assert_eq!(
            undo_clear.get("filter_active").and_then(JsonValue::as_bool),
            Some(true)
        );
        assert_eq!(summarize_mean(), (2, 2.5));
    }

    #[test]
    fn compound_case_filter_is_strict_reversible_and_used_by_analysis_jobs() {
        let session = new_session();
        session.register_dataset(demo_dataset()).unwrap();
        let initial = parse_json(&session.dataset_info("d1").unwrap()).unwrap();
        let invalid_requests = [
            (r#"{"op":"filter_group"}"#, "E_INVALID_REQUEST"),
            (
                r#"{"op":"filter_group","logic":"xor","conditions":[{"column":"x","comparison":"gt","value":1.0},{"column":"group","comparison":"eq","value":"A"}]}"#,
                "E_INVALID_REQUEST",
            ),
            (
                r#"{"op":"filter_group","logic":"and","conditions":[]}"#,
                "E_INVALID_REQUEST",
            ),
            (
                r#"{"op":"filter_group","logic":"and","conditions":[{"column":"x","comparison":"gt","value":1.0}]}"#,
                "E_INVALID_REQUEST",
            ),
            (
                r#"{"op":"filter_group","logic":"and","conditions":[{"column":"x","comparison":"gt","value":"1"},{"column":"group","comparison":"eq","value":"A"}]}"#,
                "E_TYPE_MISMATCH",
            ),
            (
                r#"{"op":"filter_group","logic":"or","conditions":[{"column":"group","comparison":"is_missing","value":null},{"column":"x","comparison":"eq","value":1.0}]}"#,
                "E_INVALID_REQUEST",
            ),
            (
                r#"{"op":"filter_group","logic":"and","conditions":[{"column":"x","comparison":"gt","value":1.0,"extra":true},{"column":"group","comparison":"eq","value":"A"}]}"#,
                "E_INVALID_REQUEST",
            ),
            (
                r#"{"op":"filter_group","logic":"and","conditions":[{"column":"missing","comparison":"is_missing"},{"column":"group","comparison":"eq","value":"A"}]}"#,
                "E_INVALID_REQUEST",
            ),
            (
                r#"{"op":"filter_group","logic":"and","conditions":[{"column":"x","comparison":"gt"},{"column":"group","comparison":"eq","value":"A"}]}"#,
                "E_INVALID_REQUEST",
            ),
            (
                r#"{"op":"filter_group","logic":"and","conditions":[{"logic":"or","conditions":[{"column":"x","comparison":"gt","value":1.0},{"column":"group","comparison":"eq","value":"A"}]},{"column":"x","comparison":"gt","value":1.0}]}"#,
                "E_INVALID_REQUEST",
            ),
            (
                r#"{"op":"filter_group","logic":"and","conditions":[{"column":"x","comparison":"gt","value":1.0},{"column":"group","comparison":"eq","value":"A"}],"extra":true}"#,
                "E_INVALID_REQUEST",
            ),
        ];
        for (request, expected_code) in invalid_requests {
            let error = session.dataset_apply("d1", request).unwrap_err();
            assert_eq!(bridge_error_code(&error), expected_code, "{request}");
            assert_eq!(
                parse_json(&session.dataset_info("d1").unwrap()).unwrap(),
                initial,
                "invalid compound filter mutated the dataset: {request}"
            );
        }
        let too_many = format!(
            "{{\"op\":\"filter_group\",\"logic\":\"and\",\"conditions\":[{}]}}",
            (0..=MAX_FILTER_PREDICATES)
                .map(|_| r#"{"column":"x","comparison":"gt","value":1.0}"#)
                .collect::<Vec<_>>()
                .join(",")
        );
        let too_many_error = session.dataset_apply("d1", &too_many).unwrap_err();
        assert_eq!(bridge_error_code(&too_many_error), "E_INVALID_REQUEST");
        assert_eq!(
            parse_json(&session.dataset_info("d1").unwrap()).unwrap(),
            initial
        );

        let summary_request = r#"{"contract":"1.0","method_id":"general.descriptives.summary","dataset_id":"d1","profile":"neutral","roles":{"variables":["x"]},"options":{},"seed":1}"#;
        let summarize = || {
            let poll = await_job(&session.run_method(summary_request).unwrap());
            assert_eq!(
                poll.get("state").and_then(JsonValue::as_str),
                Some("succeeded")
            );
            let row = poll
                .get("result")
                .and_then(|result| result.get("blocks"))
                .and_then(JsonValue::as_array)
                .unwrap()[0]
                .get("rows")
                .and_then(JsonValue::as_array)
                .unwrap()[0]
                .as_array()
                .unwrap();
            (row[1].as_u64().unwrap(), row[3].as_f64().unwrap())
        };

        let exactly_max_conditions = format!(
            r#"{{"op":"filter_group","logic":"and","conditions":[{}]}}"#,
            (0..MAX_FILTER_PREDICATES)
                .map(|_| r#"{"column":"x","comparison":"gte","value":1.0}"#)
                .collect::<Vec<_>>()
                .join(",")
        );
        let max_filter = parse_json(
            &session
                .dataset_apply("d1", &exactly_max_conditions)
                .unwrap(),
        )
        .unwrap();
        assert_eq!(
            max_filter.get("revision").and_then(JsonValue::as_u64),
            Some(1)
        );
        assert_eq!(summarize(), (4, 2.5));
        let undo_max_filter = parse_json(&session.dataset_undo("d1").unwrap()).unwrap();
        assert_eq!(
            undo_max_filter.get("revision").and_then(JsonValue::as_u64),
            Some(2)
        );
        assert_eq!(summarize(), (4, 2.5));

        let and_filter = parse_json(
            &session
                .dataset_apply(
                    "d1",
                    r#"{"op":"filter_group","logic":"and","conditions":[{"column":"x","comparison":"gt","value":1.0},{"column":"group","comparison":"eq","value":"A"}]}"#,
                )
                .unwrap(),
        )
        .unwrap();
        assert_eq!(
            and_filter.get("revision").and_then(JsonValue::as_u64),
            Some(3)
        );
        assert_eq!(summarize(), (1, 2.0));

        let or_filter = parse_json(
            &session
                .dataset_apply(
                    "d1",
                    r#"{"op":"filter_group","logic":"or","conditions":[{"column":"group","comparison":"is_missing"},{"column":"x","comparison":"eq","value":1.0}]}"#,
                )
                .unwrap(),
        )
        .unwrap();
        assert_eq!(
            or_filter.get("revision").and_then(JsonValue::as_u64),
            Some(4)
        );
        assert_eq!(summarize(), (2, 2.5));

        let raw_rows = parse_json(&session.dataset_rows("d1", 0, 4, &[0]).unwrap()).unwrap();
        assert_eq!(
            raw_rows
                .get("columns")
                .and_then(JsonValue::as_array)
                .unwrap()[0]
                .get("values")
                .and_then(JsonValue::as_array)
                .unwrap()
                .iter()
                .map(JsonValue::as_f64)
                .collect::<Vec<_>>(),
            vec![Some(1.0), Some(2.0), Some(3.0), Some(4.0)],
            "compound filters select analysis rows without deleting stored cases"
        );

        let undone = parse_json(&session.dataset_undo("d1").unwrap()).unwrap();
        assert_eq!(undone.get("revision").and_then(JsonValue::as_u64), Some(5));
        assert_eq!(summarize(), (1, 2.0));
        let redone = parse_json(&session.dataset_redo("d1").unwrap()).unwrap();
        assert_eq!(redone.get("revision").and_then(JsonValue::as_u64), Some(6));
        assert_eq!(summarize(), (2, 2.5));
    }

    #[test]
    fn case_filter_json_values_match_all_storage_types_without_coercion() {
        let session = new_session();
        let columns = vec![
            Column::new("real", ColumnData::F64(vec![Some(1.0), Some(2.0)])).unwrap(),
            Column::new("integer", ColumnData::I64(vec![Some(-1), Some(1)])).unwrap(),
            Column::new(
                "text",
                ColumnData::Str(vec![Some("a".to_owned()), Some("b".to_owned())]),
            )
            .unwrap(),
            Column::new("boolean", ColumnData::Bool(vec![Some(false), Some(true)])).unwrap(),
            Column::new("day", ColumnData::Date(vec![Some(-1), Some(1)])).unwrap(),
            Column::new("instant", ColumnData::DateTime(vec![Some(-1), Some(1)])).unwrap(),
        ];
        session
            .register_dataset(Dataset::new("typed-filter", "Typed filter", 2, columns).unwrap())
            .unwrap();

        for (request, expected_revision) in [
            (
                r#"{"op":"filter","column":"real","comparison":"gt","value":1.5}"#,
                1_u64,
            ),
            (
                r#"{"op":"filter","column":"integer","comparison":"gt","value":0}"#,
                2_u64,
            ),
            (
                r#"{"op":"filter","column":"text","comparison":"gte","value":"b"}"#,
                3_u64,
            ),
            (
                r#"{"op":"filter","column":"boolean","comparison":"eq","value":true}"#,
                4_u64,
            ),
            (
                r#"{"op":"filter","column":"day","comparison":"gt","value":0}"#,
                5_u64,
            ),
            (
                r#"{"op":"filter","column":"instant","comparison":"gt","value":0}"#,
                6_u64,
            ),
            (
                r#"{"op":"filter","column":"day","comparison":"is_missing"}"#,
                7_u64,
            ),
            (
                r#"{"op":"filter","column":"instant","comparison":"is_not_missing"}"#,
                8_u64,
            ),
        ] {
            let info =
                parse_json(&session.dataset_apply("typed-filter", request).unwrap()).unwrap();
            assert_eq!(
                info.get("revision").and_then(JsonValue::as_u64),
                Some(expected_revision)
            );
            assert_eq!(
                info.get("filter_active").and_then(JsonValue::as_bool),
                Some(true)
            );
        }

        let before = parse_json(&session.dataset_info("typed-filter").unwrap()).unwrap();
        for request in [
            r#"{"op":"filter","column":"real","comparison":"gt","value":"1"}"#,
            r#"{"op":"filter","column":"integer","comparison":"gt","value":1.0}"#,
            r#"{"op":"filter","column":"text","comparison":"eq","value":1}"#,
            r#"{"op":"filter","column":"boolean","comparison":"eq","value":"true"}"#,
            r#"{"op":"filter","column":"day","comparison":"gt","value":0.5}"#,
            r#"{"op":"filter","column":"instant","comparison":"gt","value":0.5}"#,
        ] {
            let error = session.dataset_apply("typed-filter", request).unwrap_err();
            assert_eq!(
                parse_json(&error.error_json)
                    .unwrap()
                    .get("code")
                    .and_then(JsonValue::as_str),
                Some("E_TYPE_MISMATCH"),
                "unexpected error code for {request}"
            );
            assert_eq!(
                parse_json(&session.dataset_info("typed-filter").unwrap()).unwrap(),
                before,
                "wrong-typed comparison mutated the active filter"
            );
        }
    }

    #[test]
    fn sem_model_indicators_require_numeric_scale_or_ordinal_measure() {
        let fixture: JsonValue = parse_json(include_str!(
            "../tests/fixtures/model-project-contract-v1.json"
        ))
        .unwrap();
        let model_request = fixture.get("model_request").unwrap();
        let method_id = model_request
            .get("method_id")
            .and_then(JsonValue::as_str)
            .unwrap();
        let profile = model_request
            .get("profile")
            .and_then(JsonValue::as_str)
            .unwrap();
        let mut nominal_model = model_request.get("model").unwrap().clone();
        assert!(replace_json_path(
            &mut nominal_model,
            &[
                "constructs".to_owned(),
                "0".to_owned(),
                "indicators".to_owned(),
                "0".to_owned(),
            ],
            JsonValue::string("nominal_score")
        ));
        let mut ordinal_model = model_request.get("model").unwrap().clone();
        assert!(replace_json_path(
            &mut ordinal_model,
            &[
                "constructs".to_owned(),
                "0".to_owned(),
                "indicators".to_owned(),
                "0".to_owned(),
            ],
            JsonValue::string("ordinal_score")
        ));

        let session = new_session();
        let x = Column::new(
            "x",
            ColumnData::F64(vec![Some(1.0), Some(2.0), Some(3.0), Some(4.0)]),
        )
        .unwrap();
        let y = Column::new(
            "y",
            ColumnData::F64(vec![Some(6.0), Some(6.5), Some(7.0), Some(7.5)]),
        )
        .unwrap();
        let nominal_score = Column::new(
            "nominal_score",
            ColumnData::F64(vec![Some(1.0), Some(2.0), Some(3.0), Some(4.0)]),
        )
        .unwrap()
        .with_measure(Measure::Nominal);
        let ordinal_score = Column::new(
            "ordinal_score",
            ColumnData::I64(vec![Some(1), Some(2), Some(3), Some(4)]),
        )
        .unwrap()
        .with_measure(Measure::Ordinal);
        session
            .register_dataset(
                Dataset::new(
                    "d1",
                    "SEM measurement guards",
                    4,
                    vec![x, y, nominal_score, ordinal_score],
                )
                .unwrap(),
            )
            .unwrap();

        let nominal_response = parse_json(&session.validate_request(&sem_model_request(
            method_id,
            profile,
            &nominal_model,
        )))
        .unwrap();
        assert_eq!(
            validation_issue_code(&nominal_response),
            "E_INVALID_REQUEST"
        );
        let ordinal_response = parse_json(&session.validate_request(&sem_model_request(
            method_id,
            profile,
            &ordinal_model,
        )))
        .unwrap();
        assert_eq!(
            validation_issue_code(&ordinal_response),
            "E_METHOD_NOT_IMPLEMENTED",
            "numeric ordinal indicators pass structural validation, but estimation remains unavailable"
        );
    }

    #[test]
    fn splsm_import_is_bounded_and_rejects_unsupported_xml_without_mutation() {
        let session = new_session();
        session.register_dataset(demo_dataset()).unwrap();
        let before = parse_json(&session.dataset_info("d1").unwrap()).unwrap();
        let invalid_documents: &[&[u8]] = &[
            b"<model><latent id=\"c1\" name=\"A\"></model>",
            b"<model><extension/></model>",
            b"<model><manifest id=\"m1\" name=\"x\"/><latent id=\"c1\" name=\"A\"/><connection source=\"missing\" target=\"m1\"/></model>",
            b"<model><manifest id=\"m1\" name=\"x\"/><manifest id=\"m1\" name=\"y\"/></model>",
            b"<model><manifest id=\"m1\" name=\"x\"/><latent id=\"c1\" name=\"A\"/><manifest id=\"m2\" name=\"y\"/><connection source=\"c1\" target=\"m1\"/><connection source=\"m2\" target=\"c1\"/></model>",
        ];
        for document in invalid_documents {
            let path = temp_file_path("splsm");
            std::fs::write(&path, document).unwrap();
            let error = session
                .model_import(path.to_str().unwrap(), "splsm")
                .unwrap_err();
            assert_eq!(bridge_error_code(&error), "E_FILE_FORMAT_UNSUPPORTED");
            std::fs::remove_file(path).unwrap();
            assert_eq!(
                parse_json(&session.dataset_info("d1").unwrap()).unwrap(),
                before,
                "rejected model import must not mutate session datasets"
            );
        }

        let oversized_path = temp_file_path("splsm");
        let oversized_file = std::fs::File::create(&oversized_path).unwrap();
        oversized_file
            .set_len(super::MAX_MODEL_IMPORT_FILE_BYTES + 1)
            .unwrap();
        drop(oversized_file);
        let oversized_error = session
            .model_import(oversized_path.to_str().unwrap(), "splsm")
            .unwrap_err();
        assert_eq!(
            bridge_error_code(&oversized_error),
            "E_FILE_FORMAT_UNSUPPORTED"
        );
        std::fs::remove_file(oversized_path).unwrap();

        let missing_path = temp_file_path("splsm");
        let missing_error = session
            .model_import(missing_path.to_str().unwrap(), "splsm")
            .unwrap_err();
        assert_eq!(bridge_error_code(&missing_error), "E_FILE_IO");
        let directory_path = std::env::temp_dir();
        let directory_error = session
            .model_import(directory_path.to_str().unwrap(), "splsm")
            .unwrap_err();
        assert_eq!(
            bridge_error_code(&directory_error),
            "E_FILE_FORMAT_UNSUPPORTED"
        );
        assert_eq!(
            parse_json(&session.dataset_info("d1").unwrap()).unwrap(),
            before,
            "failed or oversized imports must not mutate session datasets"
        );
    }

    #[test]
    fn sem_model_contract_is_structurally_validated_without_claiming_estimation_or_projects() {
        let fixture: JsonValue = parse_json(include_str!(
            "../tests/fixtures/model-project-contract-v1.json"
        ))
        .unwrap();
        let expected_capabilities = fixture
            .get("model_project_capabilities")
            .expect("model/project capabilities fixture");
        let info = parse_json(&engine_info()).unwrap();
        assert_eq!(
            info.get("model_project_capabilities"),
            Some(expected_capabilities)
        );
        assert!(!info
            .get("methods_implemented")
            .and_then(JsonValue::as_array)
            .unwrap()
            .iter()
            .any(|method| method.as_str().is_some_and(|id| id.starts_with("sem."))));

        let model_request = fixture.get("model_request").unwrap();
        let method_id = model_request
            .get("method_id")
            .and_then(JsonValue::as_str)
            .unwrap();
        let profile = model_request
            .get("profile")
            .and_then(JsonValue::as_str)
            .unwrap();
        let expected_code = model_request
            .get("expected_code")
            .and_then(JsonValue::as_str)
            .unwrap();
        let model = model_request.get("model").unwrap();
        let session = new_session();
        session.register_dataset(demo_dataset()).unwrap();
        let before = parse_json(&session.dataset_info("d1").unwrap()).unwrap();

        let valid_request = sem_model_request(method_id, profile, model);
        let valid_response = parse_json(&session.validate_request(&valid_request)).unwrap();
        assert_eq!(validation_issue_code(&valid_response), expected_code);
        assert_eq!(
            bridge_error_code(&session.run_method(&valid_request).err().unwrap()),
            expected_code,
            "valid structure must not be silently ignored by run_method"
        );

        for case in fixture
            .get("invalid_model_mutations")
            .and_then(JsonValue::as_array)
            .unwrap()
        {
            let mut mutated = model.clone();
            let path = case
                .get("path")
                .and_then(JsonValue::as_array)
                .unwrap()
                .iter()
                .map(|part| part.as_str().unwrap().to_owned())
                .collect::<Vec<_>>();
            assert!(replace_json_path(
                &mut mutated,
                &path,
                case.get("value").unwrap().clone()
            ));
            let request = sem_model_request(method_id, profile, &mutated);
            let response = parse_json(&session.validate_request(&request)).unwrap();
            assert_eq!(
                validation_issue_code(&response),
                case.get("expected_code")
                    .and_then(JsonValue::as_str)
                    .unwrap(),
                "unexpected validation for fixture case {}",
                case.get("id").and_then(JsonValue::as_str).unwrap()
            );
        }

        let mut oversized_model = model.clone();
        if let JsonValue::Object(fields) = &mut oversized_model {
            if let Some(JsonValue::Array(constructs)) = fields.get_mut("constructs") {
                let template = constructs.first().unwrap().clone();
                while constructs.len() <= super::MAX_MODEL_CONSTRUCTS {
                    constructs.push(template.clone());
                }
            }
        }
        let oversized_request = sem_model_request(method_id, profile, &oversized_model);
        let oversized_response = parse_json(&session.validate_request(&oversized_request)).unwrap();
        assert_eq!(
            validation_issue_code(&oversized_response),
            "E_INVALID_REQUEST",
            "model construct limits must be enforced"
        );

        let non_sem_request = sem_model_request("general.descriptives.summary", "neutral", model);
        let non_sem_validation = parse_json(&session.validate_request(&non_sem_request)).unwrap();
        assert_eq!(
            validation_issue_code(&non_sem_validation),
            "E_INVALID_REQUEST"
        );
        assert_eq!(
            bridge_error_code(&session.run_method(&non_sem_request).err().unwrap()),
            "E_INVALID_REQUEST"
        );
        let unknown_method_request = sem_model_request("sem.unknown.method", profile, model);
        assert_eq!(
            bridge_error_code(&session.run_method(&unknown_method_request).err().unwrap()),
            "E_UNKNOWN_METHOD"
        );

        let splsm_path = concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/tests/fixtures/splsm-structural-subset-v1.xml"
        );
        let imported_model = parse_json(
            &session
                .model_import(splsm_path, "SPLSM")
                .expect("supported .splsm structural subset"),
        )
        .unwrap();
        assert_eq!(
            Some(&imported_model),
            fixture.get("splsm_import_result"),
            "model-import result must match the versioned golden contract"
        );
        let ffi_imported_model = parse_json(
            &session
                .ffi_model_import(splsm_path.to_owned(), "splsm".to_owned())
                .unwrap(),
        )
        .unwrap();
        assert_eq!(ffi_imported_model, imported_model);
        let wf1_path = temp_file_path("wf1");
        assert!(!wf1_path.exists());
        let wf1_error = session
            .model_import(wf1_path.to_str().unwrap(), "wf1")
            .unwrap_err();
        assert_eq!(bridge_error_code(&wf1_error), "E_METHOD_NOT_IMPLEMENTED");
        assert!(
            !wf1_path.exists(),
            "unsupported WF1 import must not create a file"
        );
        let unknown_format_error = session
            .model_import("unused.unknown", "unknown")
            .unwrap_err();
        assert_eq!(
            bridge_error_code(&unknown_format_error),
            "E_FILE_FORMAT_UNSUPPORTED"
        );
        let project_fixture: JsonValue =
            parse_json(include_str!("../tests/fixtures/sforge-project-v1.json")).unwrap();
        let project_request = project_fixture.get("project_request").unwrap();
        let expected_open = project_fixture.get("project_open_result").unwrap();
        let sforge_fixture_path = concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/tests/fixtures/sforge-project-v1.sforge"
        );
        let fixture_open = parse_json(&session.project_open(sforge_fixture_path).unwrap()).unwrap();
        assert_eq!(
            Some(&fixture_open),
            Some(expected_open),
            "fixture-backed .sforge open must preserve its v1 project and dataset binding"
        );

        let project_path = temp_file_path("sforge");
        let save_result = parse_json(
            &session
                .project_save(project_path.to_str().unwrap(), &project_request.to_json())
                .unwrap(),
        )
        .unwrap();
        assert_eq!(
            save_result.get("status").and_then(JsonValue::as_str),
            Some("saved")
        );
        assert_eq!(
            save_result.get("dataset_binding"),
            expected_open.get("dataset_binding")
        );
        let round_trip = parse_json(
            &session
                .project_open(project_path.to_str().unwrap())
                .unwrap(),
        )
        .unwrap();
        assert_eq!(
            Some(&round_trip),
            Some(expected_open),
            "save/open round trip must match the fixture-backed project result"
        );
        std::fs::remove_file(project_path).unwrap();
        assert_eq!(
            parse_json(&session.dataset_info("d1").unwrap()).unwrap(),
            before,
            "model validation, project save, and project open must not mutate session data"
        );
    }

    #[test]
    fn sforge_project_v1_rejects_stale_malformed_and_failed_io_without_mutation() {
        let project_fixture: JsonValue =
            parse_json(include_str!("../tests/fixtures/sforge-project-v1.json")).unwrap();
        let project_request = project_fixture.get("project_request").unwrap().to_json();
        let fixture_path = concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/tests/fixtures/sforge-project-v1.sforge"
        );

        let session = new_session();
        session.register_dataset(demo_dataset()).unwrap();
        let initial_info = parse_json(&session.dataset_info("d1").unwrap()).unwrap();

        let malformed_path = temp_file_path("sforge");
        std::fs::write(&malformed_path, b"not a ZIP archive").unwrap();
        let malformed_error = session
            .project_open(malformed_path.to_str().unwrap())
            .unwrap_err();
        assert_eq!(
            bridge_error_code(&malformed_error),
            "E_FILE_FORMAT_UNSUPPORTED"
        );
        assert_eq!(
            parse_json(&session.dataset_info("d1").unwrap()).unwrap(),
            initial_info,
            "malformed project archives must not mutate datasets"
        );
        std::fs::remove_file(malformed_path).unwrap();

        let oversized_path = temp_file_path("sforge");
        let oversized_file = std::fs::File::create(&oversized_path).unwrap();
        oversized_file
            .set_len(super::sforge::MAX_ARCHIVE_BYTES + 1)
            .unwrap();
        drop(oversized_file);
        let oversized_error = session
            .project_open(oversized_path.to_str().unwrap())
            .unwrap_err();
        assert_eq!(
            bridge_error_code(&oversized_error),
            "E_FILE_FORMAT_UNSUPPORTED"
        );
        assert_eq!(
            parse_json(&session.dataset_info("d1").unwrap()).unwrap(),
            initial_info,
            "oversized project archives must not mutate datasets"
        );
        std::fs::remove_file(oversized_path).unwrap();

        let missing_dataset_session = new_session();
        let missing_dataset_error = missing_dataset_session
            .project_open(fixture_path)
            .unwrap_err();
        assert_eq!(
            bridge_error_code(&missing_dataset_error),
            "E_DATASET_NOT_FOUND"
        );

        let stale_session = new_session();
        stale_session.register_dataset(demo_dataset()).unwrap();
        stale_session
            .dataset_apply(
                "d1",
                r#"{"op":"edit_cell","column":"x","row":0,"value":1.5}"#,
            )
            .unwrap();
        let stale_before = parse_json(&stale_session.dataset_info("d1").unwrap()).unwrap();
        let stale_error = stale_session.project_open(fixture_path).unwrap_err();
        assert_eq!(bridge_error_code(&stale_error), "E_INVALID_REQUEST");
        assert_eq!(
            parse_json(&stale_session.dataset_info("d1").unwrap()).unwrap(),
            stale_before,
            "stale project detection must not mutate the current dataset"
        );

        let incompatible_session = new_session();
        let changed_x = Column::new(
            "x",
            ColumnData::F64(vec![Some(1.5), Some(2.0), Some(3.0), Some(4.0)]),
        )
        .unwrap();
        let same_y = Column::new(
            "y",
            ColumnData::F64(vec![Some(6.0), Some(6.5), Some(7.0), Some(7.5)]),
        )
        .unwrap();
        let same_group = Column::new(
            "group",
            ColumnData::Str(vec![
                Some("A".to_owned()),
                Some("A".to_owned()),
                Some("B".to_owned()),
                None,
            ]),
        )
        .unwrap();
        incompatible_session
            .register_dataset(
                Dataset::new("d1", "Demo", 4, vec![changed_x, same_y, same_group]).unwrap(),
            )
            .unwrap();
        let incompatible_before =
            parse_json(&incompatible_session.dataset_info("d1").unwrap()).unwrap();
        let incompatible_error = incompatible_session.project_open(fixture_path).unwrap_err();
        assert_eq!(
            bridge_error_code(&incompatible_error),
            "E_INVALID_REQUEST",
            "same ID/revision with different contents must fail the stored fingerprint"
        );
        assert_eq!(
            parse_json(&incompatible_session.dataset_info("d1").unwrap()).unwrap(),
            incompatible_before,
            "incompatible dataset detection must not mutate session data"
        );

        let unchanged_path = temp_file_path("sforge");
        let sentinel = b"existing destination must survive failed validation";
        std::fs::write(&unchanged_path, sentinel).unwrap();
        let invalid_save = session
            .project_save(unchanged_path.to_str().unwrap(), "{}")
            .unwrap_err();
        assert_eq!(bridge_error_code(&invalid_save), "E_INVALID_REQUEST");
        assert_eq!(std::fs::read(&unchanged_path).unwrap(), sentinel);
        std::fs::remove_file(unchanged_path).unwrap();

        let destination_directory = temp_file_path("sforge-target-dir");
        std::fs::create_dir(&destination_directory).unwrap();
        let marker_path = destination_directory.join("marker.txt");
        std::fs::write(&marker_path, b"keep").unwrap();
        let directory_save_error = session
            .project_save(destination_directory.to_str().unwrap(), &project_request)
            .unwrap_err();
        assert_eq!(bridge_error_code(&directory_save_error), "E_FILE_IO");
        assert_eq!(std::fs::read(&marker_path).unwrap(), b"keep");
        let temporary_prefix = format!(
            "{}.tmp-{}-",
            destination_directory.file_name().unwrap().to_string_lossy(),
            std::process::id()
        );
        assert!(!std::fs::read_dir(destination_directory.parent().unwrap())
            .unwrap()
            .filter_map(Result::ok)
            .any(|entry| entry
                .file_name()
                .to_string_lossy()
                .starts_with(&temporary_prefix)));
        assert_eq!(
            parse_json(&session.dataset_info("d1").unwrap()).unwrap(),
            initial_info,
            "failed atomic publication must preserve both destination and session state"
        );
        std::fs::remove_dir_all(destination_directory).unwrap();
    }

    fn validation_issues(response: &JsonValue) -> &[JsonValue] {
        response
            .get("issues")
            .and_then(JsonValue::as_array)
            .unwrap_or(&[])
    }

    fn validation_issue_for_column<'a>(response: &'a JsonValue, column: &str) -> &'a JsonValue {
        validation_issues(response)
            .iter()
            .find(|issue| issue.get("column").and_then(JsonValue::as_str) == Some(column))
            .unwrap_or_else(|| panic!("no validation issue reported for column {column}"))
    }

    fn fix_action_id(issue: &JsonValue) -> Option<&str> {
        issue
            .get("fix")
            .and_then(|fix| fix.get("action_id"))
            .and_then(JsonValue::as_str)
    }

    fn guard_dataset() -> Dataset {
        let y = Column::new(
            "y",
            ColumnData::F64(vec![Some(1.0), Some(2.0), Some(3.0), Some(5.0)]),
        )
        .unwrap();
        let constant = Column::new("constant", ColumnData::F64(vec![Some(2.0); 4])).unwrap();
        let gappy = Column::new(
            "gappy",
            ColumnData::F64(vec![Some(1.0), None, Some(3.0), Some(5.0)]),
        )
        .unwrap();
        let empty = Column::new("empty", ColumnData::F64(vec![None; 4])).unwrap();
        let code = Column::new(
            "code",
            ColumnData::F64(vec![Some(1.0), Some(2.0), Some(1.0), Some(2.0)]),
        )
        .unwrap()
        .with_measure(Measure::Nominal);
        let user_missing = Column::new(
            "user_missing",
            ColumnData::F64(vec![Some(1.0), Some(2.0), Some(99.0), Some(4.0)]),
        )
        .unwrap()
        .with_user_missing(vec![Value::F64(99.0)])
        .unwrap();
        Dataset::new(
            "d1",
            "Guard",
            4,
            vec![y, constant, gappy, empty, code, user_missing],
        )
        .unwrap()
    }

    fn ols_guard_request(predictors: &[&str]) -> String {
        let predictors = predictors
            .iter()
            .map(|name| format!("\"{name}\""))
            .collect::<Vec<_>>()
            .join(",");
        format!(
            "{{\"contract\":\"1.0\",\"method_id\":\"general.reg.ols\",\"dataset_id\":\"d1\",\"profile\":\"neutral\",\"roles\":{{\"dependent\":[\"y\"],\"predictors\":[{predictors}]}},\"options\":{{\"include_intercept\":true}},\"seed\":3}}"
        )
    }

    #[test]
    fn validation_collects_every_structural_issue_in_one_response() {
        let session = new_session();
        session.register_dataset(guard_dataset()).unwrap();
        let request = r#"{"contract":"1.0","method_id":"general.reg.ols","dataset_id":"d1","profile":"neutral","roles":{"dependent":["y"],"nope":["y"],"predictors":[]},"options":{"unknown_option":true},"seed":3}"#;
        let response = parse_json(&session.validate_request(request)).unwrap();
        assert_eq!(response.get("ok").and_then(JsonValue::as_bool), Some(false));
        let issues = validation_issues(&response);
        assert_eq!(issues.len(), 3, "every structural problem is reported");
        assert_eq!(
            issues[0].get("slot").and_then(JsonValue::as_str),
            Some("nope")
        );
        assert_eq!(
            issues[0].get("severity").and_then(JsonValue::as_str),
            Some("error")
        );
        assert_eq!(
            issues[1].get("slot").and_then(JsonValue::as_str),
            Some("predictors")
        );
        assert!(matches!(issues[2].get("slot"), Some(JsonValue::Null)));
        assert!(issues.iter().all(
            |issue| issue.get("code").and_then(JsonValue::as_str) == Some("E_INVALID_REQUEST")
        ));
    }

    #[test]
    fn validation_warns_about_missing_and_constant_variables_without_failing() {
        let session = new_session();
        session.register_dataset(guard_dataset()).unwrap();
        let request = ols_guard_request(&["constant", "gappy"]);
        let response = parse_json(&session.validate_request(&request)).unwrap();
        assert_eq!(
            response.get("ok").and_then(JsonValue::as_bool),
            Some(true),
            "warnings leave an otherwise valid request runnable"
        );
        let constant = validation_issue_for_column(&response, "constant");
        assert_eq!(
            constant.get("code").and_then(JsonValue::as_str),
            Some("E_ZERO_VARIANCE")
        );
        assert_eq!(
            constant.get("severity").and_then(JsonValue::as_str),
            Some("warning")
        );
        assert_eq!(fix_action_id(constant), Some("drop_zero_variance_column"));
        let gappy = validation_issue_for_column(&response, "gappy");
        assert_eq!(
            gappy.get("code").and_then(JsonValue::as_str),
            Some("E_NOT_ENOUGH_OBS")
        );
        assert_eq!(fix_action_id(gappy), Some("drop_missing_rows"));
        assert_eq!(
            gappy
                .get("fix")
                .and_then(|fix| fix.get("payload"))
                .and_then(|payload| payload.get("missing_count")),
            Some(&JsonValue::number_u64(1))
        );
        assert_eq!(validation_issues(&response).len(), 2);
    }

    #[test]
    fn validation_rejects_a_fully_missing_variable_without_a_repair() {
        let session = new_session();
        session.register_dataset(guard_dataset()).unwrap();
        let request = ols_guard_request(&["empty"]);
        let response = parse_json(&session.validate_request(&request)).unwrap();
        assert_eq!(response.get("ok").and_then(JsonValue::as_bool), Some(false));
        let issue = validation_issue_for_column(&response, "empty");
        assert_eq!(
            issue.get("code").and_then(JsonValue::as_str),
            Some("E_NOT_ENOUGH_OBS")
        );
        assert_eq!(
            issue.get("severity").and_then(JsonValue::as_str),
            Some("error")
        );
        assert!(matches!(issue.get("fix"), Some(JsonValue::Null)));
    }

    #[test]
    fn validation_offers_a_measurement_change_for_a_nominal_numeric_column() {
        let session = new_session();
        session.register_dataset(guard_dataset()).unwrap();
        let request = ols_guard_request(&["code"]);
        let response = parse_json(&session.validate_request(&request)).unwrap();
        assert_eq!(response.get("ok").and_then(JsonValue::as_bool), Some(false));
        let issue = validation_issue_for_column(&response, "code");
        assert_eq!(fix_action_id(issue), Some("change_measure"));
        let payload = issue
            .get("fix")
            .and_then(|fix| fix.get("payload"))
            .expect("measurement fix carries a payload");
        assert_eq!(
            payload.get("current_measure").and_then(JsonValue::as_str),
            Some("nominal")
        );
        assert_eq!(
            payload.get("suggested_measure").and_then(JsonValue::as_str),
            Some("scale")
        );
        assert_eq!(validation_issues(&response).len(), 1);
    }

    #[test]
    fn validation_treats_user_missing_values_as_missing() {
        let session = new_session();
        session.register_dataset(guard_dataset()).unwrap();
        let request = ols_guard_request(&["user_missing"]);
        let response = parse_json(&session.validate_request(&request)).unwrap();
        assert_eq!(response.get("ok").and_then(JsonValue::as_bool), Some(true));
        let issue = validation_issue_for_column(&response, "user_missing");
        assert_eq!(fix_action_id(issue), Some("drop_missing_rows"));
        assert_eq!(
            issue
                .get("fix")
                .and_then(|fix| fix.get("payload"))
                .and_then(|payload| payload.get("missing_count")),
            Some(&JsonValue::number_u64(1))
        );
    }

    #[test]
    fn request_validation_and_table_export_reject_or_escape_safely() {
        let session = new_session();
        session.register_dataset(demo_dataset()).unwrap();
        let request = r#"{"contract":"1.0","method_id":"general.reg.ols","dataset_id":"d1","profile":"neutral","roles":{"dependent":["y"],"predictors":["x"]},"options":{"include_intercept":true},"seed":3}"#;
        let validation = parse_json(&session.validate_request(request)).unwrap();
        assert_eq!(
            validation.get("ok").and_then(JsonValue::as_bool),
            Some(true)
        );
        let incompatible = r#"{"contract":"1.0","method_id":"general.descriptives.summary","dataset_id":"d1","profile":"neutral","roles":{"variables":["group"]},"options":{},"seed":3}"#;
        let issue = parse_json(&session.validate_request(incompatible)).unwrap();
        assert_eq!(issue.get("ok").and_then(JsonValue::as_bool), Some(false));
        let first_issue = issue.get("issues").and_then(JsonValue::as_array).unwrap()[0].clone();
        assert_eq!(
            first_issue.get("slot").and_then(JsonValue::as_str),
            Some("variables")
        );
        assert_eq!(
            first_issue.get("column").and_then(JsonValue::as_str),
            Some("group")
        );
        let fix = first_issue
            .get("fix")
            .expect("an incompatible text column offers a repair");
        assert_eq!(
            fix.get("action_id").and_then(JsonValue::as_str),
            Some("make_dummies")
        );
        assert_eq!(
            fix.get("payload")
                .and_then(|payload| payload.get("column"))
                .and_then(JsonValue::as_str),
            Some("group")
        );
        assert!(fix.get("label_id").and_then(JsonValue::as_str).is_some());
        assert!(fix.get("label_en").and_then(JsonValue::as_str).is_some());
        let missing_role = r#"{"contract":"1.0","method_id":"general.reg.ols","dataset_id":"d1","profile":"neutral","roles":{"dependent":["y"],"predictors":[]},"options":{},"seed":3}"#;
        let role_issue = parse_json(&session.validate_request(missing_role)).unwrap();
        let role_issue = &role_issue
            .get("issues")
            .and_then(JsonValue::as_array)
            .unwrap()[0];
        assert_eq!(
            role_issue.get("slot").and_then(JsonValue::as_str),
            Some("predictors")
        );
        assert!(matches!(role_issue.get("column"), Some(JsonValue::Null)));
        assert!(matches!(role_issue.get("fix"), Some(JsonValue::Null)));
        assert!(role_issue
            .get("message_id")
            .and_then(JsonValue::as_str)
            .is_some());
        assert!(role_issue
            .get("message_en")
            .and_then(JsonValue::as_str)
            .is_some());
        let table = r#"{"columns":[{"key":"value","label":"Value"}],"rows":[["<script>"]]}"#;
        let html = parse_json(&session.export_table(table, "html").unwrap()).unwrap();
        assert!(html
            .get("content")
            .and_then(JsonValue::as_str)
            .unwrap()
            .contains("&lt;script&gt;"));
    }

    #[test]
    fn script_job_returns_one_ordered_v1_result_with_command_provenance() {
        let session = new_session();
        session.register_dataset(demo_dataset()).unwrap();
        let before = parse_json(&session.dataset_rows("d1", 0, 4, &[0, 1, 2]).unwrap()).unwrap();
        let before_info = parse_json(&session.dataset_info("d1").unwrap()).unwrap();
        let job = session
            .run_script("stata", "summarize x\n\nregress y x", "d1")
            .unwrap();
        let poll = await_job(&job);
        assert_eq!(
            poll.get("state").and_then(JsonValue::as_str),
            Some("succeeded")
        );
        assert_eq!(poll.get("progress").and_then(JsonValue::as_u64), Some(100));
        assert_eq!(
            poll.get("stage").and_then(JsonValue::as_str),
            Some("complete")
        );
        assert!(poll.get("error").is_none());

        let result = poll.get("result").unwrap();
        assert!(
            result.as_object().is_some(),
            "Result must be an object, not a batch array"
        );
        for key in [
            "contract",
            "method_id",
            "dataset_id",
            "dataset_revision",
            "profile",
            "seed",
            "engine_version",
            "options_effective",
            "warnings",
            "blocks",
            "references",
        ] {
            assert!(result.get(key).is_some(), "Result is missing {key}");
        }
        assert_eq!(
            result.get("contract").and_then(JsonValue::as_str),
            Some("1.0")
        );
        assert_eq!(
            result.get("method_id").and_then(JsonValue::as_str),
            Some("script.run.stata")
        );
        assert_eq!(
            result.get("dataset_id").and_then(JsonValue::as_str),
            Some("d1")
        );
        assert_eq!(
            result.get("dataset_revision").and_then(JsonValue::as_u64),
            Some(0)
        );
        assert_eq!(
            result.get("profile").and_then(JsonValue::as_str),
            Some("neutral")
        );
        assert_eq!(result.get("seed").and_then(JsonValue::as_u64), Some(0));
        assert!(result
            .get("engine_version")
            .and_then(JsonValue::as_str)
            .is_some_and(|version| !version.is_empty()));
        assert!(result
            .get("warnings")
            .and_then(JsonValue::as_array)
            .is_some());
        assert!(result
            .get("references")
            .and_then(JsonValue::as_array)
            .is_some());

        let command_metadata = result
            .get("options_effective")
            .and_then(|options| options.get("commands"))
            .and_then(JsonValue::as_array)
            .unwrap();
        assert_eq!(command_metadata.len(), 2);
        assert_eq!(
            command_metadata[0]
                .get("method_id")
                .and_then(JsonValue::as_str),
            Some("general.descriptives.summary")
        );
        assert_eq!(
            command_metadata[0]
                .get("source_line")
                .and_then(JsonValue::as_u64),
            Some(1)
        );
        assert_eq!(
            command_metadata[1]
                .get("method_id")
                .and_then(JsonValue::as_str),
            Some("general.reg.ols")
        );
        assert_eq!(
            command_metadata[1]
                .get("source_line")
                .and_then(JsonValue::as_u64),
            Some(3)
        );
        assert_eq!(
            command_metadata[1]
                .get("options_effective")
                .and_then(|options| options.get("include_intercept"))
                .and_then(JsonValue::as_bool),
            Some(true)
        );

        let blocks = result.get("blocks").and_then(JsonValue::as_array).unwrap();
        assert!(!blocks.is_empty());
        let mut block_ids = Vec::new();
        let mut last_command_index = 0;
        let mut commands_with_blocks = HashSet::new();
        for block in blocks {
            let command_index = block
                .get("command_index")
                .and_then(JsonValue::as_u64)
                .unwrap();
            assert!(command_index >= last_command_index);
            last_command_index = command_index;
            commands_with_blocks.insert(command_index);
            let expected_source_line = if command_index == 1 { 1 } else { 3 };
            assert_eq!(
                block.get("source_line").and_then(JsonValue::as_u64),
                Some(expected_source_line)
            );
            assert!(block
                .get("id")
                .and_then(JsonValue::as_str)
                .unwrap()
                .starts_with(&format!("script_command_{command_index}_")));
            assert!(!block_ids.contains(&block.get("id").and_then(JsonValue::as_str).unwrap()));
            block_ids.push(block.get("id").and_then(JsonValue::as_str).unwrap());
        }
        assert!(commands_with_blocks.contains(&1));
        assert!(commands_with_blocks.contains(&2));
        assert_eq!(
            parse_json(&session.dataset_rows("d1", 0, 4, &[0, 1, 2]).unwrap()).unwrap(),
            before,
            "read-only script commands must not mutate the dataset"
        );
        assert_eq!(
            parse_json(&session.dataset_info("d1").unwrap()).unwrap(),
            before_info,
            "read-only scripts leave DatasetInfo and the live revision unchanged"
        );
        let stable_poll = parse_json(&job.poll()).unwrap();
        job.cancel();
        assert_eq!(parse_json(&job.poll()).unwrap(), stable_poll);
        assert_eq!(stable_poll, poll);
    }

    #[test]
    fn script_result_identifies_its_dataset_snapshot_after_a_later_edit() {
        let session = new_session();
        session.register_dataset(demo_dataset()).unwrap();
        let job = session.run_script("stata", "summarize x", "d1").unwrap();
        session
            .dataset_apply(
                "d1",
                r#"{"op":"set_measure","column":"group","measure":"ordinal"}"#,
            )
            .unwrap();

        let poll = await_job(&job);
        assert_eq!(
            poll.get("state").and_then(JsonValue::as_str),
            Some("succeeded")
        );
        let result = poll.get("result").unwrap();
        assert_eq!(
            result.get("dataset_id").and_then(JsonValue::as_str),
            Some("d1")
        );
        assert_eq!(
            result.get("dataset_revision").and_then(JsonValue::as_u64),
            Some(0)
        );
        let current = parse_json(&session.dataset_info("d1").unwrap()).unwrap();
        assert_eq!(current.get("revision").and_then(JsonValue::as_u64), Some(1));
        assert_eq!(
            current.get("can_undo").and_then(JsonValue::as_bool),
            Some(true)
        );
    }

    #[test]
    fn script_result_flattens_output_categories_in_source_order() {
        let first = parse_json(
            r#"{
                "options_effective": {"include_intercept": true},
                "warnings": [{"code": "W_FIRST", "message_id": "first", "message_en": "first"}],
                "blocks": [{"type": "text", "id": "block_first", "markdown": "first"}],
                "references": [{"id": "ref_first"}]
            }"#,
        )
        .unwrap();
        let second = parse_json(
            r#"{
                "options_effective": {"include_intercept": false},
                "warnings": [{"code": "W_SECOND", "message_id": "second", "message_en": "second"}],
                "blocks": [{"type": "text", "id": "block_second", "markdown": "second"}],
                "references": [{"id": "ref_second"}]
            }"#,
        )
        .unwrap();
        let result = super::script_result_value(
            super::ScriptLanguage::Stata,
            "d1",
            7,
            vec![
                (1, 2, "general.descriptives.summary".to_owned(), first),
                (2, 5, "general.reg.ols".to_owned(), second),
            ],
        )
        .unwrap();

        assert_eq!(
            result.get("dataset_id").and_then(JsonValue::as_str),
            Some("d1")
        );
        assert_eq!(
            result.get("dataset_revision").and_then(JsonValue::as_u64),
            Some(7)
        );

        let warnings = result
            .get("warnings")
            .and_then(JsonValue::as_array)
            .unwrap();
        assert_eq!(warnings.len(), 2);
        assert_eq!(
            warnings[0].get("code").and_then(JsonValue::as_str),
            Some("W_FIRST")
        );
        assert_eq!(
            warnings[0].get("command_index").and_then(JsonValue::as_u64),
            Some(1)
        );
        assert_eq!(
            warnings[0].get("source_line").and_then(JsonValue::as_u64),
            Some(2)
        );
        assert_eq!(
            warnings[0].get("method_id").and_then(JsonValue::as_str),
            Some("general.descriptives.summary")
        );
        assert_eq!(
            warnings[1].get("code").and_then(JsonValue::as_str),
            Some("W_SECOND")
        );
        assert_eq!(
            warnings[1].get("command_index").and_then(JsonValue::as_u64),
            Some(2)
        );
        assert_eq!(
            warnings[1].get("source_line").and_then(JsonValue::as_u64),
            Some(5)
        );

        let blocks = result.get("blocks").and_then(JsonValue::as_array).unwrap();
        assert_eq!(blocks.len(), 2);
        assert_eq!(
            blocks[0].get("id").and_then(JsonValue::as_str),
            Some("block_first")
        );
        assert_eq!(
            blocks[0].get("command_index").and_then(JsonValue::as_u64),
            Some(1)
        );
        assert_eq!(
            blocks[0].get("source_line").and_then(JsonValue::as_u64),
            Some(2)
        );
        assert_eq!(
            blocks[0].get("method_id").and_then(JsonValue::as_str),
            Some("general.descriptives.summary")
        );
        assert_eq!(
            blocks[1].get("command_index").and_then(JsonValue::as_u64),
            Some(2)
        );

        let references = result
            .get("references")
            .and_then(JsonValue::as_array)
            .unwrap();
        assert_eq!(references.len(), 2);
        assert_eq!(
            references[0].get("id").and_then(JsonValue::as_str),
            Some("ref_first")
        );
        assert_eq!(
            references[0]
                .get("command_index")
                .and_then(JsonValue::as_u64),
            Some(1)
        );
        assert_eq!(
            references[0].get("source_line").and_then(JsonValue::as_u64),
            Some(2)
        );
        assert_eq!(
            references[1].get("source_line").and_then(JsonValue::as_u64),
            Some(5)
        );
        assert_eq!(
            references[1].get("method_id").and_then(JsonValue::as_str),
            Some("general.reg.ols")
        );
    }

    #[test]
    fn script_runtime_failure_discards_partial_results_without_mutating_dataset() {
        let session = new_session();
        session.register_dataset(demo_dataset()).unwrap();
        let before = parse_json(&session.dataset_rows("d1", 0, 4, &[0, 1, 2]).unwrap()).unwrap();
        let before_info = parse_json(&session.dataset_info("d1").unwrap()).unwrap();
        let job = session
            .run_script("stata", "summarize x\nregress y missing_predictor", "d1")
            .unwrap();
        let poll = await_job(&job);

        assert_eq!(
            poll.get("state").and_then(JsonValue::as_str),
            Some("failed")
        );
        assert_eq!(poll.get("progress").and_then(JsonValue::as_u64), Some(100));
        assert_eq!(
            poll.get("stage").and_then(JsonValue::as_str),
            Some("failed")
        );
        assert!(poll.get("error").is_some());
        assert_eq!(
            poll.get("error")
                .and_then(|error| error.get("code"))
                .and_then(JsonValue::as_str),
            Some("E_TYPE_MISMATCH")
        );
        assert!(
            poll.get("result").is_none(),
            "script batches are fail-fast and never publish partial Result objects"
        );
        assert_eq!(
            parse_json(&session.dataset_rows("d1", 0, 4, &[0, 1, 2]).unwrap()).unwrap(),
            before,
            "failed script commands must not mutate the dataset"
        );
        assert_eq!(
            parse_json(&session.dataset_info("d1").unwrap()).unwrap(),
            before_info,
            "failed scripts leave DatasetInfo and the live revision unchanged"
        );
        let stable_poll = parse_json(&job.poll()).unwrap();
        job.cancel();
        assert_eq!(parse_json(&job.poll()).unwrap(), stable_poll);
        assert_eq!(stable_poll, poll);
    }

    #[test]
    fn script_preflight_error_is_synchronous_and_non_mutating() {
        let session = new_session();
        session.register_dataset(demo_dataset()).unwrap();
        let before_info = parse_json(&session.dataset_info("d1").unwrap()).unwrap();
        let error = session.run_script("stata", "drop x", "d1").unwrap_err();
        let error_value = parse_json(&error.error_json).unwrap();
        assert_eq!(
            error_value.get("code").and_then(JsonValue::as_str),
            Some("E_INVALID_REQUEST")
        );
        assert_eq!(
            parse_json(&session.dataset_info("d1").unwrap()).unwrap(),
            before_info
        );
    }

    #[test]
    fn cancelling_a_script_discards_results_and_preserves_dataset_state() {
        let row_count = 1_000_000;
        let values = (0..row_count)
            .rev()
            .map(|value| Some(value as f64))
            .collect::<Vec<_>>();
        let column = Column::new("x", ColumnData::F64(values)).unwrap();
        let dataset =
            Dataset::new("large", "Script cancellation test", row_count, vec![column]).unwrap();
        let session = new_session();
        session.register_dataset(dataset).unwrap();
        let before_info = parse_json(&session.dataset_info("large").unwrap()).unwrap();
        let before_rows = parse_json(&session.dataset_rows("large", 0, 1, &[0]).unwrap()).unwrap();
        let source = "summarize x\n".repeat(64);
        let job = session.run_script("stata", &source, "large").unwrap();
        let cancel_started = Instant::now();
        job.cancel();
        let poll = await_job(&job);

        assert_eq!(
            poll.get("state").and_then(JsonValue::as_str),
            Some("cancelled")
        );
        assert!(cancel_started.elapsed() < Duration::from_secs(1));
        assert_eq!(poll.get("progress").and_then(JsonValue::as_u64), Some(100));
        assert_eq!(
            poll.get("stage").and_then(JsonValue::as_str),
            Some("cancelled")
        );
        assert_eq!(
            poll.get("error")
                .and_then(|error| error.get("code"))
                .and_then(JsonValue::as_str),
            Some("E_CANCELLED")
        );
        assert!(poll.get("result").is_none());
        assert_eq!(
            parse_json(&session.dataset_info("large").unwrap()).unwrap(),
            before_info
        );
        assert_eq!(
            parse_json(&session.dataset_rows("large", 0, 1, &[0]).unwrap()).unwrap(),
            before_rows
        );

        let stable_poll = parse_json(&job.poll()).unwrap();
        job.cancel();
        assert_eq!(parse_json(&job.poll()).unwrap(), stable_poll);
        assert_eq!(stable_poll, poll);
    }

    #[test]
    fn cooperative_job_cancellation_reaches_a_terminal_state() {
        let barrier = Arc::new(Barrier::new(2));
        let worker_barrier = Arc::clone(&barrier);
        let job = spawn_job(move |cancelled| {
            worker_barrier.wait();
            while !cancelled.load(std::sync::atomic::Ordering::Acquire) {
                std::thread::yield_now();
            }
            Err(super::cancelled_error())
        })
        .unwrap();
        barrier.wait();
        job.cancel();
        let poll = await_job(&job);
        assert_eq!(
            poll.get("state").and_then(JsonValue::as_str),
            Some("cancelled")
        );
        assert_eq!(
            poll.get("error")
                .and_then(|error| error.get("code"))
                .and_then(JsonValue::as_str),
            Some("E_CANCELLED")
        );
        assert_eq!(poll.get("progress").and_then(JsonValue::as_u64), Some(100));
        assert_eq!(
            poll.get("stage").and_then(JsonValue::as_str),
            Some("cancelled")
        );
        assert!(poll.get("result").is_none());
        let terminal_poll = parse_json(&job.poll()).unwrap();
        job.cancel();
        assert_eq!(parse_json(&job.poll()).unwrap(), terminal_poll);
    }

    #[test]
    fn cancelling_a_running_split_summary_job_returns_e_cancelled_within_one_second() {
        let row_count = 1_000_000;
        let values = (0..row_count)
            .rev()
            .map(|value| Some(value as f64))
            .collect::<Vec<_>>();
        let column = Column::new("x", ColumnData::F64(values)).unwrap();
        let groups = vec![Some(1_i64); row_count];
        let group_column = Column::new("group", ColumnData::I64(groups)).unwrap();
        let dataset = Dataset::new(
            "large",
            "Grouped cancellation test",
            row_count,
            vec![column, group_column],
        )
        .unwrap();
        let session = new_session();
        session.register_dataset(dataset).unwrap();
        session
            .dataset_apply("large", r#"{"op":"split","columns":["group"]}"#)
            .unwrap();
        let request = r#"{"contract":"1.0","method_id":"general.descriptives.summary","dataset_id":"large","profile":"neutral","roles":{"variables":["x"]},"options":{},"seed":10}"#;
        let job = session.run_method(request).unwrap();

        let running_deadline = Instant::now() + Duration::from_secs(1);
        loop {
            let poll = parse_json(&job.poll()).unwrap();
            match poll.get("state").and_then(JsonValue::as_str) {
                Some("running") => break,
                Some("succeeded") | Some("failed") | Some("cancelled") => {
                    panic!("large summary job completed before cancellation: {poll:?}");
                }
                _ => {
                    assert!(
                        Instant::now() < running_deadline,
                        "job never started running"
                    );
                    std::thread::yield_now();
                }
            }
        }

        let cancel_started = Instant::now();
        job.cancel();
        let cancel_deadline = cancel_started + Duration::from_secs(1);
        loop {
            let poll = parse_json(&job.poll()).unwrap();
            match poll.get("state").and_then(JsonValue::as_str) {
                Some("cancelled") => {
                    assert!(cancel_started.elapsed() < Duration::from_secs(1));
                    assert_eq!(
                        poll.get("error")
                            .and_then(|error| error.get("code"))
                            .and_then(JsonValue::as_str),
                        Some("E_CANCELLED")
                    );
                    break;
                }
                Some("succeeded") | Some("failed") => {
                    panic!("summary job did not cancel: {poll:?}");
                }
                _ => {
                    assert!(
                        Instant::now() < cancel_deadline,
                        "cancellation exceeded one second"
                    );
                    std::thread::yield_now();
                }
            }
        }
        assert!(parse_json(&job.poll()).unwrap().get("result").is_none());
    }

    #[test]
    fn engine_cancellation_uses_the_canonical_bridge_error_code() {
        let error = BridgeError::from(EngineError::Cancelled);
        let value = parse_json(&error.error_json).unwrap();
        assert_eq!(
            value.get("code").and_then(JsonValue::as_str),
            Some("E_CANCELLED")
        );
        assert_eq!(
            value.get("message_id").and_then(JsonValue::as_str),
            Some("Analisis dibatalkan.")
        );
        assert_eq!(
            value.get("message_en").and_then(JsonValue::as_str),
            Some("The analysis was cancelled.")
        );
        let data_error = BridgeError::from(DataError::Cancelled);
        assert_eq!(
            parse_json(&data_error.error_json)
                .unwrap()
                .get("code")
                .and_then(JsonValue::as_str),
            Some("E_CANCELLED")
        );
    }

    #[test]
    fn xlsx_facade_round_trip_preserves_dataset_shape_and_atomic_response() {
        let session = new_session();
        session.register_dataset(demo_dataset()).unwrap();
        let path = temp_file_path("xlsx");

        let saved = parse_json(
            &session
                .dataset_save("d1", path.to_string_lossy().as_ref(), "xlsx")
                .unwrap(),
        )
        .unwrap();
        assert_eq!(
            saved.get("format").and_then(JsonValue::as_str),
            Some("xlsx")
        );
        assert!(saved
            .get("bytes_written")
            .and_then(JsonValue::as_u64)
            .is_some_and(|bytes| bytes > 0));

        let opened = parse_json(
            &session
                .dataset_open(path.to_string_lossy().as_ref(), "xlsx", "{}")
                .unwrap(),
        )
        .unwrap();
        std::fs::remove_file(path).unwrap();
        assert_eq!(opened.get("n_rows").and_then(JsonValue::as_u64), Some(4));
        assert_eq!(opened.get("n_cols").and_then(JsonValue::as_u64), Some(3));
    }

    #[test]
    fn parquet_facade_round_trip_preserves_dataset_shape_and_atomic_response() {
        let session = new_session();
        session.register_dataset(demo_dataset()).unwrap();
        let path = temp_file_path("parquet");

        let saved = parse_json(
            &session
                .dataset_save("d1", path.to_string_lossy().as_ref(), "parquet")
                .unwrap(),
        )
        .unwrap();
        assert_eq!(
            saved.get("format").and_then(JsonValue::as_str),
            Some("parquet")
        );
        assert!(saved
            .get("bytes_written")
            .and_then(JsonValue::as_u64)
            .is_some_and(|bytes| bytes > 0));

        let opened = parse_json(
            &session
                .dataset_open(path.to_string_lossy().as_ref(), "parquet", "{}")
                .unwrap(),
        )
        .unwrap();
        std::fs::remove_file(path).unwrap();
        assert_eq!(opened.get("n_rows").and_then(JsonValue::as_u64), Some(4));
        assert_eq!(opened.get("n_cols").and_then(JsonValue::as_u64), Some(3));
    }

    #[test]
    fn unfinished_codecs_transformations_and_samples_return_explicit_errors() {
        let session = new_session();
        session.register_dataset(demo_dataset()).unwrap();
        let error = session.dataset_open("data.sav", "sav", "{}").unwrap_err();
        assert_eq!(
            parse_json(&error.error_json)
                .unwrap()
                .get("code")
                .and_then(JsonValue::as_str),
            Some("E_METHOD_NOT_IMPLEMENTED")
        );
        let invalid_operation = session.dataset_apply("d1", "{}").unwrap_err();
        assert_eq!(
            parse_json(&invalid_operation.error_json)
                .unwrap()
                .get("code")
                .and_then(JsonValue::as_str),
            Some("E_INVALID_REQUEST")
        );
        for error in [session.dataset_undo("d1"), session.dataset_redo("d1")] {
            assert_eq!(
                parse_json(&error.unwrap_err().error_json)
                    .unwrap()
                    .get("code")
                    .and_then(JsonValue::as_str),
                Some("E_INVALID_REQUEST")
            );
        }
        let invalid_split = session
            .dataset_apply("d1", r#"{"op":"split"}"#)
            .unwrap_err();
        assert_eq!(
            parse_json(&invalid_split.error_json)
                .unwrap()
                .get("code")
                .and_then(JsonValue::as_str),
            Some("E_INVALID_REQUEST")
        );
        let missing_weight_column = session
            .dataset_apply("d1", r#"{"op":"weight"}"#)
            .unwrap_err();
        assert_eq!(
            parse_json(&missing_weight_column.error_json)
                .unwrap()
                .get("code")
                .and_then(JsonValue::as_str),
            Some("E_INVALID_REQUEST")
        );
        assert_eq!(
            parse_json(
                &session
                    .load_sample_dataset("sample.unknown")
                    .unwrap_err()
                    .error_json,
            )
            .unwrap()
            .get("code")
            .and_then(JsonValue::as_str),
            Some("E_INVALID_REQUEST")
        );
    }

    #[test]
    fn weight_operation_is_strict_reversible_and_does_not_change_raw_cases() {
        let dataset = Dataset::new(
            "weights.ffi",
            "Weight operation",
            3,
            vec![
                Column::new(
                    "score",
                    ColumnData::F64(vec![Some(1.0), Some(2.0), Some(3.0)]),
                )
                .unwrap(),
                Column::new(
                    "group",
                    ColumnData::Str(vec![
                        Some("A".to_owned()),
                        Some("B".to_owned()),
                        Some("A".to_owned()),
                    ]),
                )
                .unwrap(),
                Column::new("freq", ColumnData::I64(vec![Some(2), Some(0), Some(3)])).unwrap(),
            ],
        )
        .unwrap();
        let session = new_session();
        session.register_dataset(dataset).unwrap();
        let initial_info = parse_json(&session.dataset_info("weights.ffi").unwrap()).unwrap();
        let initial_rows =
            parse_json(&session.dataset_rows("weights.ffi", 0, 3, &[]).unwrap()).unwrap();
        let invalid_requests = [
            r#"{"op":"weight"}"#,
            r#"{"op":"weight","column":" "}"#,
            r#"{"op":"weight","column":2}"#,
            r#"{"op":"weight","column":"missing"}"#,
            r#"{"op":"weight","column":"freq","extra":true}"#,
            r#"{"op":"weight","column":null,"clear":true}"#,
        ];
        for request in invalid_requests {
            let error = session.dataset_apply("weights.ffi", request).unwrap_err();
            assert_eq!(bridge_error_code(&error), "E_INVALID_REQUEST", "{request}");
            assert_eq!(
                parse_json(&session.dataset_info("weights.ffi").unwrap()).unwrap(),
                initial_info
            );
        }
        let nonnumeric = session
            .dataset_apply("weights.ffi", r#"{"op":"weight","column":"group"}"#)
            .unwrap_err();
        assert_eq!(bridge_error_code(&nonnumeric), "E_TYPE_MISMATCH");
        assert_eq!(
            parse_json(&session.dataset_info("weights.ffi").unwrap()).unwrap(),
            initial_info
        );

        let selected = parse_json(
            &session
                .dataset_apply("weights.ffi", r#"{"op":"weight","column":"freq"}"#)
                .unwrap(),
        )
        .unwrap();
        assert_eq!(
            selected.get("revision").and_then(JsonValue::as_u64),
            Some(1)
        );
        assert_eq!(
            selected.get("weight_col").and_then(JsonValue::as_u64),
            Some(2)
        );
        let selected_rows =
            parse_json(&session.dataset_rows("weights.ffi", 0, 3, &[]).unwrap()).unwrap();
        assert_eq!(selected_rows.get("columns"), initial_rows.get("columns"));
        assert_eq!(
            selected_rows.get("row_count"),
            initial_rows.get("row_count")
        );
        assert_eq!(
            selected_rows.get("revision").and_then(JsonValue::as_u64),
            Some(1)
        );
        let before_invalid_edit =
            parse_json(&session.dataset_info("weights.ffi").unwrap()).unwrap();
        let invalid_edit = session
            .dataset_apply(
                "weights.ffi",
                r#"{"op":"edit_cell","column":"freq","row":0,"value":-1}"#,
            )
            .unwrap_err();
        assert_eq!(bridge_error_code(&invalid_edit), "E_INVALID_REQUEST");
        assert_eq!(
            parse_json(&session.dataset_info("weights.ffi").unwrap()).unwrap(),
            before_invalid_edit
        );
        assert_eq!(
            parse_json(&session.dataset_rows("weights.ffi", 0, 3, &[]).unwrap()).unwrap(),
            selected_rows
        );

        let cleared = parse_json(
            &session
                .dataset_apply("weights.ffi", r#"{"op":"weight","column":null}"#)
                .unwrap(),
        )
        .unwrap();
        assert_eq!(cleared.get("revision").and_then(JsonValue::as_u64), Some(2));
        assert_eq!(cleared.get("weight_col"), Some(&JsonValue::Null));
        let undone = parse_json(&session.dataset_undo("weights.ffi").unwrap()).unwrap();
        assert_eq!(undone.get("revision").and_then(JsonValue::as_u64), Some(3));
        assert_eq!(
            undone.get("weight_col").and_then(JsonValue::as_u64),
            Some(2)
        );
        let redone = parse_json(&session.dataset_redo("weights.ffi").unwrap()).unwrap();
        assert_eq!(redone.get("revision").and_then(JsonValue::as_u64), Some(4));
        assert_eq!(redone.get("weight_col"), Some(&JsonValue::Null));
    }

    #[test]
    fn weighted_summary_ols_and_scripts_match_filtered_case_replication() {
        let raw = Dataset::new(
            "weighted.analysis",
            "Weighted analysis",
            5,
            vec![
                Column::new(
                    "x",
                    ColumnData::F64(vec![Some(1.0), Some(2.0), Some(3.0), Some(4.0), Some(5.0)]),
                )
                .unwrap(),
                Column::new(
                    "y",
                    ColumnData::F64(vec![Some(1.0), Some(4.0), Some(3.0), Some(9.0), Some(7.0)]),
                )
                .unwrap(),
                Column::new(
                    "freq",
                    ColumnData::I64(vec![Some(1), Some(2), Some(1), Some(3), Some(0)]),
                )
                .unwrap(),
            ],
        )
        .unwrap();
        let session = new_session();
        session.register_dataset(raw).unwrap();
        let active = parse_json(
            &session
                .dataset_apply("weighted.analysis", r#"{"op":"weight","column":"freq"}"#)
                .unwrap(),
        )
        .unwrap();
        assert_eq!(
            active.get("weight_col").and_then(JsonValue::as_u64),
            Some(2)
        );
        let filtered = parse_json(
            &session
                .dataset_apply(
                    "weighted.analysis",
                    r#"{"op":"filter","column":"x","comparison":"gt","value":1.0}"#,
                )
                .unwrap(),
        )
        .unwrap();
        assert_eq!(filtered.get("n_rows").and_then(JsonValue::as_u64), Some(5));
        assert_eq!(
            filtered.get("filter_active").and_then(JsonValue::as_bool),
            Some(true)
        );
        assert_eq!(
            filtered.get("weight_col").and_then(JsonValue::as_u64),
            Some(2)
        );

        let mut expanded_x = Vec::new();
        let mut expanded_y = Vec::new();
        for (x, y, weight) in [
            (2.0, 4.0, 2_usize),
            (3.0, 3.0, 1),
            (4.0, 9.0, 3),
            (5.0, 7.0, 0),
        ] {
            for _ in 0..weight {
                expanded_x.push(Some(x));
                expanded_y.push(Some(y));
            }
        }
        let expanded = Dataset::new(
            "weighted.expanded",
            "Expanded filtered cases",
            expanded_x.len(),
            vec![
                Column::new("x", ColumnData::F64(expanded_x)).unwrap(),
                Column::new("y", ColumnData::F64(expanded_y)).unwrap(),
            ],
        )
        .unwrap();
        let expanded_session = new_session();
        expanded_session.register_dataset(expanded).unwrap();

        let weighted_summary_request = r#"{"contract":"1.0","method_id":"general.descriptives.summary","dataset_id":"weighted.analysis","profile":"neutral","roles":{"variables":["y"]},"options":{},"seed":1}"#;
        let expanded_summary_request = r#"{"contract":"1.0","method_id":"general.descriptives.summary","dataset_id":"weighted.expanded","profile":"neutral","roles":{"variables":["y"]},"options":{},"seed":1}"#;
        let weighted_summary = await_job(
            session
                .run_method(weighted_summary_request)
                .unwrap()
                .as_ref(),
        );
        let expanded_summary = await_job(
            expanded_session
                .run_method(expanded_summary_request)
                .unwrap()
                .as_ref(),
        );
        assert_eq!(
            weighted_summary.get("state").and_then(JsonValue::as_str),
            Some("succeeded")
        );
        assert_eq!(
            expanded_summary.get("state").and_then(JsonValue::as_str),
            Some("succeeded")
        );
        let weighted_summary_row = weighted_summary
            .get("result")
            .and_then(|result| result.get("blocks"))
            .and_then(JsonValue::as_array)
            .unwrap()[0]
            .get("rows")
            .and_then(JsonValue::as_array)
            .unwrap()[0]
            .as_array()
            .unwrap();
        let expanded_summary_row = expanded_summary
            .get("result")
            .and_then(|result| result.get("blocks"))
            .and_then(JsonValue::as_array)
            .unwrap()[0]
            .get("rows")
            .and_then(JsonValue::as_array)
            .unwrap()[0]
            .as_array()
            .unwrap();
        assert_eq!(weighted_summary_row[1].as_u64(), Some(6));
        assert_eq!(weighted_summary_row[1], expanded_summary_row[1]);
        for index in 2..weighted_summary_row.len() {
            match (
                weighted_summary_row[index].as_f64(),
                expanded_summary_row[index].as_f64(),
            ) {
                (Some(actual), Some(expected)) => {
                    assert!((actual - expected).abs() < 1.0e-10);
                }
                (None, None) => {}
                (actual, expected) => {
                    panic!("summary cell differs: {actual:?} vs {expected:?}");
                }
            }
        }

        let weighted_ols_request = r#"{"contract":"1.0","method_id":"general.reg.ols","dataset_id":"weighted.analysis","profile":"neutral","roles":{"dependent":["y"],"predictors":["x"]},"options":{"include_intercept":true},"seed":1}"#;
        let expanded_ols_request = r#"{"contract":"1.0","method_id":"general.reg.ols","dataset_id":"weighted.expanded","profile":"neutral","roles":{"dependent":["y"],"predictors":["x"]},"options":{"include_intercept":true},"seed":1}"#;
        let weighted_ols = await_job(session.run_method(weighted_ols_request).unwrap().as_ref());
        let expanded_ols = await_job(
            expanded_session
                .run_method(expanded_ols_request)
                .unwrap()
                .as_ref(),
        );
        assert_eq!(
            weighted_ols.get("state").and_then(JsonValue::as_str),
            Some("succeeded")
        );
        assert_eq!(
            expanded_ols.get("state").and_then(JsonValue::as_str),
            Some("succeeded")
        );
        let weighted_blocks = weighted_ols
            .get("result")
            .and_then(|result| result.get("blocks"))
            .and_then(JsonValue::as_array)
            .unwrap();
        let expanded_blocks = expanded_ols
            .get("result")
            .and_then(|result| result.get("blocks"))
            .and_then(JsonValue::as_array)
            .unwrap();
        for (weighted_row, expanded_row) in weighted_blocks[0]
            .get("rows")
            .and_then(JsonValue::as_array)
            .unwrap()
            .iter()
            .zip(
                expanded_blocks[0]
                    .get("rows")
                    .and_then(JsonValue::as_array)
                    .unwrap(),
            )
        {
            for column in 1..=2 {
                let actual = weighted_row.as_array().unwrap()[column].as_f64().unwrap();
                let expected = expanded_row.as_array().unwrap()[column].as_f64().unwrap();
                assert!((actual - expected).abs() < 1.0e-10);
            }
        }
        let weighted_fit_rows = weighted_blocks[1]
            .get("rows")
            .and_then(JsonValue::as_array)
            .unwrap();
        let expanded_fit_rows = expanded_blocks[1]
            .get("rows")
            .and_then(JsonValue::as_array)
            .unwrap();
        assert_eq!(
            weighted_fit_rows[0].as_array().unwrap()[1].as_u64(),
            Some(6)
        );
        assert_eq!(weighted_fit_rows[0], expanded_fit_rows[0]);
        assert_eq!(weighted_fit_rows[1], expanded_fit_rows[1]);
        for row in 2..weighted_fit_rows.len() {
            let actual = weighted_fit_rows[row].as_array().unwrap()[1]
                .as_f64()
                .unwrap();
            let expected = expanded_fit_rows[row].as_array().unwrap()[1]
                .as_f64()
                .unwrap();
            assert!((actual - expected).abs() < 1.0e-10);
        }

        let script_poll = await_job(
            session
                .run_script("stata", "summarize y", "weighted.analysis")
                .unwrap()
                .as_ref(),
        );
        assert_eq!(
            script_poll.get("state").and_then(JsonValue::as_str),
            Some("succeeded")
        );
        let script_n = script_poll
            .get("result")
            .and_then(|result| result.get("blocks"))
            .and_then(JsonValue::as_array)
            .unwrap()[0]
            .get("rows")
            .and_then(JsonValue::as_array)
            .unwrap()[0]
            .as_array()
            .unwrap()[1]
            .as_u64();
        assert_eq!(script_n, Some(6));
    }
}
