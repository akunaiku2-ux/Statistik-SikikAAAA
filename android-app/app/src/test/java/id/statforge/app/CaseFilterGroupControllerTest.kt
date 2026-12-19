package id.statforge.app

import id.statforge.engine.api.CaseFilterCondition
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

class CaseFilterGroupControllerTest {
    @Test fun guardsRevisionAndRejectsUnexpectedScope() = runBlocking {
        val dispatcher = Executors.newSingleThreadExecutor().asCoroutineDispatcher()
        val fake = FakeEngineGateway()
        val source = """{"dataset_id":"d","name":"D","n_rows":0,"n_cols":2,"revision":1,"can_undo":false,"can_redo":false,"filter_active":false,"weight_col":1,"split_cols":[0],"columns":[{"index":0,"name":"group","dtype":"str","measure":"nominal","n_missing":0},{"index":1,"name":"freq","dtype":"i64","measure":"scale","n_missing":0}]}"""
        val rules = listOf(CaseFilterCondition("group", "eq", "A"), CaseFilterCondition("freq", "is_missing", ""))
        var calls = 0
        var bad = false
        val session = object : EngineSession by fake.session {
            override fun loadSampleDataset(sampleId: String) = source
            override fun datasetApply(datasetId: String, opJson: String): String {
                calls++
                assertEquals("""{"op":"filter_group","logic":"and","conditions":[{"column":"group","comparison":"eq","value":"A"},{"column":"freq","comparison":"is_missing"}]}""", opJson)
                var response = source.replace("\"revision\":1", "\"revision\":2").replace("\"filter_active\":false", "\"filter_active\":true")
                if (bad) response = response.replace("\"split_cols\":[0]", "\"split_cols\":[]")
                return response
            }
        }
        val gateway = object : EngineGateway by fake { override fun newSession() = session }
        val controller = WorkspaceController(false, dispatcher) { gateway }
        try {
            withContext(dispatcher) { controller.start() }
            withTimeout(5000) { controller.state.first { it.connection == Connection.Ready && !it.busy } }
            withContext(dispatcher) { controller.loadSample("sample.test") }
            withTimeout(5000) { controller.state.first { it.dataset != null && !it.busy } }
            withContext(dispatcher) { controller.setCaseFilterGroup("d", 0, "and", rules) }
            withTimeout(5000) { controller.state.first { it.error != null && !it.busy } }
            assertEquals(0, calls)
            withContext(dispatcher) { controller.setCaseFilterGroup("d", 1, "and", rules.take(1)) }
            withTimeout(5000) { controller.state.first { it.error != null && !it.busy } }
            assertEquals(0, calls)
            withContext(dispatcher) { controller.setCaseFilterGroup("d", 1, "and", rules) }
            withTimeout(5000) { controller.state.first { it.dataset?.revision == 2L && !it.busy } }
            assertTrue(controller.state.value.dataset!!.filterActive)
            bad = true
            withContext(dispatcher) { controller.loadSample("sample.test") }
            withTimeout(5000) { controller.state.first { it.dataset?.revision == 1L && !it.busy } }
            withContext(dispatcher) { controller.setCaseFilterGroup("d", 1, "and", rules) }
            withTimeout(5000) { controller.state.first { it.dataset == null && !it.busy } }
            assertEquals(2, calls)
            assertNotNull(controller.state.value.notice)
        } finally {
            withContext(dispatcher) { controller.close() }
            withTimeout(5000) { while (!fake.session.closed) delay(10) }
            dispatcher.close()
        }
    }
}
