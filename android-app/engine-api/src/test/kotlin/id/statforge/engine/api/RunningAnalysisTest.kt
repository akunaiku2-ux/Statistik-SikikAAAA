package id.statforge.engine.api

import kotlinx.coroutines.async
import kotlinx.coroutines.CompletableDeferred
import kotlinx.coroutines.withTimeout
import kotlinx.coroutines.runBlocking
import org.junit.Assert.*
import org.junit.Test
import java.util.concurrent.atomic.AtomicBoolean

class RunningAnalysisTest {
    private val request = MethodRequest(methodId = "general.example.test", datasetId = "d1", profile = "neutral", roles = emptyMap(), options = emptyMap(), seed = 1uL)
    private val result = """{"contract":"1.0","method_id":"general.example.test","profile":"neutral","seed":1,"engine_version":"1","options_effective":{},"warnings":[],"blocks":[],"references":[]}"""

    private class TestJob(private val terminal: String) : EngineJob {
        val closed = AtomicBoolean(false)
        val cancelled = AtomicBoolean(false)
        override fun poll(): String = if (cancelled.get()) """{"state":"cancelled","progress":0,"stage":"stop"}""" else terminal
        override fun cancel() { cancelled.set(true) }
        override fun close() { closed.set(true) }
    }

    private class TestSession(val testJob: TestJob, val validation: String = """{"ok":true,"issues":[]}""") : EngineSession {
        var runs = 0
        var scriptInput: Triple<String, String, String?>? = null
        override fun validateRequest(requestJson: String) = validation
        override fun runMethod(requestJson: String): EngineJob { runs++; return testJob }
        override fun close() = Unit
        override fun datasetOpen(path: String, format: String, optionsJson: String): String = error("not used")
        override fun loadSampleDataset(sampleId: String): String = error("not used")
        override fun datasetRows(datasetId: String, offset: Long, limit: Int, cols: IntArray): String = error("not used")
        override fun datasetColumnProfile(datasetId: String, col: Int): String = error("not used")
        override fun datasetApply(datasetId: String, opJson: String): String = error("not used")
        override fun datasetUndo(datasetId: String): String = error("not used")
        override fun datasetRedo(datasetId: String): String = error("not used")
        override fun datasetSave(datasetId: String, path: String, format: String): String = error("not used")
        override fun runScript(language: String, source: String, datasetId: String?): EngineJob {
            scriptInput = Triple(language, source, datasetId)
            return testJob
        }
        override fun modelImport(path: String, format: String): String = error("not used")
        override fun projectSave(path: String, projectJson: String): String = error("not used")
        override fun projectOpen(path: String): String = error("not used")
        override fun exportTable(tableJson: String, format: String): String = error("not used")
    }

    @Test fun validatesBeforeRunningAndClosesSuccessfulJob() = runBlocking {
        val job = TestJob("""{"state":"succeeded","progress":100,"stage":"done","result":$result}""")
        val session = TestSession(job)
        val outcome = RunningAnalysis(session, request).run()
        assertTrue(outcome is AnalysisOutcome.Success)
        assertEquals(1, session.runs)
        assertTrue(job.closed.get())
    }

    @Test fun validationErrorsNeverStartJob() = runBlocking {
        val job = TestJob("unused")
        val session = TestSession(job, """{"ok":false,"issues":[]}""")
        assertTrue(RunningAnalysis(session, request).run() is AnalysisOutcome.Invalid)
        assertEquals(0, session.runs)
        assertFalse(job.closed.get())
    }

    @Test fun cancellationIsSentAndJobClosed() = runBlocking {
        val job = TestJob("""{"state":"running","progress":10,"stage":"work"}""")
        val runner = RunningAnalysis(TestSession(job), request)
        val firstPoll = CompletableDeferred<Unit>()
        val running = async { runner.run { firstPoll.complete(Unit) } }
        withTimeout(5000) { firstPoll.await() }
        runner.cancel()
        assertTrue(running.await() is AnalysisOutcome.Cancelled)
        assertTrue(job.cancelled.get())
        assertTrue(job.closed.get())
    }
    @Test fun scriptRunsWithoutMethodValidationAndClosesJob() = runBlocking {
        val job = TestJob("""{"state":"succeeded","progress":100,"stage":"done","result":$result}""")
        val session = TestSession(job, """{"ok":false,"issues":[]}""")
        val outcome = RunningAnalysis.script(session, "stata", "describe", "d1").run()
        assertTrue(outcome is AnalysisOutcome.Success)
        assertEquals(Triple("stata", "describe", "d1"), session.scriptInput)
        assertEquals(0, session.runs)
        assertTrue(job.closed.get())
    }

    @Test fun rejectsUnsupportedOrEmptyScript() {
        val session = TestSession(TestJob("unused"))
        assertThrows(IllegalArgumentException::class.java) { RunningAnalysis.script(session, "other", "x", null) }
        assertThrows(IllegalArgumentException::class.java) { RunningAnalysis.script(session, "spss", " ", null) }
        assertThrows(IllegalArgumentException::class.java) { RunningAnalysis.script(session, "stata", "x".repeat(100_001), null) }
    }

}
