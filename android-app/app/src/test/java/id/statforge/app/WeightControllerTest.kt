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
import kotlinx.serialization.json.jsonPrimitive
import org.junit.Assert.*
import org.junit.Test
import java.util.concurrent.Executors

class WeightControllerTest {
    @Test fun weightChangesAndStaleRequestsAreGuarded() = runBlocking {
        val dispatcher = Executors.newSingleThreadExecutor().asCoroutineDispatcher()
        val fake = FakeEngineGateway()
        var revision = 1
        var weight: Int? = null
        val operations = mutableListOf<String>()
        fun metadata(): String = """{"dataset_id":"d","name":"D","n_rows":0,"n_cols":2,"revision":$revision,"can_undo":true,"can_redo":false,"filter_active":false,"weight_col":${weight ?: "null"},"split_cols":[0],"columns":[{"index":0,"name":"group","dtype":"str","measure":"nominal","n_missing":0},{"index":1,"name":"freq","dtype":"i64","measure":"scale","n_missing":0}]}"""
        val session = object : EngineSession by fake.session {
            override fun loadSampleDataset(sampleId: String) = metadata()
            override fun datasetApply(datasetId: String, opJson: String): String {
                operations.add(opJson)
                val op = Json.parseToJsonElement(opJson).jsonObject
                assertEquals("weight", op.getValue("op").jsonPrimitive.content)
                val requested = op.getValue("column").jsonPrimitive.content
                assertTrue(requested == "freq" || requested == "null")
                weight = if (requested == "null") null else 1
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
            withTimeout(5000) { controller.state.first { it.dataset?.revision == 1L && !it.busy } }
            withContext(dispatcher) { controller.setWeight("d", 1, "freq") }
            withTimeout(5000) { controller.state.first { it.dataset?.revision == 2L && !it.busy } }
            assertEquals("1", controller.state.value.dataset?.weightColumn?.jsonPrimitive?.content)
            withContext(dispatcher) { controller.setWeight("d", 1, null) }
            withTimeout(5000) { controller.state.first { it.error != null && !it.busy } }
            assertEquals(1, operations.size)
            withContext(dispatcher) { controller.setWeight("d", 2, null) }
            withTimeout(5000) { controller.state.first { it.dataset?.revision == 3L && !it.busy } }
            assertEquals(2, operations.size)
            assertNull(controller.state.value.dataset?.weightColumn)
        } finally {
            withContext(dispatcher) { controller.close() }
            withTimeout(5000) { while (!fake.session.closed) delay(10) }
            dispatcher.close()
        }
    }

    @Test fun invalidColumnIsNotSentAndBadResponseInvalidatesDataset() = runBlocking {
        val dispatcher = Executors.newSingleThreadExecutor().asCoroutineDispatcher()
        val fake = FakeEngineGateway()
        var calls = 0
        val dataset = """{"dataset_id":"d","name":"D","n_rows":0,"n_cols":2,"revision":1,"can_undo":false,"can_redo":false,"filter_active":false,"weight_col":null,"split_cols":[],"columns":[{"index":0,"name":"text","dtype":"str","measure":"nominal","n_missing":0},{"index":1,"name":"freq","dtype":"i64","measure":"scale","n_missing":0}]}"""
        val session = object : EngineSession by fake.session {
            override fun loadSampleDataset(sampleId: String) = dataset
            override fun datasetApply(datasetId: String, opJson: String): String {
                calls++
                // A response that claims the wrong weight must never become UI state.
                return dataset.replace("\"revision\":1", "\"revision\":2").replace("\"weight_col\":null", "\"weight_col\":0")
            }
        }
        val gateway = object : EngineGateway by fake { override fun newSession() = session }
        val controller = WorkspaceController(false, dispatcher) { gateway }
        try {
            withContext(dispatcher) { controller.start() }
            withTimeout(5000) { controller.state.first { it.connection == Connection.Ready && !it.busy } }
            withContext(dispatcher) { controller.loadSample("sample.test") }
            withTimeout(5000) { controller.state.first { it.dataset != null && !it.busy } }
            withContext(dispatcher) { controller.setWeight("d", 1, "text") }
            withTimeout(5000) { controller.state.first { it.error != null && !it.busy } }
            assertEquals(0, calls)
            assertNotNull(controller.state.value.dataset)
            withContext(dispatcher) { controller.setWeight("d", 1, "freq") }
            withTimeout(5000) { controller.state.first { it.dataset == null && !it.busy } }
            assertEquals(1, calls)
            assertEquals("The dataset state is uncertain; reopen the dataset.", controller.state.value.notice)
        } finally {
            withContext(dispatcher) { controller.close() }
            withTimeout(5000) { while (!fake.session.closed) delay(10) }
            dispatcher.close()
        }
    }
}
