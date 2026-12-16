package id.statforge.engine.api

import java.util.concurrent.atomic.AtomicBoolean
import kotlinx.coroutines.CancellationException
import kotlinx.coroutines.Dispatchers
import kotlinx.coroutines.NonCancellable
import kotlinx.coroutines.delay
import kotlinx.coroutines.withContext

sealed interface AnalysisOutcome {
    data class Invalid(val validation: ValidationResult) : AnalysisOutcome
    data class Success(val result: AnalysisResult) : AnalysisOutcome
    data class Failed(val error: EngineError?) : AnalysisOutcome
    data object Cancelled : AnalysisOutcome
}

/** One-shot job runner. Callbacks are invoked on IO; UI clients must switch to Main. */
class RunningAnalysis private constructor(
    private val session: EngineSession,
    private val request: MethodRequest?,
    private val script: ScriptRequest?,
) {
    constructor(session: EngineSession, request: MethodRequest) : this(session, request, null)

    companion object {
        fun script(session: EngineSession, language: String, source: String, datasetId: String?): RunningAnalysis {
            require(language in setOf("stata", "spss", "eviews"))
            require(source.isNotBlank() && source.length <= 100_000)
            return RunningAnalysis(session, null, ScriptRequest(language, source, datasetId))
        }
    }
    private val started = AtomicBoolean(false)
    private val cancelled = AtomicBoolean(false)
    private val jobLock = Any()
    private var activeJob: EngineJob? = null

    /** Mark cancellation immediately, even while the synchronous engine is validating. */
    fun requestCancel() { cancelled.set(true) }

    /** May be called concurrently with polling; no job operation is run on the caller's thread. */
    suspend fun cancel() = withContext(Dispatchers.IO) {
        requestCancel()
        synchronized(jobLock) { activeJob?.cancel() }
    }

    suspend fun run(onProgress: (JobStatus) -> Unit = {}): AnalysisOutcome = withContext(Dispatchers.IO) {
        check(started.compareAndSet(false, true)) { "A RunningAnalysis can only be started once" }
        if (cancelled.get()) return@withContext AnalysisOutcome.Cancelled
        val job = if (request != null) {
            val json = ContractJson.request(request)
            val validation = ContractJson.validation(session.validateRequest(json))
            if (cancelled.get()) return@withContext AnalysisOutcome.Cancelled
            if (!validation.ok || validation.issues.any { it.severity == "error" }) {
                return@withContext AnalysisOutcome.Invalid(validation)
            }
            session.runMethod(json)
        } else {
            val input = requireNotNull(script)
            session.runScript(input.language, input.source, input.datasetId)
        }
        try {
            synchronized(jobLock) {
                activeJob = job
                if (cancelled.get()) job.cancel()
            }
            while (true) {
                val status = ContractJson.job(job.poll())
                onProgress(status)
                when (status.state) {
                    "succeeded" -> return@withContext status.result?.let { AnalysisOutcome.Success(it) }
                        ?: AnalysisOutcome.Failed(null)
                    "failed" -> return@withContext AnalysisOutcome.Failed(status.error)
                    "cancelled" -> return@withContext AnalysisOutcome.Cancelled
                    "queued", "running" -> delay(100)
                    else -> return@withContext AnalysisOutcome.Failed(null)
                }
            }
            @Suppress("UNREACHABLE_CODE") AnalysisOutcome.Failed(null)
        } catch (exception: CancellationException) {
            withContext(NonCancellable) { cancel() }
            throw exception
        } finally {
            synchronized(jobLock) {
                activeJob = null
                job.close()
            }
        }
    }
}

private data class ScriptRequest(val language: String, val source: String, val datasetId: String?)
