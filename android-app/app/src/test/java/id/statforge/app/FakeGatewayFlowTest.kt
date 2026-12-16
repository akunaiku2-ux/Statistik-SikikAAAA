package id.statforge.app

import java.util.concurrent.Executors
import kotlinx.coroutines.asCoroutineDispatcher
import kotlinx.coroutines.delay
import kotlinx.coroutines.flow.first
import kotlinx.coroutines.runBlocking
import kotlinx.coroutines.withContext
import kotlinx.coroutines.withTimeout
import org.junit.Assert.*
import org.junit.Test

class FakeGatewayFlowTest {
    @Test fun sampleMethodValidationAndResult() = runBlocking {
        val dispatcher = Executors.newSingleThreadExecutor().asCoroutineDispatcher()
        val gateway = FakeEngineGateway()
        val controller = WorkspaceController(indonesian = true, dispatcher = dispatcher) { gateway }
        try {
            withContext(dispatcher) { controller.start() }
            withTimeout(5000) { controller.state.first { it.connection == Connection.Ready && !it.busy } }
            withContext(dispatcher) { controller.loadSample("sample.test") }
            val ready = withTimeout(5000) { controller.state.first { it.dataset != null && !it.busy } }
            withContext(dispatcher) { controller.inspectColumn(0) }
            val inspected = withTimeout(5000) { controller.state.first { it.inspectedColumn != null && !it.busy } }
            assertEquals(2L, inspected.inspectedColumn?.profile?.uniqueCount)
            withContext(dispatcher) {
                controller.closeInspector()
                controller.chooseMethod(ready.methods.single())
                controller.toggleColumn("variables", "score")
                controller.validate()
            }
            withTimeout(5000) { controller.state.first { it.validation?.ok == true && !it.busy } }
            withContext(dispatcher) { controller.run() }
            val output = withTimeout(5000) { controller.state.first { it.result != null && !it.busy } }
            assertEquals(Workspace.Output, output.workspace)
            assertEquals("general.example.summary", output.result?.methodId)
            assertEquals(1, gateway.session.runCount)
        } finally {
            withContext(dispatcher) { controller.close() }
            withTimeout(5000) { while (!gateway.session.closed) delay(10) }
            dispatcher.close()
        }
    }
}
