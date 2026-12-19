package id.statforge.app

import id.statforge.engine.api.EngineGateway
import id.statforge.engine.api.EngineSession
import kotlinx.coroutines.asCoroutineDispatcher
import kotlinx.coroutines.delay
import kotlinx.coroutines.flow.first
import kotlinx.coroutines.runBlocking
import kotlinx.coroutines.withContext
import kotlinx.coroutines.withTimeout
import kotlinx.serialization.json.Json
import kotlinx.serialization.json.jsonObject
import org.junit.Assert.*
import org.junit.Test
import java.util.concurrent.Executors

class CaseFilterControllerTest {
    @Test fun applyClearRejectStaleAndUntrustworthyResponse() = runBlocking {
        val dispatcher = Executors.newSingleThreadExecutor().asCoroutineDispatcher()
        val fake = FakeEngineGateway()
        var revision = 1
        var active = false
        var bad = false
        val requests = mutableListOf<String>()
        fun metadata() = """{"dataset_id":"d","name":"D","n_rows":0,"n_cols":1,"revision":$revision,"can_undo":true,"can_redo":false,"filter_active":$active,"weight_col":0,"split_cols":[0],"columns":[{"index":0,"name":"score","dtype":"i64","measure":"scale","n_missing":0}]}"""
        val session = object : EngineSession by fake.session {
            override fun loadSampleDataset(sampleId: String) = metadata()
            override fun datasetApply(datasetId: String, opJson: String): String {
                requests.add(opJson)
                val op = Json.parseToJsonElement(opJson).jsonObject
                assertEquals("\"filter\"", op.getValue("op").toString())
                active = if (op.containsKey("clear")) false else !bad
                revision++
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
            withContext(dispatcher) { controller.setCaseFilter("d", 1, "score", "gt", "1.2") }
            withTimeout(5000) { controller.state.first { it.error != null && !it.busy } }
            assertEquals(0, requests.size)
            withContext(dispatcher) { controller.setCaseFilter("d", 1, "score", "gt", "4") }
            withTimeout(5000) { controller.state.first { it.dataset?.revision == 2L && !it.busy } }
            assertEquals("""{"op":"filter","column":"score","comparison":"gt","value":4}""", requests.single())
            assertTrue(controller.state.value.dataset!!.filterActive)
            withContext(dispatcher) { controller.setCaseFilter("d", 1, null, "", "") }
            withTimeout(5000) { controller.state.first { it.error != null && !it.busy } }
            assertEquals(1, requests.size)
            withContext(dispatcher) { controller.setCaseFilter("d", 2, null, "", "") }
            withTimeout(5000) { controller.state.first { it.dataset?.revision == 3L && !it.busy } }
            assertEquals("""{"op":"filter","clear":true}""", requests.last())
            assertFalse(controller.state.value.dataset!!.filterActive)
            bad = true
            withContext(dispatcher) { controller.setCaseFilter("d", 3, "score", "is_missing", "") }
            withTimeout(5000) { controller.state.first { it.dataset == null && !it.busy } }
            assertNotNull(controller.state.value.notice)
        } finally {
            withContext(dispatcher) { controller.close() }
            withTimeout(5000) { while (!fake.session.closed) delay(10) }
            dispatcher.close()
        }
    }
}
