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
            assertEquals(1L, output.completedRuns)
            withContext(dispatcher) { controller.run() }
            val repeated = withTimeout(5000) { controller.state.first { it.completedRuns == 2L && !it.busy } }
            assertEquals("general.example.summary", repeated.result?.methodId)
            assertEquals(2, gateway.session.runCount)
        } finally {
            withContext(dispatcher) { controller.close() }
            withTimeout(5000) { while (!gateway.session.closed) delay(10) }
            dispatcher.close()
        }
    }
    @Test fun variableDraftRestoreChecksLiveSnapshotAndStillRequiresValidation() = runBlocking {
        val dispatcher = Executors.newSingleThreadExecutor().asCoroutineDispatcher()
        val gateway = FakeEngineGateway()
        val controller = WorkspaceController(false, dispatcher) { gateway }
        try {
            withContext(dispatcher) { controller.start() }
            withTimeout(5000) { controller.state.first { it.connection == Connection.Ready && !it.busy } }
            withContext(dispatcher) { controller.loadSample("sample.test") }
            val ready = withTimeout(5000) { controller.state.first { it.dataset != null && !it.busy } }
            withContext(dispatcher) { controller.chooseMethod(ready.methods.single()); controller.toggleColumn("variables", "score") }
            val selected = requireNotNull(controller.state.value.form)
            val draft = requireNotNull(id.statforge.engine.api.decodeVariableDraft(requireNotNull(id.statforge.engine.api.encodeVariableDraft(selected))))
            withContext(dispatcher) { controller.chooseMethod(ready.methods.single()) }
            withContext(dispatcher) {
                assertFalse(controller.restoreVariableSelection(draft, "foreign", selected.dataset.revision))
                assertFalse(controller.restoreVariableSelection(draft, selected.dataset.datasetId, selected.dataset.revision + 1))
                assertTrue(controller.restoreVariableSelection(draft, selected.dataset.datasetId, selected.dataset.revision))
                assertFalse(controller.restoreVariableSelection(draft, selected.dataset.datasetId, selected.dataset.revision))
            }
            val restored = withTimeout(5000) { controller.state.first { it.validation?.ok == true && !it.validating } }
            assertEquals(listOf("score"), restored.form?.roles?.get("variables"))
            assertEquals(0, gateway.session.runCount)
            assertNull(restored.result)
        } finally {
            withContext(dispatcher) { controller.close() }
            withTimeout(5000) { while (!gateway.session.closed) delay(10) }
            dispatcher.close()
        }
    }

    @Test fun oversizedAndStaleOptionsNeverSilentlyBecomeRunnable() = runBlocking {
        val dispatcher = Executors.newSingleThreadExecutor().asCoroutineDispatcher()
        val fake = FakeEngineGateway()
        val controller = WorkspaceController(false, dispatcher) { fake }
        try {
            withContext(dispatcher) { controller.start() }
            withTimeout(5000) { controller.state.first { it.connection == Connection.Ready && !it.busy } }
            withContext(dispatcher) { controller.loadSample("sample.test") }
            val ready = withTimeout(5000) { controller.state.first { it.dataset != null && !it.busy } }
            val option = id.statforge.engine.api.MethodOption("note", "string", kotlinx.serialization.json.JsonPrimitive("default"), advanced = false, labelId = "Catatan", labelEn = "Note")
            val method = ready.methods.single().copy(options = listOf(option))
            withContext(dispatcher) {
                controller.chooseMethod(method)
                controller.toggleColumn("variables", "score")
                controller.editOption(option, "valid")
            }
            withTimeout(5000) { controller.state.first { it.validation?.ok == true && !it.validating } }
            withContext(dispatcher) { controller.editOption(option.copy(type = "int"), "3") }
            assertEquals(kotlinx.serialization.json.JsonPrimitive("valid"), controller.state.value.form?.options?.get("note"))
            withContext(dispatcher) { controller.editOption(option, "x".repeat(id.statforge.engine.api.MAX_OPTION_INPUT_CHARS + 1)); controller.run() }
            assertEquals("valid", controller.state.value.optionDrafts["note"])
            assertTrue("note" in controller.state.value.invalidOptions)
            assertNull(controller.state.value.validation)
            assertNotNull(controller.state.value.error)
            assertEquals(0, fake.session.runCount)
            withContext(dispatcher) { controller.editOption(option, "fixed") }
            withTimeout(5000) { controller.state.first { it.validation?.ok == true && !it.validating } }
            withContext(dispatcher) { controller.editSeed("1".repeat(id.statforge.engine.api.MAX_SEED_INPUT_CHARS + 1)); controller.run() }
            assertEquals("0", controller.state.value.seedDraft)
            assertTrue(controller.state.value.seedInvalid)
            assertNull(controller.state.value.validation)
            assertEquals(0, fake.session.runCount)
            withContext(dispatcher) { controller.editSeed("42") }
            val valid = withTimeout(5000) { controller.state.first { it.validation?.ok == true && !it.validating } }
            assertEquals(42uL, valid.form?.seed)
            assertFalse(valid.seedInvalid)
        } finally {
            withContext(dispatcher) { controller.close() }
            withTimeout(5000) { while (!fake.session.closed) delay(10) }
            dispatcher.close()
        }
    }

    @Test fun sampleTemplatePrefillsButNeverRunsWithoutUserAction() = runBlocking {
        val dispatcher = Executors.newSingleThreadExecutor().asCoroutineDispatcher()
        val fake = FakeEngineGateway()
        val gateway = object : id.statforge.engine.api.EngineGateway by fake {
            override fun listSampleDatasets() = """[{"id":"sample.test","title_id":"Contoh","title_en":"Example","description_id":"","description_en":"","suitable_for":["general.example.summary"],"quick_templates":[{"sample_id":"sample.test","template_id":"sample.test.summary.v1","template_version":1,"method_id":"general.example.summary","profile":"neutral","roles":{"variables":["score"]},"options":{}}]}]"""
        }
        val controller = WorkspaceController(false, dispatcher) { gateway }
        try {
            withContext(dispatcher) { controller.start() }
            withTimeout(5000) { controller.state.first { it.connection == Connection.Ready && !it.busy } }
            withContext(dispatcher) { controller.loadSample("sample.test") }
            val ready = withTimeout(5000) { controller.state.first { it.dataset != null && !it.busy } }
            withContext(dispatcher) { controller.chooseSampleMethod(ready.methods.single()) }
            val valid = withTimeout(5000) { controller.state.first { it.validation?.ok == true && !it.validating } }
            assertEquals(listOf("score"), valid.form?.roles?.get("variables"))
            assertEquals("test-dataset", valid.form?.request()?.datasetId)
            assertEquals(0, fake.session.runCount)
            assertNull(valid.result)
            assertEquals(Workspace.Analyze, valid.workspace)
        } finally {
            withContext(dispatcher) { controller.close() }
            withTimeout(5000) { while (!fake.session.closed) delay(10) }
            dispatcher.close()
        }
    }

}
