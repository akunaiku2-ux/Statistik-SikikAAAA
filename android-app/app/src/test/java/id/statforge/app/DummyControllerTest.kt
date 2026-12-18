package id.statforge.app

import id.statforge.engine.api.EngineGateway
import id.statforge.engine.api.EngineSession
import kotlinx.coroutines.asCoroutineDispatcher
import kotlinx.coroutines.delay
import kotlinx.coroutines.flow.first
import kotlinx.coroutines.runBlocking
import kotlinx.coroutines.withContext
import kotlinx.coroutines.withTimeout
import org.junit.Assert.*
import org.junit.Test
import java.util.concurrent.Executors

class DummyControllerTest {
    @Test fun checksRevisionAndInvalidatesUntrustedMutationResult() = runBlocking {
        val dispatcher = Executors.newSingleThreadExecutor().asCoroutineDispatcher()
        val fake = FakeEngineGateway()
        var calls = 0
        var revision = 1
        var added = false
        var bad = false
        var badName = false
        fun metadata(): String {
            val newColumns = if (added) "," + """{"index":1,"name":"${if (badName) "g_level_1" else "g_level_2"}","dtype":"${if (bad) "str" else "bool"}","measure":"nominal","n_missing":0},{"index":2,"name":"g_missing","dtype":"bool","measure":"nominal","n_missing":0}""" else ""
            return """{"dataset_id":"d","name":"D","n_rows":0,"n_cols":${if (added) 3 else 1},"revision":$revision,"can_undo":true,"can_redo":false,"filter_active":true,"weight_col":null,"split_cols":[0],"columns":[{"index":0,"name":"group","dtype":"str","measure":"nominal","n_missing":0}$newColumns]}"""
        }
        val session = object : EngineSession by fake.session {
            override fun loadSampleDataset(sampleId: String) = metadata()
            override fun datasetApply(datasetId: String, opJson: String): String {
                calls++
                assertEquals("""{"op":"make_dummies","column":"group","prefix":"g","drop_first":true,"include_missing":true}""", opJson)
                revision++; added = true
                return metadata()
            }
        }
        val gateway = object : EngineGateway by fake { override fun newSession() = session }
        val controller = WorkspaceController(false, dispatcher) { gateway }
        try {
            withContext(dispatcher) { controller.start() }
            withTimeout(5000) { controller.state.first { it.connection == Connection.Ready && !it.busy } }
            withContext(dispatcher) { controller.loadSample("sample.test") }
            withTimeout(5000) { controller.state.first { it.dataset != null && !it.busy } }
            withContext(dispatcher) { controller.makeDummyColumns("d", 0, "group", "g", true, true) }
            withTimeout(5000) { controller.state.first { it.error != null && !it.busy } }
            assertEquals(0, calls)
            withContext(dispatcher) { controller.makeDummyColumns("d", 1, "group", "g", true, true) }
            withTimeout(5000) { controller.state.first { it.dataset?.revision == 2L && !it.busy } }
            assertEquals(listOf("group", "g_level_2", "g_missing"), controller.state.value.dataset!!.columns.map { it.name })
            revision = 1; added = false; bad = true
            withContext(dispatcher) { controller.loadSample("sample.test") }
            withTimeout(5000) { controller.state.first { it.dataset?.revision == 1L && !it.busy } }
            withContext(dispatcher) { controller.makeDummyColumns("d", 1, "group", "g", true, true) }
            withTimeout(5000) { controller.state.first { it.dataset == null && !it.busy } }
            assertEquals(2, calls)
            assertNotNull(controller.state.value.notice)
            revision = 1; added = false; bad = false; badName = true
            withContext(dispatcher) { controller.loadSample("sample.test") }
            withTimeout(5000) { controller.state.first { it.dataset?.revision == 1L && !it.busy } }
            withContext(dispatcher) { controller.makeDummyColumns("d", 1, "group", "g", true, true) }
            withTimeout(5000) { controller.state.first { it.dataset == null && !it.busy } }
            assertEquals(3, calls)
            assertNotNull(controller.state.value.notice)
        } finally {
            withContext(dispatcher) { controller.close() }
            withTimeout(5000) { while (!fake.session.closed) delay(10) }
            dispatcher.close()
        }
    }
}
