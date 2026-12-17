package id.statforge.platforme2e

import android.os.SystemClock
import androidx.test.ext.junit.runners.AndroidJUnit4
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
}
