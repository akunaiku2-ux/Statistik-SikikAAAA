package id.statforge.app

import android.content.ContentResolver
import android.net.Uri
import android.provider.OpenableColumns
import id.statforge.engine.api.*
import id.statforge.output.chartToSvg
import id.statforge.output.chartToPng
import java.io.File
import kotlinx.serialization.json.JsonElement
import java.util.concurrent.atomic.AtomicReference
import java.util.concurrent.atomic.AtomicBoolean
import java.util.concurrent.atomic.AtomicLong
import kotlinx.coroutines.CancellationException
import kotlinx.coroutines.CoroutineDispatcher
import kotlinx.coroutines.CoroutineScope
import kotlinx.coroutines.Job
import kotlinx.coroutines.delay
import kotlinx.coroutines.Dispatchers
import kotlinx.coroutines.SupervisorJob
import kotlinx.coroutines.cancel
import kotlinx.coroutines.flow.MutableStateFlow
import kotlinx.coroutines.flow.StateFlow
import kotlinx.coroutines.flow.asStateFlow
import kotlinx.coroutines.flow.update
import kotlinx.coroutines.launch
import kotlinx.coroutines.sync.Mutex
import kotlinx.coroutines.sync.withLock
import kotlinx.coroutines.withContext

/** ViewModel-owned coordinator; synchronous engine calls are serialized on IO. */
class WorkspaceController(
    @Volatile private var indonesian: Boolean,
    dispatcher: CoroutineDispatcher = Dispatchers.Main.immediate,
    private val gatewayLoader: () -> EngineGateway? = EngineGatewayLoader::load,
) {
    private val scope = CoroutineScope(SupervisorJob() + dispatcher)
    private val lock = Mutex()
    private var session: EngineSession? = null
    private val paging = WindowPaging(pageSize = 50, maxPages = 4)
    private val temporaryFiles = mutableListOf<File>()
    private val active = AtomicReference<RunningAnalysis?>(null)
    private val pendingCancellation = AtomicReference<AtomicBoolean?>(null)
    private val validationVersion = AtomicLong(0)
    @Volatile private var validationJob: Job? = null
    @Volatile private var closing = false
    private val mutable = MutableStateFlow(WorkspaceState())
    val state: StateFlow<WorkspaceState> = mutable.asStateFlow()

    /** Called after Activity recreation so future errors use the current UI language. */
    fun updateLanguage(indonesian: Boolean) { this.indonesian = indonesian }

    fun start() {
        if (closing || mutable.value.busy || mutable.value.connection == Connection.Ready) return
        // A linkage failure can occur after a session is already open. Invalidate
        // all session-bound metadata before reconnecting, never retain stale results.
        mutable.update { WorkspaceState(connection = Connection.Loading, completedRuns = it.completedRuns) }
        perform {
            val previous = session
            session = null
            try { previous?.close() } catch (_: Exception) { /* an already broken session must not block retry */
            } catch (_: LinkageError) { /* native library may already be unavailable */ }
            paging.clear()
            temporaryFiles.forEach { it.delete() }
            temporaryFiles.clear()
            val gateway = gatewayLoader()
            if (gateway == null) {
                mutable.update { it.copy(connection = Connection.Missing) }
            } else {
                val opened = gateway.newSession()
                try {
                    val methods = ContractJson.methods(gateway.listMethods()).methods
                    val samples = ContractJson.samples(gateway.listSampleDatasets())
                    session = opened
                    mutable.update { it.copy(connection = Connection.Ready, methods = methods, samples = samples) }
                } catch (failure: Throwable) {
                    opened.close()
                    throw failure
                }
            }
        }
    }

    fun loadSample(id: String) = perform {
        showDataset(mutationResult { requireNotNull(session).loadSampleDataset(id) }, sampleId = id)
    }

    /** Copies a SAF document into private cache; its path remains valid until the session closes. */
    fun openDocument(resolver: ContentResolver, uri: Uri, cacheDir: File, expectedId: String?, expectedRevision: Long?) {
        if (closing) return
        if (mutable.value.busy) {
            mutable.update { it.copy(error = if (indonesian) "Operasi lain sedang berjalan; pilih ulang impor." else "Another operation is running; start the import again.", errorActions = emptyList()) }
            return
        }
        perform {
            val current = mutable.value.dataset
            if (!(current == null && expectedId == null && expectedRevision == null) &&
                !datasetSnapshotMatches(current, expectedId, expectedRevision)) {
                throw InputProblem(if (indonesian) "Dataset berubah; pilih ulang impor." else "The dataset changed; start the import again.")
            }
            val name = resolver.query(uri, arrayOf(OpenableColumns.DISPLAY_NAME), null, null, null)?.use { cursor ->
                if (cursor.moveToFirst()) cursor.getString(0) else null
            } ?: uri.lastPathSegment.orEmpty()
            val dataset = withDatasetImportFormat(
                displayName = name,
                unsupported = {
                    throw InputProblem(
                        if (indonesian) "Impor dataset pada build ini hanya mendukung file CSV atau TSV. File proyek belum dapat dibuka di sini."
                        else "Dataset import in this build supports CSV or TSV only. Project files cannot be opened here yet.")
                },
            ) { format ->
                val file = File.createTempFile("statforge-import-", ".$format", cacheDir)
                var retained = false
                try {
                    val input = resolver.openInputStream(uri) ?: throw InputProblem(genericError())
                    try {
                        input.use { source -> file.outputStream().use { target -> copyImportWithReserve(source, target, cacheDir::getUsableSpace) } }
                    } catch (_: InsufficientImportSpace) {
                        throw InputProblem(if (indonesian) "Ruang penyimpanan sementara tidak cukup untuk impor." else "Not enough temporary storage space to import this file.")
                    }
                    // The engine may commit before returning an error or an unreadable response.
                    // Keep the private copy until the session closes even in that uncertain case.
                    temporaryFiles.add(file)
                    retained = true
                    mutationResult { requireNotNull(session).datasetOpen(file.absolutePath, format, "{}") }
                } finally {
                    if (!retained) file.delete()
                }
            }
            showDataset(dataset)
        }
    }

    /** Engine saves into a private temporary file; bytes are then written to the selected SAF URI. */
    fun exportCsv(resolver: ContentResolver, uri: Uri, cacheDir: File, expectedId: String?, expectedRevision: Long?) {
        if (!readyForExport()) return
        perform {
            val dataset = mutable.value.dataset
            if (!datasetSnapshotMatches(dataset, expectedId, expectedRevision)) {
                throw InputProblem(if (indonesian) "Dataset berubah; pilih ulang ekspor." else "The dataset changed; start the export again.")
            }
            val selected = requireNotNull(dataset)
            val file = File.createTempFile("statforge-export-", ".csv", cacheDir)
            try {
                requireNotNull(session).datasetSave(selected.datasetId, file.absolutePath, "csv")
                writeSelectedDocument({ mode -> resolver.openOutputStream(uri, mode) }) { target ->
                    file.inputStream().use { it.copyTo(target) }
                }
                mutable.update { it.copy(notice = if (indonesian) "Dataset diekspor." else "Dataset exported.") }
            } finally { file.delete() }
        }
    }

    /** Export the exact selected table through the engine into a user-chosen document. */
    fun exportTableDocument(resolver: ContentResolver, uri: Uri, tableJson: String, format: String) {
        if (!readyForExport()) return
        perform {
            require(format in setOf("latex_booktabs", "csv", "html"))
            val table = requireNotNull(mutable.value.result?.knownBlocks()?.firstOrNull {
                (it["type"] as? kotlinx.serialization.json.JsonPrimitive)?.content == "table" && it.toString() == tableJson
            })
            if (!canExportResultTable(table)) throw InputProblem(if (indonesian) "Tabel tidak lengkap atau belum didukung untuk ekspor." else "This incomplete or unsupported table cannot be exported.")
            val response = requireNotNull(session).exportTable(tableJson, format)
            val contents = decodeTableExport(response, format)
            writeSelectedDocument({ mode -> resolver.openOutputStream(uri, mode) }) { it.write(contents.toByteArray(Charsets.UTF_8)) }
            mutable.update { it.copy(notice = if (indonesian) "Tabel diekspor." else "Table exported.") }
        }
    }

    /** The chart must still belong to the active result when the document picker returns. */
    fun exportChartSvg(resolver: ContentResolver, uri: Uri, chartJson: String) {
        if (!readyForExport()) return
        perform {
            val chart = requireNotNull(mutable.value.result?.knownBlocks()?.firstOrNull {
                (it["type"] as? kotlinx.serialization.json.JsonPrimitive)?.content == "chart" && it.toString() == chartJson
            })
            val svg = chartToSvg(chart) ?: throw InputProblem(if (indonesian) "Grafik tidak dapat diekspor." else "This chart cannot be exported.")
            writeSelectedDocument({ mode -> resolver.openOutputStream(uri, mode) }) { it.write(svg.toByteArray(Charsets.UTF_8)) }
            mutable.update { it.copy(notice = if (indonesian) "Grafik SVG diekspor." else "SVG chart exported.") }
        }
    }

    /** Render a bounded PNG only after rechecking the selected result snapshot. */
    fun exportChartPng(resolver: ContentResolver, uri: Uri, chartJson: String) {
        if (!readyForExport()) return
        perform {
            val chart = requireNotNull(mutable.value.result?.knownBlocks()?.firstOrNull {
                (it["type"] as? kotlinx.serialization.json.JsonPrimitive)?.content == "chart" && it.toString() == chartJson
            })
            val png = chartToPng(chart) ?: throw InputProblem(if (indonesian) "Grafik tidak dapat diekspor sebagai PNG." else "This chart cannot be exported as PNG.")
            writeSelectedDocument({ mode -> resolver.openOutputStream(uri, mode) }) { it.write(png) }
            mutable.update { it.copy(notice = if (indonesian) "Grafik PNG diekspor." else "PNG chart exported.") }
        }
    }

    /** Picker callbacks must explain why no bytes were written when the result changed. */
    fun reportStaleOutputExport() {
        if (!closing) mutable.update { it.copy(error = if (indonesian) "Hasil berubah; pilih ulang ekspor." else "The result changed; start the export again.", errorActions = emptyList()) }
    }

    fun reportStaleDatasetExport() {
        if (!closing) mutable.update { it.copy(error = if (indonesian) "Dataset berubah; pilih ulang ekspor." else "The dataset changed; start the export again.", errorActions = emptyList()) }
    }

    private fun readyForExport(): Boolean {
        if (closing) return false
        if (mutable.value.busy) {
            mutable.update { it.copy(error = if (indonesian) "Operasi lain sedang berjalan; pilih ulang ekspor." else "Another operation is running; start the export again.", errorActions = emptyList()) }
            return false
        }
        return true
    }

    private fun showDataset(dataset: DatasetInfo, sampleId: String? = null) {
        paging.clear()
        // Dataset operations have already committed in the engine. Never keep metadata for
        // the old dataset if fetching the first window fails after the commit.
        mutable.update { it.copy(dataset = dataset, sampleId = sampleId, rows = null, columnOffset = 0, inspectedColumn = null, form = null, validation = null, result = null, optionDrafts = emptyMap(), invalidOptions = emptySet(), seedDraft = "0", seedInvalid = false, workspace = Workspace.Data) }
        if (dataset.rowCount > 0) {
            val rows = paging.page(requireNotNull(session), dataset, 0, columnWindow(dataset.columns, 0).map { it.index })
            mutable.update { it.copy(rows = rows) }
        }
    }

    fun undo() = perform {
        val dataset = requireNotNull(mutable.value.dataset)
        if (dataset.canUndo) {
            val updated = mutationResult(verify = { verifyHistoryResult(dataset, it) }) {
                requireNotNull(session).datasetUndo(dataset.datasetId)
            }
            showDataset(updated, mutable.value.sampleId.takeIf { updated.datasetId == dataset.datasetId })
        }
    }

    fun redo() = perform {
        val dataset = requireNotNull(mutable.value.dataset)
        if (dataset.canRedo) {
            val updated = mutationResult(verify = { verifyHistoryResult(dataset, it) }) {
                requireNotNull(session).datasetRedo(dataset.datasetId)
            }
            showDataset(updated, mutable.value.sampleId.takeIf { updated.datasetId == dataset.datasetId })
        }
    }

    private fun verifyHistoryResult(previous: DatasetInfo, updated: DatasetInfo) {
        require(updated.datasetId == previous.datasetId && updated.revision > previous.revision) {
            "Unexpected dataset history response"
        }
    }

    /** A failed mutation may have committed before the response was lost or malformed. */
    private fun mutationResult(verify: (DatasetInfo) -> Unit = {}, call: () -> String): DatasetInfo = try {
        ContractJson.dataset(call()).also(verify)
    } catch (failure: Exception) {
        invalidateUncertainDataset()
        throw failure
    } catch (failure: LinkageError) {
        invalidateUncertainDataset()
        throw failure
    }

    private fun invalidateUncertainDataset() {
        paging.clear()
        mutable.update { it.copy(dataset = null, sampleId = null, rows = null, columnOffset = 0, inspectedColumn = null,
            form = null, validation = null, result = null, optionDrafts = emptyMap(), invalidOptions = emptySet(),
            seedDraft = "0", seedInvalid = false, workspace = Workspace.Data,
            notice = if (indonesian) "Status dataset tidak pasti; buka ulang dataset." else "The dataset state is uncertain; reopen the dataset.") }
    }

    fun inspectColumn(index: Int) = perform {
        val dataset = requireNotNull(mutable.value.dataset)
        val column = requireNotNull(dataset.columns.firstOrNull { it.index == index })
        val profile = parseColumnProfile(requireNotNull(session).datasetColumnProfile(dataset.datasetId, index))
        mutable.update { it.copy(inspectedColumn = InspectedColumn(column, profile)) }
    }

    /** Only the documented CORE v1 operation is sent; a stale dialog cannot mutate a new revision. */
    fun changeMeasure(expectedId: String, expectedRevision: Long, columnName: String, measure: String) {
        if (closing || mutable.value.busy || measure !in setOf("nominal", "ordinal", "scale")) return
        perform {
            val current = mutable.value
            val dataset = current.dataset
            if (!datasetSnapshotMatches(dataset, expectedId, expectedRevision)) {
                throw InputProblem(if (indonesian) "Dataset berubah; pilih ulang tingkat pengukuran." else "The dataset changed; choose the measurement level again.")
            }
            val selected = requireNotNull(dataset)
            val column = selected.columns.firstOrNull { it.name == columnName } ?: throw InputProblem(genericError())
            if (column.measure == measure) return@perform
            val operation = kotlinx.serialization.json.buildJsonObject {
                put("op", kotlinx.serialization.json.JsonPrimitive("set_measure"))
                put("column", kotlinx.serialization.json.JsonPrimitive(columnName))
                put("measure", kotlinx.serialization.json.JsonPrimitive(measure))
            }.toString()
            val updated = mutationResult(verify = { info ->
                require(info.datasetId == selected.datasetId && info.revision > selected.revision &&
                    info.columns.firstOrNull { it.index == column.index && it.name == columnName }?.measure == measure) {
                    "Unexpected dataset mutation response"
                }
            }) { requireNotNull(session).datasetApply(selected.datasetId, operation) }
            showDataset(updated, current.sampleId.takeIf { updated.datasetId == selected.datasetId })
        }
    }

    fun renameColumn(expectedId: String, expectedRevision: Long, oldName: String, newName: String) {
        if (closing || mutable.value.busy) return
        perform {
            val current = mutable.value
            val selected = current.dataset
            if (!datasetSnapshotMatches(selected, expectedId, expectedRevision)) {
                throw InputProblem(if (indonesian) "Dataset berubah; pilih ulang kolom untuk diubah." else "The dataset changed; choose the column again.")
            }
            val dataset = requireNotNull(selected)
            val column = dataset.columns.firstOrNull { it.name == oldName } ?: throw InputProblem(genericError())
            if (!isValidColumnRename(oldName, newName, dataset.columns.map { it.name })) {
                throw InputProblem(if (indonesian) "Nama kolom tidak valid atau sudah digunakan." else "The column name is invalid or already in use.")
            }
            val operation = kotlinx.serialization.json.buildJsonObject {
                put("op", kotlinx.serialization.json.JsonPrimitive("rename"))
                put("column", kotlinx.serialization.json.JsonPrimitive(oldName))
                put("new_name", kotlinx.serialization.json.JsonPrimitive(newName))
            }.toString()
            val updated = mutationResult(verify = { info ->
                require(info.datasetId == dataset.datasetId && info.revision > dataset.revision &&
                    info.columns.firstOrNull { it.index == column.index }?.name == newName &&
                    info.columns.none { it.name == oldName }) { "Unexpected dataset rename response" }
            }) { requireNotNull(session).datasetApply(dataset.datasetId, operation) }
            showDataset(updated, current.sampleId.takeIf { updated.datasetId == dataset.datasetId })
        }
    }

    /** Row offsets are editable only when no filter can change the visible-to-physical mapping. */
    fun editCell(expectedId: String, expectedRevision: Long, columnName: String, row: Long, input: String, systemMissing: Boolean) {
        if (closing || mutable.value.busy) return
        perform {
            val current = mutable.value
            val selected = current.dataset
            if (!datasetSnapshotMatches(selected, expectedId, expectedRevision)) {
                throw InputProblem(if (indonesian) "Dataset berubah; pilih ulang sel." else "The dataset changed; select the cell again.")
            }
            val dataset = requireNotNull(selected)
            val column = dataset.columns.firstOrNull { it.name == columnName } ?: throw InputProblem(genericError())
            if (dataset.filterActive || row !in 0 until dataset.rowCount) throw InputProblem(
                if (indonesian) "Sel tidak dapat diedit saat filter aktif atau baris tidak tersedia." else "The cell cannot be edited with an active filter or an unavailable row.")
            val value = parseCellEdit(column.dtype, input, systemMissing) ?: throw InputProblem(
                if (indonesian) "Nilai tidak sesuai dengan tipe kolom." else "The value does not match the column type.")
            val operation = kotlinx.serialization.json.buildJsonObject {
                put("op", kotlinx.serialization.json.JsonPrimitive("edit_cell"))
                put("column", kotlinx.serialization.json.JsonPrimitive(columnName))
                put("row", kotlinx.serialization.json.JsonPrimitive(row))
                put("value", value)
            }.toString()
            val updated = mutationResult(verify = { info ->
                require(info.datasetId == dataset.datasetId && info.revision > dataset.revision &&
                    info.rowCount == dataset.rowCount && info.columns.firstOrNull { it.index == column.index }?.let {
                        it.name == columnName && it.dtype == column.dtype
                    } == true) { "Unexpected cell edit response" }
            }) { requireNotNull(session).datasetApply(dataset.datasetId, operation) }
            showDataset(updated, current.sampleId.takeIf { updated.datasetId == dataset.datasetId })
            val position = updated.columns.indexOfFirst { it.index == column.index }
            val offset = (position / COLUMN_WINDOW_SIZE) * COLUMN_WINDOW_SIZE
            if (row > 0 || offset > 0) {
                val rows = paging.page(requireNotNull(session), updated, row, columnWindow(updated.columns, offset).map { it.index })
                mutable.update { it.copy(rows = rows, columnOffset = offset) }
            }
        }
    }

    fun dropColumn(expectedId: String, expectedRevision: Long, columnName: String) {
        if (closing || mutable.value.busy) return
        perform {
            val current = mutable.value
            val selected = current.dataset
            if (!datasetSnapshotMatches(selected, expectedId, expectedRevision)) {
                throw InputProblem(if (indonesian) "Dataset berubah; pilih ulang kolom untuk dihapus." else "The dataset changed; choose the column again.")
            }
            val dataset = requireNotNull(selected)
            if (dataset.columns.size <= 1 || dataset.columns.none { it.name == columnName }) throw InputProblem(
                if (indonesian) "Setidaknya satu kolom harus tetap ada." else "At least one column must remain.")
            val operation = kotlinx.serialization.json.buildJsonObject {
                put("op", kotlinx.serialization.json.JsonPrimitive("drop_column"))
                put("column", kotlinx.serialization.json.JsonPrimitive(columnName))
            }.toString()
            val updated = mutationResult(verify = { info ->
                require(info.datasetId == dataset.datasetId && info.revision > dataset.revision &&
                    info.rowCount == dataset.rowCount && info.columnCount == dataset.columnCount - 1 &&
                    info.columns.none { it.name == columnName } &&
                    info.columns.map { it.name }.toSet() == dataset.columns.map { it.name }.toSet() - columnName) {
                    "Unexpected column removal response"
                }
            }) { requireNotNull(session).datasetApply(dataset.datasetId, operation) }
            showDataset(updated, current.sampleId.takeIf { updated.datasetId == dataset.datasetId })
        }
    }

    /** Configure CORE frequency weights; the engine validates every stored value atomically. */
    fun setWeight(expectedId: String, expectedRevision: Long, columnName: String?) {
        if (closing || mutable.value.busy) return
        perform {
            val current = mutable.value
            val selected = current.dataset
            if (!datasetSnapshotMatches(selected, expectedId, expectedRevision)) throw InputProblem(
                if (indonesian) "Dataset berubah; pilih ulang bobot." else "The dataset changed; choose weights again.")
            val dataset = requireNotNull(selected)
            val column = columnName?.let { name ->
                dataset.columns.singleOrNull { it.name == name && it.dtype in setOf("f64", "i64") }
                    ?: throw InputProblem(if (indonesian) "Kolom bobot numerik tidak tersedia." else "The numeric weight column is unavailable.")
            }
            val operation = kotlinx.serialization.json.buildJsonObject {
                put("op", kotlinx.serialization.json.JsonPrimitive("weight"))
                put("column", columnName?.let { kotlinx.serialization.json.JsonPrimitive(it) } ?: kotlinx.serialization.json.JsonNull)
            }.toString()
            val updated = mutationResult(verify = { info ->
                val actual = info.weightColumn
                require(info.datasetId == dataset.datasetId && info.revision > dataset.revision &&
                    info.rowCount == dataset.rowCount && info.columnCount == dataset.columnCount &&
                    info.columns.map { it.index to (it.name to it.dtype) } == dataset.columns.map { it.index to (it.name to it.dtype) } &&
                    info.filterActive == dataset.filterActive && info.splitColumns == dataset.splitColumns &&
                    if (column == null) actual == null || actual is kotlinx.serialization.json.JsonNull
                    else actual is kotlinx.serialization.json.JsonPrimitive && !actual.isString && actual.content == column.index.toString()) {
                    "Unexpected weight response"
                }
            }) { requireNotNull(session).datasetApply(dataset.datasetId, operation) }
            showDataset(updated, current.sampleId.takeIf { updated.datasetId == dataset.datasetId })
        }
    }

    /** Append a recoded column; mappings are reviewed and CORE performs typed conversion. */
    fun recodeColumn(expectedId: String, expectedRevision: Long, source: String, output: String, targetType: String,
                     rules: List<RecodeRuleInput>, otherwise: String) {
        if (closing || mutable.value.busy) return
        val requested = rules.toList()
        perform {
            val current = mutable.value
            val selected = current.dataset
            if (!datasetSnapshotMatches(selected, expectedId, expectedRevision)) throw InputProblem(
                if (indonesian) "Dataset berubah; tinjau ulang recode." else "The dataset changed; review the recode again.")
            val dataset = requireNotNull(selected)
            val operation = recodeColumnOperation(dataset, source, output, targetType, requested, otherwise) ?: throw InputProblem(
                if (indonesian) "Aturan atau tipe recode tidak valid." else "The recode rules or type are invalid.")
            val updated = mutationResult(verify = { info ->
                val added = info.columns.lastOrNull()
                require(info.datasetId == dataset.datasetId && info.revision > dataset.revision &&
                    info.rowCount == dataset.rowCount && info.columnCount.toLong() == dataset.columnCount.toLong() + 1 &&
                    info.columns.size == dataset.columns.size + 1 &&
                    info.columns.dropLast(1).map { it.index to (it.name to it.dtype) } == dataset.columns.map { it.index to (it.name to it.dtype) } &&
                    added != null && added.index >= 0 && dataset.columns.none { it.index == added.index } &&
                    added.name == output && added.dtype == targetType && info.filterActive == dataset.filterActive &&
                    info.weightColumn == dataset.weightColumn && info.splitColumns == dataset.splitColumns) { "Unexpected recode response" }
            }) { requireNotNull(session).datasetApply(dataset.datasetId, operation.toString()) }
            showDataset(updated, current.sampleId.takeIf { updated.datasetId == dataset.datasetId })
        }
    }

    /** CORE determines ordered levels from raw cases and appends a single undoable set. */
    fun makeDummyColumns(expectedId: String, expectedRevision: Long, columnName: String, prefix: String,
                         dropFirst: Boolean, includeMissing: Boolean) {
        if (closing || mutable.value.busy) return
        perform {
            val current = mutable.value
            val selected = current.dataset
            if (!datasetSnapshotMatches(selected, expectedId, expectedRevision)) throw InputProblem(
                if (indonesian) "Dataset berubah; pilih ulang kolom dummy." else "The dataset changed; review dummy columns again.")
            val dataset = requireNotNull(selected)
            val operation = dummyColumnsOperation(dataset, columnName, prefix, dropFirst, includeMissing) ?: throw InputProblem(
                if (indonesian) "Kolom atau awalan dummy tidak valid." else "The dummy source or prefix is invalid.")
            val updated = mutationResult(verify = { info ->
                val added = info.columns.drop(dataset.columns.size)
                val oldNames = dataset.columns.map { it.name }.toSet()
                val oldIndices = dataset.columns.map { it.index }.toSet()
                val expectedLevels = added.size - if (includeMissing) 1 else 0
                val expectedNames = if (expectedLevels < 0) emptyList() else
                    (0 until expectedLevels).map { "${prefix}_level_${it + if (dropFirst) 2 else 1}" } +
                        if (includeMissing) listOf("${prefix}_missing") else emptyList()
                require(info.datasetId == dataset.datasetId && info.revision > dataset.revision &&
                    info.rowCount == dataset.rowCount && added.size in 1..256 &&
                    info.columnCount.toLong() == dataset.columnCount.toLong() + added.size &&
                    info.columns.take(dataset.columns.size).map { it.index to (it.name to it.dtype) } == dataset.columns.map { it.index to (it.name to it.dtype) } &&
                    added.map { it.name } == expectedNames &&
                    added.all { it.index >= 0 && it.index !in oldIndices && it.name !in oldNames && it.dtype == "bool" && it.measure == "nominal" } &&
                    added.map { it.name }.distinct().size == added.size && added.map { it.index }.distinct().size == added.size &&
                    info.filterActive == dataset.filterActive && info.weightColumn == dataset.weightColumn && info.splitColumns == dataset.splitColumns) {
                    "Unexpected dummy-column response"
                }
            }) { requireNotNull(session).datasetApply(dataset.datasetId, operation.toString()) }
            showDataset(updated, current.sampleId.takeIf { updated.datasetId == dataset.datasetId })
        }
    }

    /** CORE parses/evaluates the bounded expression and appends one reversible column. */
    fun computeColumn(expectedId: String, expectedRevision: Long, name: String, expression: String) {
        if (closing || mutable.value.busy) return
        perform {
            val current = mutable.value
            val selected = current.dataset
            if (!datasetSnapshotMatches(selected, expectedId, expectedRevision)) throw InputProblem(
                if (indonesian) "Dataset berubah; susun ulang kolom hitung." else "The dataset changed; review the computed column again.")
            val dataset = requireNotNull(selected)
            val operation = computeColumnOperation(dataset, name, expression) ?: throw InputProblem(
                if (indonesian) "Nama atau ekspresi kolom tidak valid." else "The column name or expression is invalid.")
            val updated = mutationResult(verify = { info ->
                val added = info.columns.lastOrNull()
                require(info.datasetId == dataset.datasetId && info.revision > dataset.revision &&
                    info.rowCount == dataset.rowCount && info.columnCount == dataset.columnCount + 1 &&
                    info.columns.size == dataset.columns.size + 1 &&
                    info.columns.dropLast(1).map { it.index to (it.name to it.dtype) } == dataset.columns.map { it.index to (it.name to it.dtype) } &&
                    added != null && added.index >= 0 && dataset.columns.none { it.index == added.index } &&
                    added.name == name && added.dtype == "f64" && added.measure == "scale" &&
                    info.filterActive == dataset.filterActive && info.weightColumn == dataset.weightColumn &&
                    info.splitColumns == dataset.splitColumns) { "Unexpected computed-column response" }
            }) { requireNotNull(session).datasetApply(dataset.datasetId, operation.toString()) }
            showDataset(updated, current.sampleId.takeIf { updated.datasetId == dataset.datasetId })
        }
    }

    /** CORE stores a single static case-selection mask; never silently combine predicates. */
    fun setCaseFilter(expectedId: String, expectedRevision: Long, columnName: String?, comparison: String, input: String) {
        if (closing || mutable.value.busy) return
        perform {
            val current = mutable.value
            val selected = current.dataset
            if (!datasetSnapshotMatches(selected, expectedId, expectedRevision)) throw InputProblem(
                if (indonesian) "Dataset berubah; pilih ulang filter." else "The dataset changed; choose the filter again.")
            val dataset = requireNotNull(selected)
            val operation = if (columnName == null) {
                if (!dataset.filterActive) throw InputProblem(if (indonesian) "Tidak ada filter aktif." else "No filter is active.")
                clearCaseFilterOperation()
            } else {
                if (!validSplitName(dataset, columnName)) throw InputProblem(
                    if (indonesian) "Kolom filter tidak tersedia." else "The filter column is unavailable.")
                val column = dataset.columns.single { it.name == columnName }
                caseFilterOperation(column, comparison, input)
                    ?: throw InputProblem(if (indonesian) "Nilai atau perbandingan filter tidak valid." else "The filter value or comparison is invalid.")
            }
            val updated = mutationResult(verify = { info ->
                require(info.datasetId == dataset.datasetId && info.revision > dataset.revision &&
                    info.rowCount == dataset.rowCount && info.columnCount == dataset.columnCount &&
                    info.columns.map { it.index to (it.name to it.dtype) } == dataset.columns.map { it.index to (it.name to it.dtype) } &&
                    info.filterActive == (columnName != null) && info.weightColumn == dataset.weightColumn &&
                    info.splitColumns == dataset.splitColumns) { "Unexpected case filter response" }
            }) { requireNotNull(session).datasetApply(dataset.datasetId, operation.toString()) }
            showDataset(updated, current.sampleId.takeIf { updated.datasetId == dataset.datasetId })
        }
    }

    /** Apply a reviewed flat AND/OR group as one replacement mask and one history action. */
    fun setCaseFilterGroup(expectedId: String, expectedRevision: Long, logic: String, conditions: List<CaseFilterCondition>) {
        if (closing || mutable.value.busy) return
        val requested = conditions.toList()
        perform {
            val current = mutable.value
            val selected = current.dataset
            if (!datasetSnapshotMatches(selected, expectedId, expectedRevision)) throw InputProblem(
                if (indonesian) "Dataset berubah; pilih ulang filter." else "The dataset changed; choose the filter again.")
            val dataset = requireNotNull(selected)
            val operation = caseFilterGroupOperation(dataset, logic, requested) ?: throw InputProblem(
                if (indonesian) "Kelompok filter tidak valid." else "The filter group is invalid.")
            val updated = mutationResult(verify = { info ->
                require(info.datasetId == dataset.datasetId && info.revision > dataset.revision &&
                    info.rowCount == dataset.rowCount && info.columnCount == dataset.columnCount &&
                    info.columns.map { it.index to (it.name to it.dtype) } == dataset.columns.map { it.index to (it.name to it.dtype) } &&
                    info.filterActive && info.weightColumn == dataset.weightColumn && info.splitColumns == dataset.splitColumns) {
                    "Unexpected case filter group response"
                }
            }) { requireNotNull(session).datasetApply(dataset.datasetId, operation.toString()) }
            showDataset(updated, current.sampleId.takeIf { updated.datasetId == dataset.datasetId })
        }
    }

    /** Change ordered group keys atomically; a stale review must never mutate another revision. */
    fun setSplit(expectedId: String, expectedRevision: Long, names: List<String>) {
        if (closing || mutable.value.busy) return
        val requested = names.toList()
        perform {
            val current = mutable.value
            val selected = current.dataset
            if (!datasetSnapshotMatches(selected, expectedId, expectedRevision)) throw InputProblem(
                if (indonesian) "Dataset berubah; pilih ulang grup." else "The dataset changed; choose groups again.")
            val dataset = requireNotNull(selected)
            if (!validSplitNames(dataset, requested)) throw InputProblem(
                if (indonesian) "Kolom grup tidak valid atau terlalu banyak." else "Group columns are invalid or exceed the limit.")
            val indices = requested.map { name -> dataset.columns.single { it.name == name }.index }
            val operation = kotlinx.serialization.json.buildJsonObject {
                put("op", kotlinx.serialization.json.JsonPrimitive("split"))
                put("columns", kotlinx.serialization.json.JsonArray(requested.map { kotlinx.serialization.json.JsonPrimitive(it) }))
            }.toString()
            val updated = mutationResult(verify = { info ->
                require(info.datasetId == dataset.datasetId && info.revision > dataset.revision &&
                    info.rowCount == dataset.rowCount && info.columnCount == dataset.columnCount &&
                    info.columns.map { it.index to (it.name to it.dtype) } == dataset.columns.map { it.index to (it.name to it.dtype) } &&
                    info.filterActive == dataset.filterActive && info.weightColumn == dataset.weightColumn &&
                    info.splitColumns == indices.map { kotlinx.serialization.json.JsonPrimitive(it) }) { "Unexpected split response" }
            }) { requireNotNull(session).datasetApply(dataset.datasetId, operation) }
            showDataset(updated, current.sampleId.takeIf { updated.datasetId == dataset.datasetId })
        }
    }

    /** CORE sorts whole rows stably; the engine owns ordering and missing-value semantics. */
    fun sortRows(expectedId: String, expectedRevision: Long, columnName: String, direction: String) {
        if (closing || mutable.value.busy || direction !in setOf("asc", "desc")) return
        perform {
            val current = mutable.value
            val selected = current.dataset
            if (!datasetSnapshotMatches(selected, expectedId, expectedRevision)) {
                throw InputProblem(if (indonesian) "Dataset berubah; pilih ulang pengurutan." else "The dataset changed; choose the sort again.")
            }
            val dataset = requireNotNull(selected)
            if (dataset.filterActive || !validSplitName(dataset, columnName)) throw InputProblem(
                if (indonesian) "Pengurutan tidak tersedia untuk dataset ini." else "Sorting is unavailable for this dataset.")
            val operation = kotlinx.serialization.json.buildJsonObject {
                put("op", kotlinx.serialization.json.JsonPrimitive("sort"))
                put("column", kotlinx.serialization.json.JsonPrimitive(columnName))
                put("direction", kotlinx.serialization.json.JsonPrimitive(direction))
            }.toString()
            val updated = mutationResult(verify = { info ->
                require(info.datasetId == dataset.datasetId && info.revision > dataset.revision &&
                    info.rowCount == dataset.rowCount && info.columnCount == dataset.columnCount &&
                    info.columns.map { it.index to (it.name to it.dtype) } == dataset.columns.map { it.index to (it.name to it.dtype) } &&
                    info.filterActive == dataset.filterActive && info.weightColumn == dataset.weightColumn &&
                    info.splitColumns == dataset.splitColumns) {
                    "Unexpected sort response"
                }
            }) { requireNotNull(session).datasetApply(dataset.datasetId, operation) }
            showDataset(updated, current.sampleId.takeIf { updated.datasetId == dataset.datasetId })
        }
    }

    fun addMissingCode(expectedId: String, expectedRevision: Long, columnName: String, input: String) {
        if (closing || mutable.value.busy) return
        perform {
            val current = mutable.value
            val selected = current.dataset
            if (!datasetSnapshotMatches(selected, expectedId, expectedRevision)) {
                throw InputProblem(if (indonesian) "Dataset berubah; pilih ulang kode missing." else "The dataset changed; choose the missing code again.")
            }
            val dataset = requireNotNull(selected)
            val column = dataset.columns.firstOrNull { it.name == columnName } ?: throw InputProblem(genericError())
            val codes = appendMissingCode(column.dtype, column.userMissing, input) ?: throw InputProblem(
                if (indonesian) "Kode missing tidak valid, duplikat, atau definisi lama belum didukung." else "The missing code is invalid, duplicated, or existing definitions are unsupported.")
            val operation = kotlinx.serialization.json.buildJsonObject {
                put("op", kotlinx.serialization.json.JsonPrimitive("set_user_missing"))
                put("column", kotlinx.serialization.json.JsonPrimitive(columnName))
                put("values", kotlinx.serialization.json.JsonArray(codes))
            }.toString()
            val updated = mutationResult(verify = { info ->
                val updatedColumn = info.columns.firstOrNull { it.index == column.index && it.name == columnName && it.dtype == column.dtype }
                require(info.datasetId == dataset.datasetId && info.revision > dataset.revision && updatedColumn != null &&
                    missingCodesMatch(column.dtype, codes, updatedColumn.userMissing)) { "Unexpected missing-code response" }
            }) { requireNotNull(session).datasetApply(dataset.datasetId, operation) }
            showDataset(updated, current.sampleId.takeIf { updated.datasetId == dataset.datasetId })
        }
    }

    fun addValueLabel(expectedId: String, expectedRevision: Long, columnName: String, code: String, label: String) {
        if (closing || mutable.value.busy) return
        perform {
            val current = mutable.value
            val selected = current.dataset
            if (!datasetSnapshotMatches(selected, expectedId, expectedRevision)) {
                throw InputProblem(if (indonesian) "Dataset berubah; pilih ulang label nilai." else "The dataset changed; choose the value label again.")
            }
            val dataset = requireNotNull(selected)
            val column = dataset.columns.firstOrNull { it.name == columnName } ?: throw InputProblem(genericError())
            val labels = appendValueLabel(column.valueLabels, code, label) ?: throw InputProblem(
                if (indonesian) "Kode atau label tidak valid, duplikat, atau terlalu banyak." else "The code or label is invalid, duplicated, or there are too many labels.")
            val operation = kotlinx.serialization.json.buildJsonObject {
                put("op", kotlinx.serialization.json.JsonPrimitive("set_value_labels"))
                put("column", kotlinx.serialization.json.JsonPrimitive(columnName))
                put("labels", kotlinx.serialization.json.JsonObject(labels.mapValues { kotlinx.serialization.json.JsonPrimitive(it.value) }))
            }.toString()
            val updated = mutationResult(verify = { info ->
                val updatedColumn = info.columns.firstOrNull { it.index == column.index && it.name == columnName }
                require(info.datasetId == dataset.datasetId && info.revision > dataset.revision && updatedColumn?.valueLabels == labels) {
                    "Unexpected value-label response"
                }
            }) { requireNotNull(session).datasetApply(dataset.datasetId, operation) }
            showDataset(updated, current.sampleId.takeIf { updated.datasetId == dataset.datasetId })
        }
    }

    fun removeMissingCode(expectedId: String, expectedRevision: Long, columnName: String, index: Int) {
        if (closing || mutable.value.busy) return
        perform {
            val current = mutable.value
            val selected = current.dataset
            if (!datasetSnapshotMatches(selected, expectedId, expectedRevision)) {
                throw InputProblem(if (indonesian) "Dataset berubah; pilih ulang kode missing." else "The dataset changed; choose the missing code again.")
            }
            val dataset = requireNotNull(selected)
            val column = dataset.columns.firstOrNull { it.name == columnName } ?: throw InputProblem(genericError())
            val codes = removeMissingCode(column.dtype, column.userMissing, index) ?: throw InputProblem(
                if (indonesian) "Kode missing tidak tersedia atau definisinya belum didukung." else "The missing code is unavailable or its definition is unsupported.")
            val operation = kotlinx.serialization.json.buildJsonObject {
                put("op", kotlinx.serialization.json.JsonPrimitive("set_user_missing"))
                put("column", kotlinx.serialization.json.JsonPrimitive(columnName))
                put("values", kotlinx.serialization.json.JsonArray(codes))
            }.toString()
            val updated = mutationResult(verify = { info ->
                val updatedColumn = info.columns.firstOrNull { it.index == column.index && it.name == columnName && it.dtype == column.dtype }
                require(info.datasetId == dataset.datasetId && info.revision > dataset.revision && updatedColumn != null &&
                    missingCodesMatch(column.dtype, codes, updatedColumn.userMissing)) { "Unexpected missing-code removal response" }
            }) { requireNotNull(session).datasetApply(dataset.datasetId, operation) }
            showDataset(updated, current.sampleId.takeIf { updated.datasetId == dataset.datasetId })
        }
    }

    fun updateValueLabel(expectedId: String, expectedRevision: Long, columnName: String, code: String, label: String?) {
        if (closing || mutable.value.busy) return
        perform {
            val current = mutable.value
            val selected = current.dataset
            if (!datasetSnapshotMatches(selected, expectedId, expectedRevision)) {
                throw InputProblem(if (indonesian) "Dataset berubah; pilih ulang label nilai." else "The dataset changed; choose the value label again.")
            }
            val dataset = requireNotNull(selected)
            val column = dataset.columns.firstOrNull { it.name == columnName } ?: throw InputProblem(genericError())
            val labels = updateValueLabel(column.valueLabels, code, label) ?: throw InputProblem(
                if (indonesian) "Label nilai tidak tersedia atau tidak valid." else "The value label is unavailable or invalid.")
            val operation = kotlinx.serialization.json.buildJsonObject {
                put("op", kotlinx.serialization.json.JsonPrimitive("set_value_labels"))
                put("column", kotlinx.serialization.json.JsonPrimitive(columnName))
                put("labels", kotlinx.serialization.json.JsonObject(labels.mapValues { kotlinx.serialization.json.JsonPrimitive(it.value) }))
            }.toString()
            val updated = mutationResult(verify = { info ->
                val updatedColumn = info.columns.firstOrNull { it.index == column.index && it.name == columnName }
                require(info.datasetId == dataset.datasetId && info.revision > dataset.revision && updatedColumn?.valueLabels == labels) {
                    "Unexpected value-label update response"
                }
            }) { requireNotNull(session).datasetApply(dataset.datasetId, operation) }
            showDataset(updated, current.sampleId.takeIf { updated.datasetId == dataset.datasetId })
        }
    }

    fun closeInspector() { mutable.update { it.copy(inspectedColumn = null) } }

    fun showPage(row: Long) = perform {
        val dataset = requireNotNull(mutable.value.dataset)
        val rows = paging.page(requireNotNull(session), dataset, row, columnWindow(dataset.columns, mutable.value.columnOffset).map { it.index })
        mutable.update { it.copy(rows = rows) }
    }

    fun showColumns(offset: Int) = perform {
        val current = mutable.value
        val dataset = requireNotNull(current.dataset)
        require(offset >= 0 && offset < dataset.columns.size && offset % COLUMN_WINDOW_SIZE == 0)
        val columns = columnWindow(dataset.columns, offset)
        val rows = if (dataset.rowCount > 0) paging.page(requireNotNull(session), dataset,
            (current.rows?.offset ?: 0).coerceAtMost(dataset.rowCount - 1), columns.map { it.index }) else null
        mutable.update { it.copy(columnOffset = offset, rows = rows) }
    }

    fun navigate(workspace: Workspace) {
        if (!closing) mutable.update { it.copy(workspace = workspace) }
    }

    fun chooseMethod(method: Method) {
        if (closing || mutable.value.busy || !isMethodSelectable(method)) return
        val dataset = mutable.value.dataset ?: return
        val profile = method.profilesSupported.firstOrNull { it == "neutral" } ?: method.profilesSupported.firstOrNull() ?: return
        mutable.update { it.copy(form = AnalysisForm(method, dataset, profile), validation = null, optionDrafts = emptyMap(), invalidOptions = emptySet(), seedDraft = "0", seedInvalid = false, workspace = Workspace.Analyze) }
        scheduleValidation()
    }

    /** A catalog template only pre-fills a reviewable form; validation and Run remain explicit. */
    fun chooseSampleMethod(method: Method) {
        if (closing || mutable.value.busy || !isMethodSelectable(method)) return
        val current = mutable.value
        val dataset = current.dataset ?: return
        val sample = current.samples.firstOrNull { it.id == current.sampleId }
        val form = sampleTemplateForm(sample, method, dataset)
        if (form == null) { chooseMethod(method); return }
        mutable.update { it.copy(form = form, validation = null, optionDrafts = emptyMap(), invalidOptions = emptySet(),
            seedDraft = "0", seedInvalid = false, workspace = Workspace.Analyze,
            notice = if (indonesian) "Template sample diterapkan. Periksa variabel dan opsi sebelum menjalankan." else "Sample template applied. Review variables and options before running.") }
        scheduleValidation(preserveMessages = true)
    }

    fun clearMethod() {
        if (!closing && !mutable.value.busy) {
            cancelValidation()
            mutable.update { it.copy(form = null, validation = null, validating = false) }
        }
    }

    fun selectProfile(profile: String) {
        editForm { it.copy(profile = profile) }
    }

    fun toggleColumn(slot: String, column: String) {
        editForm { form -> toggleSlotColumn(form, slot, column) }
    }

    /** Restore only into the same live dataset snapshot and an empty role mapping. */
    fun restoreVariableSelection(draft: VariableDraft, expectedId: String, expectedRevision: Long): Boolean {
        while (true) {
            if (closing) return false
            val current = mutable.value
            if (current.busy) return false
            val form = current.form ?: return false
            if (!datasetSnapshotMatches(current.dataset, expectedId, expectedRevision) ||
                form.dataset.datasetId != expectedId || form.dataset.revision != expectedRevision ||
                form.roles.values.any { it.isNotEmpty() }) return false
            val restored = restoreVariableDraft(draft, form) ?: return false
            val updated = current.copy(form = restored, validation = null, workspace = Workspace.Analyze,
                notice = if (indonesian) "Pilihan variabel dipulihkan. Periksa dataset dan opsi sebelum menjalankan." else "Variable selection restored. Review the dataset and options before running.")
            if (mutable.compareAndSet(current, updated)) {
                scheduleValidation(preserveMessages = true)
                return true
            }
        }
    }

    fun editOption(option: MethodOption, input: String) {
        if (closing || mutable.value.busy || mutable.value.form?.method?.options?.firstOrNull { it.key == option.key } != option) return
        if (input.length > MAX_OPTION_INPUT_CHARS) {
            mutable.update { current ->
                if (current.busy || current.form?.method?.options?.firstOrNull { it.key == option.key } != option) current
                else current.copy(invalidOptions = current.invalidOptions + option.key, validation = null,
                    error = if (indonesian) "Input opsi terlalu panjang; teks sebelumnya dipertahankan. Ubah opsi untuk melanjutkan." else "Option input is too long; the previous text was kept. Edit the option to continue.", errorActions = emptyList())
            }
            scheduleValidation(preserveMessages = true)
            return
        }
        val parsed = parseOptionInput(option, input)
        mutable.update { current ->
            val form = current.form ?: return@update current
            if (current.busy || form.method.options.firstOrNull { it.key == option.key } != option) return@update current
            current.copy(
                form = if (parsed != null) form.copy(options = form.options + (option.key to parsed)) else form,
                optionDrafts = current.optionDrafts + (option.key to input),
                invalidOptions = if (parsed == null) current.invalidOptions + option.key else current.invalidOptions - option.key,
                validation = null,
            )
        }
        scheduleValidation()
    }

    fun chooseOption(option: MethodOption, value: JsonElement) {
        if (closing || mutable.value.busy || mutable.value.form?.method?.options?.firstOrNull { it.key == option.key } != option) return
        mutable.update { current ->
            val form = current.form ?: return@update current
            val actual = form.method.options.firstOrNull { it.key == option.key } ?: return@update current
            if (current.busy || actual != option) return@update current
            val allowed = when (actual.type) {
                "bool" -> value == kotlinx.serialization.json.JsonPrimitive(true) || value == kotlinx.serialization.json.JsonPrimitive(false)
                "enum" -> value in actual.choices
                else -> false
            }
            if (!allowed) return@update current
            current.copy(form = form.copy(options = form.options + (actual.key to value)), validation = null)
        }
        scheduleValidation()
    }

    fun editSeed(input: String) {
        if (closing || mutable.value.busy) return
        if (input.length > MAX_SEED_INPUT_CHARS) {
            mutable.update { current ->
                if (current.busy || current.form == null) current else current.copy(seedInvalid = true, validation = null,
                    error = if (indonesian) "Input seed terlalu panjang; teks sebelumnya dipertahankan. Ubah seed untuk melanjutkan." else "Seed input is too long; the previous text was kept. Edit the seed to continue.", errorActions = emptyList())
            }
            scheduleValidation(preserveMessages = true)
            return
        }
        val parsed = input.toULongOrNull()
        mutable.update { current ->
            val form = current.form ?: return@update current
            if (current.busy) return@update current
            current.copy(form = if (parsed != null) form.copy(seed = parsed) else form, seedDraft = input, seedInvalid = parsed == null, validation = null)
        }
        scheduleValidation()
    }

    private fun editForm(edit: (AnalysisForm) -> AnalysisForm) {
        if (closing || mutable.value.busy) return
        mutable.update { current -> current.form?.let { current.copy(form = edit(it), validation = null) } ?: current }
        scheduleValidation()
    }

    /** Validation is debounced, cancellable and versioned; obsolete replies are never applied. */
    fun validate() = scheduleValidation(delayMillis = 0)

    private fun cancelValidation(): Long {
        val version = validationVersion.incrementAndGet()
        validationJob?.cancel()
        validationJob = null
        return version
    }

    private fun scheduleValidation(delayMillis: Long = 300, preserveMessages: Boolean = false) {
        val version = cancelValidation()
        val snapshot = mutable.value
        val form = snapshot.form
        if (closing || snapshot.busy || form == null || form.problems().isNotEmpty() || snapshot.invalidOptions.isNotEmpty() || snapshot.seedInvalid) {
            mutable.update { if (preserveMessages) it.copy(validating = false) else it.copy(validating = false, error = null, errorActions = emptyList()) }
            return
        }
        mutable.update { if (preserveMessages) it.copy(validation = null, validating = true) else it.copy(validation = null, validating = true, error = null, errorActions = emptyList()) }
        validationJob = scope.launch {
            try {
                if (delayMillis > 0) delay(delayMillis)
                val validated = withContext(Dispatchers.IO) {
                    lock.withLock {
                        if (version != validationVersion.get() || closing || mutable.value.busy || mutable.value.form != form) null
                        else ContractJson.validation(requireNotNull(session).validateRequest(ContractJson.request(form.request())))
                    }
                }
                if (validated != null && version == validationVersion.get() && !closing) {
                    mutable.update { if (it.form == form && !it.busy) it.copy(validation = validated, validating = false) else it }
                }
            } catch (e: CancellationException) { throw e
            } catch (e: Exception) {
                if (version == validationVersion.get() && !closing && (!preserveMessages || mutable.value.error == null)) reportException(e)
            } catch (e: LinkageError) {
                if (version == validationVersion.get() && !closing) mutable.update { it.copy(connection = Connection.Failed, error = genericError()) }
            } finally {
                if (version == validationVersion.get()) mutable.update { it.copy(validating = false) }
            }
        }
    }

    fun run() {
        val current = mutable.value
        val form = current.form ?: return
        if (current.busy || current.validating || form.problems().isNotEmpty() || current.invalidOptions.isNotEmpty() || current.seedInvalid || current.validation?.ok != true ||
            current.validation.issues.any { it.severity == "error" }) return
        val cancelRequested = AtomicBoolean(false)
        perform(cancelRequested) {
            val runner = RunningAnalysis(requireNotNull(session), form.request())
            active.set(runner)
            try {
                if (closing || cancelRequested.get()) runner.cancel()
                val outcome = runner.run { progress -> mutable.update { it.copy(progress = progress.progress.coerceIn(0, 100)) } }
                when (outcome) {
                    is AnalysisOutcome.Success -> mutable.update { it.copy(result = outcome.result, workspace = Workspace.Output, completedRuns = it.completedRuns + 1) }
                    is AnalysisOutcome.Invalid -> mutable.update { it.copy(validation = outcome.validation) }
                    is AnalysisOutcome.Failed -> reportJobError(outcome.error)
                    AnalysisOutcome.Cancelled -> Unit
                }
            } finally {
                active.compareAndSet(runner, null)
            }
        }
    }

    fun runScript(language: String, source: String) {
        val current = mutable.value
        if (current.busy || language !in setOf("stata", "spss", "eviews") || source.isBlank() || source.length > MAX_SCRIPT_CHARS ||
            !isValidScriptUnicode(source) || current.methods.none { it.id == "script.run.$language" && it.status == "implemented" }) return
        val datasetId = current.dataset?.datasetId
        val cancelRequested = AtomicBoolean(false)
        perform(cancelRequested) {
            mutable.update { it.copy(result = null) }
            val runner = RunningAnalysis.script(requireNotNull(session), language, source, datasetId)
            active.set(runner)
            try {
                if (closing || cancelRequested.get()) runner.cancel()
                when (val outcome = runner.run { progress -> mutable.update { it.copy(progress = progress.progress.coerceIn(0, 100)) } }) {
                    is AnalysisOutcome.Success -> mutable.update { it.copy(result = outcome.result, workspace = Workspace.Output, completedRuns = it.completedRuns + 1) }
                    is AnalysisOutcome.Failed -> reportJobError(outcome.error)
                    is AnalysisOutcome.Invalid -> mutable.update { it.copy(validation = outcome.validation) }
                    AnalysisOutcome.Cancelled -> Unit
                }
            } finally {
                active.compareAndSet(runner, null)
                // Script side effects and revision reporting are not specified by the bridge.
                // Do not present stale rows or allow a request against stale dataset metadata.
                if (datasetId != null) {
                    paging.clear()
                    mutable.update { it.copy(dataset = null, sampleId = null, rows = null, columnOffset = 0, inspectedColumn = null, form = null, validation = null,
                        optionDrafts = emptyMap(), invalidOptions = emptySet(), seedDraft = "0", seedInvalid = false,
                        notice = if (indonesian) "Buka ulang dataset setelah menjalankan skrip." else "Reopen the dataset after running a script.") }
                }
            }
        }
    }

    fun cancelRun() {
        if (closing) return
        val cancellation = pendingCancellation.get() ?: return
        cancellation.set(true)
        val runner = active.get()
        runner?.requestCancel()
        scope.launch {
            try { runner?.cancel() } catch (e: Exception) { reportException(e)
            } catch (_: LinkageError) { mutable.update { it.copy(connection = Connection.Failed, error = genericError()) } }
        }
    }

    fun dismissError() { mutable.update { it.copy(error = null, errorActions = emptyList(), notice = null) } }

    /** The current job is cancelled before the session is closed; both operations stay off Main. */
    fun close() {
        if (closing) return
        closing = true
        cancelValidation()
        scope.launch {
            try {
                try { active.get()?.cancel() } catch (_: Exception) { /* close remains necessary */
                } catch (_: LinkageError) { /* still release the session and temporary files */ }
                withContext(Dispatchers.IO) {
                    lock.withLock {
                        try { session?.close() } finally {
                            session = null
                            paging.clear()
                            temporaryFiles.forEach { it.delete() }
                            temporaryFiles.clear()
                        }
                    }
                }
            } catch (_: Exception) {
                // The session is being disposed; temporary-file cleanup has already run.
            } catch (_: LinkageError) {
                // The native bridge could not close; do not crash the host Activity.
            } finally { scope.cancel() }
        }
    }

    private fun perform(jobCancellation: AtomicBoolean? = null, block: suspend () -> Unit) {
        if (closing || mutable.value.busy) return
        if (jobCancellation != null) pendingCancellation.set(jobCancellation)
        val interruptedForm = mutable.value.form.takeIf { mutable.value.validating }
        cancelValidation()
        mutable.update { it.copy(busy = true, jobActive = jobCancellation != null, validating = false, error = null, errorActions = emptyList(), notice = null, progress = null) }
        scope.launch {
            try {
                withContext(Dispatchers.IO) { lock.withLock { block() } }
            } catch (e: CancellationException) { throw e
            } catch (e: InputProblem) {
                mutable.update { it.copy(error = e.userMessage) }
            } catch (e: Exception) {
                reportException(e, connectionFailed = mutable.value.connection == Connection.Loading)
            } catch (e: LinkageError) {
                mutable.update { it.copy(connection = Connection.Failed, error = genericError()) }
            } finally {
                if (jobCancellation != null) pendingCancellation.compareAndSet(jobCancellation, null)
                mutable.update { it.copy(busy = false, jobActive = false, progress = null) }
                // A read or export can interrupt the debounce while the analysis form remains
                // unchanged. Resume validation so returning to Analyze does not strand Run.
                if (!closing && interruptedForm != null && mutable.value.form == interruptedForm && mutable.value.validation == null) {
                    scheduleValidation(preserveMessages = true)
                }
            }
        }
    }

    private fun actionLabels(actions: List<SuggestedAction>): List<String> = actions.mapNotNull { action ->
        val label = if (indonesian) action.labelId else action.labelEn
        label.takeIf { it.isNotBlank() }?.let { safeEngineMessage(it, indonesian) }
    }
    private fun reportException(error: Exception, connectionFailed: Boolean = false) {
        val human = humanizeEngineError(error, indonesian)
        mutable.update { it.copy(connection = if (connectionFailed) Connection.Failed else it.connection,
            error = human.message, errorActions = actionLabels(human.actions)) }
    }
    private fun reportJobError(error: EngineError?) {
        mutable.update { it.copy(error = error?.let { issue -> safeEngineMessage(if (indonesian) issue.messageId else issue.messageEn, indonesian) } ?: genericError(),
            errorActions = actionLabels(error?.suggestedActions.orEmpty())) }
    }
    private fun genericError() = safeEngineMessage(null, indonesian)
}

private class InputProblem(val userMessage: String) : Exception()

data class InspectedColumn(val column: DatasetColumn, val profile: ColumnProfile)

enum class Connection { Loading, Missing, Failed, Ready }
enum class Workspace { Data, Analyze, Canvas, Output }
data class WorkspaceState(
    val connection: Connection = Connection.Loading,
    val workspace: Workspace = Workspace.Data,
    val busy: Boolean = false,
    val jobActive: Boolean = false,
    val completedRuns: Long = 0,
    val progress: Int? = null,
    val error: String? = null,
    val errorActions: List<String> = emptyList(),
    val notice: String? = null,
    val samples: List<SampleDataset> = emptyList(),
    val methods: List<Method> = emptyList(),
    val dataset: DatasetInfo? = null,
    val sampleId: String? = null,
    val rows: RowsWindow? = null,
    val columnOffset: Int = 0,
    val inspectedColumn: InspectedColumn? = null,
    val form: AnalysisForm? = null,
    val optionDrafts: Map<String, String> = emptyMap(),
    val invalidOptions: Set<String> = emptySet(),
    val seedDraft: String = "0",
    val seedInvalid: Boolean = false,
    val validation: ValidationResult? = null,
    val validating: Boolean = false,
    val result: AnalysisResult? = null,
)
