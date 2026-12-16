package id.statforge.app

import id.statforge.engine.api.*
import java.util.concurrent.atomic.AtomicReference
import kotlinx.coroutines.CancellationException
import kotlinx.coroutines.CoroutineDispatcher
import kotlinx.coroutines.CoroutineScope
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

/** Activity-owned coordinator; calls into the synchronous engine are serialized on IO. */
class WorkspaceController(
    private val indonesian: Boolean,
    dispatcher: CoroutineDispatcher = Dispatchers.Main.immediate,
    private val gatewayLoader: () -> EngineGateway? = EngineGatewayLoader::load,
) {
    private val scope = CoroutineScope(SupervisorJob() + dispatcher)
    private val lock = Mutex()
    private var session: EngineSession? = null
    private val paging = WindowPaging(pageSize = 50, maxPages = 4)
    private val active = AtomicReference<RunningAnalysis?>(null)
    @Volatile private var closing = false
    private val mutable = MutableStateFlow(WorkspaceState())
    val state: StateFlow<WorkspaceState> = mutable.asStateFlow()

    fun start() = perform {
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

    fun loadSample(id: String) = perform {
        val engine = requireNotNull(session)
        val dataset = ContractJson.dataset(engine.loadSampleDataset(id))
        paging.clear()
        val rows = if (dataset.rowCount > 0) paging.page(engine, dataset, 0, dataset.columns.map { it.index }) else null
        mutable.update { it.copy(dataset = dataset, rows = rows, form = null, validation = null, result = null, workspace = Workspace.Data) }
    }

    fun showPage(row: Long) = perform {
        val dataset = requireNotNull(mutable.value.dataset)
        val rows = paging.page(requireNotNull(session), dataset, row, dataset.columns.map { it.index })
        mutable.update { it.copy(rows = rows) }
    }

    fun navigate(workspace: Workspace) {
        if (!closing) mutable.update { it.copy(workspace = workspace) }
    }

    fun chooseMethod(method: Method) {
        if (closing || mutable.value.busy || method.status != "implemented") return
        val dataset = mutable.value.dataset ?: return
        val profile = method.profilesSupported.firstOrNull { it == "neutral" } ?: method.profilesSupported.firstOrNull() ?: return
        mutable.update { it.copy(form = AnalysisForm(method, dataset, profile), validation = null, workspace = Workspace.Analyze) }
    }

    fun clearMethod() {
        if (!closing && !mutable.value.busy) mutable.update { it.copy(form = null, validation = null) }
    }

    fun selectProfile(profile: String) {
        editForm { it.copy(profile = profile) }
    }

    fun toggleColumn(slot: String, column: String) {
        editForm { form ->
            val assigned = form.roles[slot].orEmpty()
            val next = if (column in assigned) assigned - column else assigned + column
            form.copy(roles = form.roles + (slot to next))
        }
    }

    private fun editForm(edit: (AnalysisForm) -> AnalysisForm) {
        if (closing || mutable.value.busy) return
        mutable.update { current -> current.form?.let { current.copy(form = edit(it), validation = null) } ?: current }
    }

    fun validate() {
        val form = mutable.value.form ?: return
        if (form.problems().isNotEmpty()) return
        perform {
            val validated = ContractJson.validation(requireNotNull(session).validateRequest(ContractJson.request(form.request())))
            mutable.update { it.copy(validation = validated) }
        }
    }

    fun run() {
        val current = mutable.value
        val form = current.form ?: return
        if (current.busy || form.problems().isNotEmpty() || current.validation?.ok != true ||
            current.validation.issues.any { it.severity == "error" }) return
        perform {
            val runner = RunningAnalysis(requireNotNull(session), form.request())
            active.set(runner)
            try {
                if (closing) runner.cancel()
                val outcome = runner.run { progress -> mutable.update { it.copy(progress = progress.progress.coerceIn(0, 100)) } }
                when (outcome) {
                    is AnalysisOutcome.Success -> mutable.update { it.copy(result = outcome.result, workspace = Workspace.Output) }
                    is AnalysisOutcome.Invalid -> mutable.update { it.copy(validation = outcome.validation) }
                    is AnalysisOutcome.Failed -> mutable.update { it.copy(error = outcome.error?.let(::engineMessage) ?: genericError()) }
                    AnalysisOutcome.Cancelled -> Unit
                }
            } finally {
                active.compareAndSet(runner, null)
            }
        }
    }

    fun cancelRun() {
        if (closing) return
        scope.launch { try { active.get()?.cancel() } catch (e: Exception) { mutable.update { it.copy(error = humanizeEngineError(e, indonesian).message) } } }
    }

    fun dismissError() { mutable.update { it.copy(error = null) } }

    /** The current job is cancelled before the session is closed; both operations stay off Main. */
    fun close() {
        if (closing) return
        closing = true
        scope.launch {
            try {
                try { active.get()?.cancel() } catch (_: Exception) { /* close remains necessary */ }
                withContext(Dispatchers.IO) { lock.withLock { session?.close(); session = null; paging.clear() } }
            } finally { scope.cancel() }
        }
    }

    private fun perform(block: suspend () -> Unit) {
        if (closing || mutable.value.busy) return
        mutable.update { it.copy(busy = true, error = null, progress = null) }
        scope.launch {
            try {
                withContext(Dispatchers.IO) { lock.withLock { block() } }
            } catch (e: CancellationException) { throw e
            } catch (e: Exception) {
                mutable.update { it.copy(connection = if (it.connection == Connection.Loading) Connection.Failed else it.connection, error = humanizeEngineError(e, indonesian).message) }
            } catch (e: LinkageError) {
                mutable.update { it.copy(connection = Connection.Failed, error = genericError()) }
            } finally { mutable.update { it.copy(busy = false, progress = null) } }
        }
    }

    private fun engineMessage(error: EngineError): String =
        safeEngineMessage(if (indonesian) error.messageId else error.messageEn, indonesian)
    private fun genericError() = safeEngineMessage(null, indonesian)
}

enum class Connection { Loading, Missing, Failed, Ready }
enum class Workspace { Data, Analyze, Canvas, Output }
data class WorkspaceState(
    val connection: Connection = Connection.Loading,
    val workspace: Workspace = Workspace.Data,
    val busy: Boolean = false,
    val progress: Int? = null,
    val error: String? = null,
    val samples: List<SampleDataset> = emptyList(),
    val methods: List<Method> = emptyList(),
    val dataset: DatasetInfo? = null,
    val rows: RowsWindow? = null,
    val form: AnalysisForm? = null,
    val validation: ValidationResult? = null,
    val result: AnalysisResult? = null,
)
