package id.statforge.app

import id.statforge.engine.api.EngineGateway
import id.statforge.engine.api.EngineJob
import id.statforge.engine.api.EngineSession
import java.lang.reflect.Proxy
import java.util.concurrent.Executors
import java.util.concurrent.atomic.AtomicBoolean
import java.util.concurrent.atomic.AtomicReference
import kotlinx.serialization.json.Json
import kotlinx.serialization.json.jsonObject
import kotlinx.serialization.json.jsonPrimitive
import kotlinx.coroutines.CompletableDeferred
import kotlinx.coroutines.ExperimentalCoroutinesApi
import kotlinx.coroutines.asCoroutineDispatcher
import kotlinx.coroutines.flow.first
import kotlinx.coroutines.runBlocking
import kotlinx.coroutines.test.resetMain
import kotlinx.coroutines.test.setMain
import kotlinx.coroutines.withContext
import kotlinx.coroutines.withTimeout
import org.junit.Assert.*
import org.junit.Test

@OptIn(ExperimentalCoroutinesApi::class)
class WorkspaceControllerTest {
    private val methods = """{"contract":"1.0","methods":[{"id":"general.example.test","tier":"general","family":"example","title_id":"Contoh","title_en":"Example","description_id":"Penjelasan","description_en":"Description","status":"implemented","profiles_supported":["neutral"],"slots":[{"key":"x","label_id":"Variabel","label_en":"Variable","accepts":{"measures":["scale"],"dtypes":["f64"]},"min":1,"max":1,"required":true}],"options":[{"key":"iterations","type":"int","default":10,"advanced":true,"min":1,"max":100,"label_id":"Iterasi","label_en":"Iterations"}],"references":[],"supports_canvas":false}]}"""
    private val samples = """[{"id":"sample.one","title_id":"Contoh","title_en":"Sample","description_id":"Data","description_en":"Data","suitable_for":["general.example.test"]}]"""
    private val dataset = """{"dataset_id":"d1","name":"Data","n_rows":2,"n_cols":1,"revision":1,"can_undo":false,"can_redo":false,"filter_active":false,"weight_col":null,"split_cols":[],"columns":[{"index":0,"name":"score","label":"Score","dtype":"f64","measure":"scale","value_labels":{},"user_missing":[],"n_missing":0}]}"""
    private val rows = """{"dataset_id":"d1","revision":1,"offset":0,"row_count":2,"columns":[{"index":0,"name":"score","values":[1,2],"user_missing_flags":[false,false]}]}"""
    private val result = """{"contract":"1.0","method_id":"general.example.test","profile":"neutral","seed":18446744073709551615,"engine_version":"test","options_effective":{},"warnings":[],"blocks":[{"type":"text","id":"summary","markdown":"OK"}],"references":[]}"""

    @Test fun sampleToValidatedResultAndSessionClose() = runBlocking {
        val dispatcher = Executors.newSingleThreadExecutor().asCoroutineDispatcher()
        kotlinx.coroutines.Dispatchers.setMain(dispatcher)
        val closed = CompletableDeferred<Unit>()
        val jobClosed = AtomicBoolean(false)
        val validatedRequest = AtomicReference<String>()
        val job = object : EngineJob {
            override fun poll() = """{"state":"succeeded","progress":100,"stage":"done","result":$result}"""
            override fun cancel() = Unit
            override fun close() { jobClosed.set(true) }
        }
        val session = Proxy.newProxyInstance(EngineSession::class.java.classLoader, arrayOf(EngineSession::class.java)) { _, method, args ->
            when (method.name) {
                "loadSampleDataset" -> dataset
                "datasetRows" -> rows
                "validateRequest" -> { validatedRequest.set(args[0] as String); """{"ok":true,"issues":[]}""" }
                "runMethod" -> job
                "close" -> { closed.complete(Unit); Unit }
                else -> error("Unexpected engine call: ${method.name}")
            }
        } as EngineSession
        val gateway = object : EngineGateway {
            override fun engineInfo() = "{}"
            override fun listMethods() = methods
            override fun listSampleDatasets() = samples
            override fun newSession() = session
        }
        val controller = WorkspaceController(true) { gateway }
        try {
            withContext(dispatcher) { controller.start() }
            withTimeout(5000) { controller.state.first { it.connection == Connection.Ready && !it.busy } }
            withContext(dispatcher) { controller.loadSample("sample.one") }
            val loaded = withTimeout(5000) { controller.state.first { it.dataset != null && !it.busy } }
            assertEquals(2L, loaded.dataset?.rowCount)
            withContext(dispatcher) {
                controller.chooseMethod(loaded.methods.single())
                controller.toggleColumn("x", "score")
                val option = loaded.methods.single().options.single()
                controller.editOption(option, "101")
                assertTrue(controller.state.value.invalidOptions.contains("iterations"))
                controller.validate()
                assertNull(controller.state.value.validation)
                controller.editOption(option, "42")
                controller.editSeed("18446744073709551615")
                controller.validate()
            }
            withTimeout(5000) { controller.state.first { it.validation?.ok == true && !it.busy } }
            val requestJson = Json.parseToJsonElement(validatedRequest.get()).jsonObject
            assertEquals("42", requestJson.getValue("options").jsonObject.getValue("iterations").jsonPrimitive.content)
            assertEquals("18446744073709551615", requestJson.getValue("seed").jsonPrimitive.content)
            withContext(dispatcher) { controller.run() }
            val finished = withTimeout(5000) { controller.state.first { it.result != null && !it.busy } }
            assertEquals(Workspace.Output, finished.workspace)
            assertTrue(jobClosed.get())
        } finally {
            withContext(dispatcher) { controller.close() }
            withTimeout(5000) { closed.await() }
            kotlinx.coroutines.Dispatchers.resetMain()
            dispatcher.close()
        }
    }
}
