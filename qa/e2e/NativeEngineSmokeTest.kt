package id.statforge.platforme2e

import android.os.SystemClock
import androidx.test.ext.junit.runners.AndroidJUnit4
import androidx.test.platform.app.InstrumentationRegistry
import id.statforge.engine.api.EngineException
import java.io.File
import id.statforge.engine.api.EngineGatewayLoader
import org.json.JSONArray
import org.json.JSONObject
import org.junit.Assert.assertEquals
import org.junit.Assert.assertFalse
import org.junit.Assert.assertNotNull
import org.junit.Assert.assertTrue
import org.junit.Test
import org.junit.runner.RunWith

/** Runs inside the real APK process: no fake gateway or fabricated result. */
@RunWith(AndroidJUnit4::class)
class NativeEngineSmokeTest {
    @Test(timeout = 180_000)
    fun realBridgeLoadsSampleAndRunsSummary() {
        val gateway = EngineGatewayLoader.load()
        assertNotNull("NativeEngineGateway must load from the APK", gateway)
        val native = requireNotNull(gateway)
        val info = JSONObject(native.engineInfo())
        assertEquals("1.0", info.getString("contract_version"))
        val samples = JSONArray(native.listSampleDatasets())
        val sampleId = "sample.survey_likert_pls"
        assertTrue("Required embedded sample missing", (0 until samples.length()).any {
            samples.getJSONObject(it).optString("id") == sampleId
        })
        val methods = JSONObject(native.listMethods()).getJSONArray("methods")
        assertTrue("Summary method must be implemented", (0 until methods.length()).any {
            methods.getJSONObject(it).let { method ->
                method.optString("id") == "general.descriptives.summary" && method.optString("status") == "implemented"
            }
        })
        native.newSession().use { session ->
            val dataset = JSONObject(session.loadSampleDataset(sampleId))
            val columns = dataset.getJSONArray("columns")
            val numeric = (0 until columns.length()).map { columns.getJSONObject(it) }
                .filter { it.optString("dtype") in setOf("f64", "i64") }
            assertTrue("Sample has no numeric column", numeric.isNotEmpty())
            fun requestFor(column: String): JSONObject = JSONObject()
                .put("contract", "1.0")
                .put("method_id", "general.descriptives.summary")
                .put("dataset_id", dataset.getString("dataset_id"))
                .put("profile", "neutral")
                .put("roles", JSONObject().put("variables", JSONArray().put(column)))
                .put("options", JSONObject())
                .put("seed", 42)
            val request = numeric.asSequence()
                .map { requestFor(it.getString("name")) }
                .firstOrNull { JSONObject(session.validateRequest(it.toString())).optBoolean("ok", false) }
            assertNotNull("No numeric sample column passed summary validation", request)
            session.runMethod(requireNotNull(request).toString()).use { job ->
                val deadline = SystemClock.elapsedRealtime() + 120_000
                while (SystemClock.elapsedRealtime() < deadline) {
                    val raw = job.poll()
                    assertFalse("Panic text crossed bridge", raw.contains("panicked at", ignoreCase = true))
                    val poll = JSONObject(raw)
                    when (poll.getString("state")) {
                        "succeeded" -> {
                            val result = poll.getJSONObject("result")
                            assertEquals("1.0", result.getString("contract"))
                            assertEquals("general.descriptives.summary", result.getString("method_id"))
                            assertTrue("Empty result blocks", result.getJSONArray("blocks").length() > 0)
                            return
                        }
                        "failed", "cancelled" -> throw AssertionError("Engine job failed: $poll")
                        "queued", "running" -> SystemClock.sleep(50)
                        else -> throw AssertionError("Unknown job state: $poll")
                    }
                }
                job.cancel()
                throw AssertionError("Native engine job timed out")
            }
        }
    }
    /** Independent, hand-calculated selection through the actual Android/JNI path. */
    @Test(timeout = 180_000)
    fun realBridgeFiltersMissingCasesAndRestoresHistory() {
        val context = InstrumentationRegistry.getInstrumentation().targetContext
        val file = File.createTempFile("platform-filter-", ".csv", context.cacheDir)
        try {
            file.writeText("x,group,marker\n1,A,0\n,A,1\n-99,A,2\n4,B,3\n5,B,4\n6,,5\n")
            requireNotNull(EngineGatewayLoader.load()).newSession().use { session ->
                val initial = JSONObject(session.datasetOpen(file.absolutePath, "csv", "{}"))
                val id = initial.getString("dataset_id")
                fun apply(json: String) = JSONObject(session.datasetApply(id, json))
                fun rows() = JSONObject(session.datasetRows(id, 0, 6, intArrayOf(0, 1, 2)))
                apply("""{"op":"set_user_missing","column":"x","values":[-99]}""")
                val before = rows()
                val cols = before.getJSONArray("columns")
                val xs = cols.getJSONObject(0)
                assertEquals("x", xs.getString("name"))
                assertTrue(xs.getJSONArray("values").isNull(1))
                assertEquals(-99, xs.getJSONArray("values").getInt(2))
                assertTrue(xs.getJSONArray("user_missing_flags").getBoolean(2))
                val request = JSONObject().put("contract", "1.0")
                    .put("method_id", "general.descriptives.summary").put("dataset_id", id)
                    .put("profile", "neutral").put("roles", JSONObject().put("variables", JSONArray().put("marker")))
                    .put("options", JSONObject()).put("seed", 42)
                fun summary(n: Int, mean: Double) {
                    session.runMethod(request.toString()).use { job ->
                        val deadline = SystemClock.elapsedRealtime() + 30_000
                        while (SystemClock.elapsedRealtime() < deadline) {
                            val poll = JSONObject(job.poll())
                            when (poll.getString("state")) {
                                "succeeded" -> {
                                    val blocks = poll.getJSONObject("result").getJSONArray("blocks")
                                    val tables = (0 until blocks.length()).map { blocks.getJSONObject(it) }
                                        .filter { it.optString("id") == "descriptives.summary" }
                                    assertEquals(1, tables.size)
                                    val table = tables.single()
                                    val keys = table.getJSONArray("columns")
                                    val indices = (0 until keys.length()).associateBy { keys.getJSONObject(it).getString("key") }
                                    val data = table.getJSONArray("rows")
                                    assertEquals(1, data.length())
                                    val row = data.getJSONArray(0)
                                    assertEquals("marker", row.getString(indices.getValue("variable")))
                                    assertEquals(n.toDouble(), row.getDouble(indices.getValue("n")), 0.0)
                                    assertEquals(0.0, row.getDouble(indices.getValue("missing")), 0.0)
                                    assertEquals(mean, row.getDouble(indices.getValue("mean")), 1e-10)
                                    return
                                }
                                "queued", "running" -> SystemClock.sleep(50)
                                else -> throw AssertionError("summary job failed: $poll")
                            }
                        }
                        job.cancel()
                        throw AssertionError("summary job timed out")
                    }
                }
                // OR selects marker 1,2,3,4; AND replaces it with marker 0.
                val orInfo = apply("""{"op":"filter_group","logic":"or","conditions":[{"column":"x","comparison":"is_missing"},{"column":"group","comparison":"eq","value":"B"}]}""")
                assertTrue(orInfo.getBoolean("filter_active"))
                summary(4, 2.5)
                val andInfo = apply("""{"op":"filter_group","logic":"and","conditions":[{"column":"x","comparison":"ne","value":-99},{"column":"group","comparison":"ne","value":"B"}]}""")
                summary(1, 0.0)
                try {
                    session.datasetApply(id, """{"op":"filter_group","logic":"and","conditions":[{"column":"x","comparison":"eq","value":"bad"},{"column":"group","comparison":"eq","value":"A"}]}""")
                    throw AssertionError("type mismatch accepted")
                } catch (error: EngineException) {
                    assertEquals("E_TYPE_MISMATCH", JSONObject(error.errorJson).getString("code"))
                }
                assertEquals(andInfo.getLong("revision"), rows().getLong("revision"))
                summary(1, 0.0)
                val undone = JSONObject(session.datasetUndo(id))
                assertTrue(undone.getBoolean("filter_active"))
                summary(4, 2.5)
                val redone = JSONObject(session.datasetRedo(id))
                assertTrue(redone.getBoolean("filter_active"))
                summary(1, 0.0)
                val after = rows()
                assertEquals(before.getJSONArray("columns").toString(), after.getJSONArray("columns").toString())
            }
        } finally {
            file.delete()
        }
    }

}
