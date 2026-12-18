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

class SortScopeControllerTest {
    @Test fun unexpectedAnalysisScopeInvalidatesSortedDataset() = runBlocking {
        val dispatcher = Executors.newSingleThreadExecutor().asCoroutineDispatcher()
        val fake = FakeEngineGateway()
        var calls = 0
        var bad = 0
        val dataset = """{"dataset_id":"d","name":"D","n_rows":0,"n_cols":2,"revision":1,"can_undo":false,"can_redo":false,"filter_active":false,"weight_col":1,"split_cols":[0],"columns":[{"index":0,"name":"group","dtype":"str","measure":"nominal","n_missing":0},{"index":1,"name":"freq","dtype":"i64","measure":"scale","n_missing":0}]}"""
        val session = object : EngineSession by fake.session {
            override fun loadSampleDataset(sampleId: String) = dataset
            override fun datasetApply(datasetId: String, opJson: String): String {
                calls++
                assertEquals("""{"op":"sort","column":"group","direction":"asc"}""", opJson)
                var reply = dataset.replace("\"revision\":1", "\"revision\":2")
                reply = when (bad) {
                    0 -> reply.replace("\"filter_active\":false", "\"filter_active\":true")
                    1 -> reply.replace("\"weight_col\":1", "\"weight_col\":null")
                    else -> reply.replace("\"split_cols\":[0]", "\"split_cols\":[]")
                }
                return reply
            }
        }
        val gateway = object : EngineGateway by fake { override fun newSession() = session }
        val controller = WorkspaceController(false, dispatcher) { gateway }
        try {
            withContext(dispatcher) { controller.start() }
            withTimeout(5000) { controller.state.first { it.connection == Connection.Ready && !it.busy } }
            repeat(3) { index ->
                bad = index
                withContext(dispatcher) { controller.loadSample("sample.test") }
                withTimeout(5000) { controller.state.first { it.dataset?.revision == 1L && !it.busy } }
                withContext(dispatcher) { controller.sortRows("d", 1, "group", "asc") }
                withTimeout(5000) { controller.state.first { it.dataset == null && !it.busy } }
                assertNotNull(controller.state.value.notice)
            }
            assertEquals(3, calls)
        } finally {
            withContext(dispatcher) { controller.close() }
            withTimeout(5000) { while (!fake.session.closed) delay(10) }
            dispatcher.close()
        }
    }
}
