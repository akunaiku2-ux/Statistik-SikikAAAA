package id.statforge.app

import id.statforge.engine.api.ContractJson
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

class CaseFilterColumnGuardTest {
    @Test fun refusesUnsupportedTypesBeforeMutation() = runBlocking {
        val dispatcher = Executors.newSingleThreadExecutor().asCoroutineDispatcher()
        val fake = FakeEngineGateway()
        var calls = 0
        var source = ""
        val session = object : EngineSession by fake.session {
            override fun loadSampleDataset(sampleId: String) = source
            override fun datasetApply(datasetId: String, opJson: String): String { calls++; return source }
        }
        val gateway = object : EngineGateway by fake { override fun newSession() = session }
        val controller = WorkspaceController(false, dispatcher) { gateway }
        try {
            withContext(dispatcher) { controller.start() }
            withTimeout(5000) { controller.state.first { it.connection == Connection.Ready && !it.busy } }
            val columns = listOf(
                """{"index":0,"name":"x","dtype":"unknown","measure":"scale","n_missing":0},{"index":1,"name":"other","dtype":"i64","measure":"scale","n_missing":0}"""
            )
            for (cols in columns) {
                source = """{"dataset_id":"d","name":"D","n_rows":0,"n_cols":2,"revision":1,"can_undo":false,"can_redo":false,"filter_active":false,"split_cols":[],"columns":[$cols]}"""
                withContext(dispatcher) { controller.loadSample("sample.test") }
                withTimeout(5000) { controller.state.first { it.dataset != null && !it.busy } }
                withContext(dispatcher) { controller.setCaseFilter("d", 1, "x", "is_missing", "") }
                withTimeout(5000) { controller.state.first { it.error != null && !it.busy } }
                assertEquals(0, calls)
            }
        } finally {
            withContext(dispatcher) { controller.close() }
            withTimeout(5000) { while (!fake.session.closed) delay(10) }
            dispatcher.close()
        }
    }
    @Test fun parserRejectsAmbiguousAndNegativeColumnIndices() {
        fun info(secondIndex: Int, firstIndex: Int = 0) = """{"dataset_id":"d","name":"D","n_rows":0,"n_cols":2,"revision":1,"can_undo":false,"can_redo":false,"filter_active":false,"split_cols":[],"columns":[{"index":$firstIndex,"name":"x","dtype":"i64","measure":"scale","n_missing":0},{"index":$secondIndex,"name":"other","dtype":"i64","measure":"scale","n_missing":0}]}"""
        assertTrue(runCatching { ContractJson.dataset(info(0)) }.isFailure)
        assertTrue(runCatching { ContractJson.dataset(info(1, -1)) }.isFailure)
        assertTrue(runCatching { ContractJson.dataset(info(1)) }.isSuccess)
    }

}
