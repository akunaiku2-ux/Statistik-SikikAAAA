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

class SplitControllerTest {
    @Test fun orderedSplitClearStaleAndBadResponse() = runBlocking {
        val dispatcher = Executors.newSingleThreadExecutor().asCoroutineDispatcher()
        val fake = FakeEngineGateway()
        var revision = 1
        var indices = "[]"
        var calls = 0
        var badResponse = false
        fun metadata() = """{"dataset_id":"d","name":"D","n_rows":0,"n_cols":2,"revision":$revision,"can_undo":true,"can_redo":false,"filter_active":false,"weight_col":1,"split_cols":$indices,"columns":[{"index":0,"name":"region","dtype":"str","measure":"nominal","n_missing":0},{"index":1,"name":"year","dtype":"i64","measure":"scale","n_missing":0}]}"""
        val session = object : EngineSession by fake.session {
            override fun loadSampleDataset(sampleId: String) = metadata()
            override fun datasetApply(datasetId: String, opJson: String): String {
                calls++
                val op = Json.parseToJsonElement(opJson).jsonObject
                assertEquals("\"split\"", op.getValue("op").toString())
                indices = when (op.getValue("columns").toString()) {
                    "[\"year\",\"region\"]" -> "[1,0]"
                    "[]" -> "[]"
                    "[\"region\"]" -> if (badResponse) "[1]" else "[0]"
                    else -> error("Unexpected split request: $opJson")
                }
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
            withContext(dispatcher) { controller.setSplit("d", 1, listOf("region", "region")) }
            withTimeout(5000) { controller.state.first { it.error != null && !it.busy } }
            assertEquals(0, calls)
            withContext(dispatcher) { controller.setSplit("d", 1, listOf("year", "region")) }
            withTimeout(5000) { controller.state.first { it.dataset?.revision == 2L && !it.busy } }
            assertEquals("[1, 0]", controller.state.value.dataset?.splitColumns.toString())
            withContext(dispatcher) { controller.setSplit("d", 1, emptyList()) }
            withTimeout(5000) { controller.state.first { it.error != null && !it.busy } }
            assertEquals(1, calls)
            withContext(dispatcher) { controller.setSplit("d", 2, emptyList()) }
            withTimeout(5000) { controller.state.first { it.dataset?.revision == 3L && !it.busy } }
            assertTrue(controller.state.value.dataset!!.splitColumns.isEmpty())
            badResponse = true
            withContext(dispatcher) { controller.setSplit("d", 3, listOf("region")) }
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
