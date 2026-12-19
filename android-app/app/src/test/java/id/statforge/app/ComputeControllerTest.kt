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

class ComputeControllerTest {
    @Test fun staleInputsAndMalformedResponsesNeverKeepMisleadingState() = runBlocking {
        val dispatcher = Executors.newSingleThreadExecutor().asCoroutineDispatcher()
        val fake = FakeEngineGateway()
        var calls = 0
        var revision = 1
        var added = false
        var bad = false
        fun metadata(): String {
            val extra = if (added) "," + """{"index":1,"name":"new","dtype":"${if (bad) "i64" else "f64"}","measure":"scale","n_missing":0}""" else ""
            return """{"dataset_id":"d","name":"D","n_rows":0,"n_cols":${if (added) 2 else 1},"revision":$revision,"can_undo":true,"can_redo":false,"filter_active":true,"weight_col":0,"split_cols":[0],"columns":[{"index":0,"name":"x","dtype":"f64","measure":"scale","n_missing":0}$extra]}"""
        }
        val session = object : EngineSession by fake.session {
            override fun loadSampleDataset(sampleId: String) = metadata()
            override fun datasetApply(datasetId: String, opJson: String): String {
                calls++
                assertEquals("""{"op":"compute","new_column":"new","expression":"lag(x)"}""", opJson)
                revision++
                added = true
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
            withContext(dispatcher) { controller.computeColumn("d", 0, "new", "lag(x)") }
            withTimeout(5000) { controller.state.first { it.error != null && !it.busy } }
            assertEquals(0, calls)
            withContext(dispatcher) { controller.computeColumn("d", 1, "x", "lag(x)") }
            withTimeout(5000) { controller.state.first { it.error != null && !it.busy } }
            assertEquals(0, calls)
            withContext(dispatcher) { controller.computeColumn("d", 1, "new", "lag(x)") }
            withTimeout(5000) { controller.state.first { it.dataset?.revision == 2L && !it.busy } }
            assertEquals("new", controller.state.value.dataset!!.columns.last().name)
            assertTrue(controller.state.value.dataset!!.filterActive)
            // Fresh fixture, followed by a response that reports the wrong output type.
            revision = 1; added = false; bad = true
            withContext(dispatcher) { controller.loadSample("sample.test") }
            withTimeout(5000) { controller.state.first { it.dataset?.revision == 1L && !it.busy } }
            withContext(dispatcher) { controller.computeColumn("d", 1, "new", "lag(x)") }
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
