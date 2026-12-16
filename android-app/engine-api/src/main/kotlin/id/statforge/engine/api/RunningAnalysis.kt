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
class RunningAnalysis(private val session: EngineSession, private val request: MethodRequest) {
    private val started = AtomicBoolean(false)
    private val cancelled = AtomicBoolean(false)
    private val jobLock = Any()
    private var activeJob: EngineJob? = null

    /** May be called concurrently with polling; no job operation is run on the caller's thread. */
    suspend fun cancel() = withContext(Dispatchers.IO) {
        cancelled.set(true)
        synchronized(jobLock) { activeJob?.cancel() }
    }

    suspend fun run(onProgress: (JobStatus) -> Unit = {}): AnalysisOutcome = withContext(Dispatchers.IO) {
        check(started.compareAndSet(false, true)) { "A RunningAnalysis can only be started once" }
        if (cancelled.get()) return@withContext AnalysisOutcome.Cancelled
        val json = ContractJson.request(request)
        val validation = ContractJson.validation(session.validateRequest(json))
        if (cancelled.get()) return@withContext AnalysisOutcome.Cancelled
        if (!validation.ok || validation.issues.any { it.severity == "error" }) {
            return@withContext AnalysisOutcome.Invalid(validation)
        }
        val job = session.runMethod(json)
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
