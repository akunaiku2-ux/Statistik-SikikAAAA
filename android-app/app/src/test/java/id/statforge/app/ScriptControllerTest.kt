package id.statforge.app

import id.statforge.engine.api.EngineGateway
import id.statforge.engine.api.EngineJob
import id.statforge.engine.api.EngineSession
import java.util.concurrent.Executors
import kotlinx.coroutines.asCoroutineDispatcher
import kotlinx.coroutines.delay
import kotlinx.coroutines.flow.first
import kotlinx.coroutines.runBlocking
import kotlinx.coroutines.withContext
import kotlinx.coroutines.withTimeout
import org.junit.Assert.*
import org.junit.Test

class ScriptControllerTest {
    @Test fun scriptUsesCatalogAndInvalidatesPotentiallyStaleData() = runBlocking {
        val dispatcher = Executors.newSingleThreadExecutor().asCoroutineDispatcher()
        val fake = FakeEngineGateway()
        var input: Triple<String, String, String?>? = null
        val session = object : EngineSession by fake.session {
            override fun runScript(language: String, source: String, datasetId: String?): EngineJob {
                input = Triple(language, source, datasetId)
                return FakeJob()
            }
        }
        val gateway = object : EngineGateway by fake {
            override fun newSession() = session
            override fun listMethods() = fake.listMethods().replace("general.example.summary", "script.run.stata")
        }
        val controller = WorkspaceController(indonesian = false, dispatcher = dispatcher) { gateway }
        try {
            withContext(dispatcher) { controller.start() }
            withTimeout(5000) { controller.state.first { it.connection == Connection.Ready && !it.busy } }
            withContext(dispatcher) { controller.loadSample("sample.test") }
            withTimeout(5000) { controller.state.first { it.dataset != null && !it.busy } }
            withContext(dispatcher) { controller.runScript("spss", "DISPLAY DICTIONARY.") }
            assertNull(input)
            withContext(dispatcher) { controller.runScript("stata", "describe \uD800") }
            assertNull(input)
            assertNotNull(controller.state.value.dataset)
            withContext(dispatcher) { controller.runScript("stata", "describe") }
            val output = withTimeout(5000) { controller.state.first { it.result != null && !it.busy } }
            assertEquals(Triple("stata", "describe", "test-dataset"), input)
            assertNull(output.dataset)
            assertNull(output.rows)
            assertNull(output.form)
            assertNotNull(output.notice)
            assertEquals(Workspace.Output, output.workspace)
            assertEquals(1L, output.completedRuns)
        } finally {
            withContext(dispatcher) { controller.close() }
            withTimeout(5000) { while (!fake.session.closed) delay(10) }
            dispatcher.close()
        }
    }
    @Test fun failedScriptStillInvalidatesDataset() = runBlocking {
        val dispatcher = Executors.newSingleThreadExecutor().asCoroutineDispatcher()
        val fake = FakeEngineGateway()
        val session = object : EngineSession by fake.session {
            override fun runScript(language: String, source: String, datasetId: String?): EngineJob {
                throw IllegalStateException("private diagnostic")
            }
        }
        val gateway = object : EngineGateway by fake {
            override fun newSession() = session
            override fun listMethods() = fake.listMethods().replace("general.example.summary", "script.run.stata")
        }
        val controller = WorkspaceController(indonesian = false, dispatcher = dispatcher) { gateway }
        try {
            withContext(dispatcher) { controller.start() }
            withTimeout(5000) { controller.state.first { it.connection == Connection.Ready && !it.busy } }
            withContext(dispatcher) { controller.loadSample("sample.test") }
            withTimeout(5000) { controller.state.first { it.dataset != null && !it.busy } }
            withContext(dispatcher) { controller.runScript("stata", "describe") }
            val failed = withTimeout(5000) { controller.state.first { it.error != null && !it.busy } }
            assertNull(failed.dataset)
            assertNull(failed.rows)
            assertNotNull(failed.notice)
            assertFalse(failed.error!!.contains("private diagnostic"))
            assertEquals(0L, failed.completedRuns)
        } finally {
            withContext(dispatcher) { controller.close() }
            withTimeout(5000) { while (!fake.session.closed) delay(10) }
            dispatcher.close()
        }
    }

    @Test fun updatesLanguageForErrorsAfterRecreation() = runBlocking {
        val dispatcher = Executors.newSingleThreadExecutor().asCoroutineDispatcher()
        val controller = WorkspaceController(indonesian = false, dispatcher = dispatcher) { error("private diagnostic") }
        try {
            withContext(dispatcher) { controller.updateLanguage(true); controller.start() }
            val failed = withTimeout(5000) { controller.state.first { it.error != null && !it.busy } }
            assertEquals("Operasi tidak dapat diselesaikan. Silakan coba lagi.", failed.error)
        } finally {
            withContext(dispatcher) { controller.close() }
            dispatcher.close()
        }
    }

    @Test fun displaysLocalizedActionLabelsWithoutPayloadOrTechnicalData() = runBlocking {
        val dispatcher = Executors.newSingleThreadExecutor().asCoroutineDispatcher()
        val fake = FakeEngineGateway()
        val session = object : EngineSession by fake.session {
            override fun loadSampleDataset(sampleId: String): String = throw id.statforge.engine.api.EngineException(
                """{"code":"E_SAMPLE","message_id":"Gagal memuat","message_en":"Could not load","technical":"private diagnostic","suggested_actions":[{"action_id":"retry","label_id":"Coba lagi","label_en":"Try again","payload":{"secret":"do not display"}}]}"""
            )
        }
        val gateway = object : EngineGateway by fake {
            override fun newSession() = session
        }
        val controller = WorkspaceController(indonesian = true, dispatcher = dispatcher) { gateway }
        try {
            withContext(dispatcher) { controller.start() }
            withTimeout(5000) { controller.state.first { it.connection == Connection.Ready && !it.busy } }
            withContext(dispatcher) { controller.loadSample("sample.test") }
            val failed = withTimeout(5000) { controller.state.first { it.error != null && !it.busy } }
            assertEquals("Gagal memuat", failed.error)
            assertEquals(listOf("Coba lagi"), failed.errorActions)
            assertFalse(failed.toString().contains("private diagnostic"))
            assertFalse(failed.toString().contains("do not display"))
            withContext(dispatcher) { controller.dismissError() }
            assertTrue(controller.state.value.errorActions.isEmpty())
        } finally {
            withContext(dispatcher) { controller.close() }
            withTimeout(5000) { while (!fake.session.closed) delay(10) }
            dispatcher.close()
        }
    }

}
