package id.statforge.app

import id.statforge.engine.api.EngineGateway
import id.statforge.engine.api.EngineSession
import id.statforge.engine.api.RecodeRuleInput
import kotlinx.coroutines.asCoroutineDispatcher
import kotlinx.coroutines.delay
import kotlinx.coroutines.flow.first
import kotlinx.coroutines.runBlocking
import kotlinx.coroutines.withContext
import kotlinx.coroutines.withTimeout
import org.junit.Assert.*
import org.junit.Test
import java.util.concurrent.Executors

class RecodeControllerTest {
    @Test fun staleAndMalformedRecodeResponsesAreGuarded() = runBlocking {
        val dispatcher = Executors.newSingleThreadExecutor().asCoroutineDispatcher()
        val fake = FakeEngineGateway()
        var calls = 0
        var revision = 1
        var added = false
        var bad = false
        val rules = listOf(RecodeRuleInput("A", "1", false), RecodeRuleInput("B", "", true))
        fun metadata(): String {
            val extra = if (added) "," + """{"index":1,"name":"coded","dtype":"${if (bad) "str" else "i64"}","measure":"scale","n_missing":0}""" else ""
            return """{"dataset_id":"d","name":"D","n_rows":0,"n_cols":${if (added) 2 else 1},"revision":$revision,"can_undo":true,"can_redo":false,"filter_active":true,"weight_col":null,"split_cols":[0],"columns":[{"index":0,"name":"group","dtype":"str","measure":"nominal","n_missing":0}$extra]}"""
        }
        val session = object : EngineSession by fake.session {
            override fun loadSampleDataset(sampleId: String) = metadata()
            override fun datasetApply(datasetId: String, opJson: String): String {
                calls++
                assertEquals("""{"op":"recode","column":"group","new_column":"coded","target_type":"i64","rules":[{"from":"A","to":1},{"from":"B","to":null}],"otherwise":"missing"}""", opJson)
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
            withContext(dispatcher) { controller.recodeColumn("d", 0, "group", "coded", "i64", rules, "missing") }
            withTimeout(5000) { controller.state.first { it.error != null && !it.busy } }
            assertEquals(0, calls)
            withContext(dispatcher) { controller.recodeColumn("d", 1, "group", "coded", "i64", rules, "missing") }
            withTimeout(5000) { controller.state.first { it.dataset?.revision == 2L && !it.busy } }
            assertEquals("coded", controller.state.value.dataset!!.columns.last().name)
            assertTrue(controller.state.value.dataset!!.filterActive)
            revision = 1; added = false; bad = true
            withContext(dispatcher) { controller.loadSample("sample.test") }
            withTimeout(5000) { controller.state.first { it.dataset?.revision == 1L && !it.busy } }
            withContext(dispatcher) { controller.recodeColumn("d", 1, "group", "coded", "i64", rules, "missing") }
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
