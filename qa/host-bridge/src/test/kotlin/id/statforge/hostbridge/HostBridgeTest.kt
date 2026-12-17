package id.statforge.hostbridge

import id.statforge.bridge.BridgeException
import id.statforge.bridge.newSession
import id.statforge.engine.api.EngineException
import id.statforge.engine.api.EngineGatewayLoader
import org.json.JSONArray
import org.json.JSONObject
import org.junit.Assert.*
import org.junit.Test

/** Real generated UniFFI -> JNA -> host Rust cdylib, not Android or a fake. */
class HostBridgeTest {
    @Test(timeout = 180_000)
    fun realHostGatewayRunsSummaryAndForwardsNativeErrors() {
        val gateway = requireNotNull(EngineGatewayLoader.load())
        assertEquals("1.0", JSONObject(gateway.engineInfo()).getString("contract_version"))
        val samples = JSONArray(gateway.listSampleDatasets())
        assertTrue((0 until samples.length()).any { samples.getJSONObject(it).optString("id") == "sample.survey_likert_pls" })
        val directError = newSession().use { direct ->
            try {
                direct.loadSampleDataset("sample.does.not.exist")
                throw AssertionError("direct native sample lookup must fail")
            } catch (error: BridgeException.Json) {
                error.errorJson
            }
        }
        gateway.newSession().use { session ->
            try {
                session.loadSampleDataset("sample.does.not.exist")
                fail("missing sample must fail")
            } catch (error: EngineException) {
                val json = JSONObject(error.errorJson)
                assertEquals("E_INVALID_REQUEST", json.getString("code"))
                assertEquals("gateway must forward the exact native JSON", directError, error.errorJson)
                assertFalse(error.errorJson.contains("panicked at", ignoreCase = true))
            }
            val dataset = JSONObject(session.loadSampleDataset("sample.survey_likert_pls"))
            val columns = dataset.getJSONArray("columns")
            val request = (0 until columns.length()).asSequence().map { columns.getJSONObject(it) }
                .filter { it.optString("dtype") in setOf("f64", "i64") }
                .map { col -> JSONObject().put("contract", "1.0").put("method_id", "general.descriptives.summary")
                    .put("dataset_id", dataset.getString("dataset_id")).put("profile", "neutral")
                    .put("roles", JSONObject().put("variables", JSONArray().put(col.getString("name"))))
                    .put("options", JSONObject()).put("seed", 42) }
                .firstOrNull { JSONObject(session.validateRequest(it.toString())).optBoolean("ok", false) }
            assertNotNull("no sample column passed validation", request)
            session.runMethod(requireNotNull(request).toString()).use { job ->
                val deadline = System.nanoTime() + 120_000_000_000L
                while (System.nanoTime() < deadline) {
                    val raw = job.poll()
                    assertFalse(raw.contains("panicked at", ignoreCase = true))
                    val poll = JSONObject(raw)
                    when (poll.getString("state")) {
                        "succeeded" -> {
                            val result = poll.getJSONObject("result")
                            assertEquals("1.0", result.getString("contract"))
                            assertEquals("general.descriptives.summary", result.getString("method_id"))
                            assertTrue(result.getJSONArray("blocks").length() > 0)
                            return
                        }
                        "failed", "cancelled" -> throw AssertionError("native host job failed: $poll")
                        "queued", "running" -> Thread.sleep(50)
                        else -> throw AssertionError("unknown job state: $poll")
                    }
                }
                job.cancel()
                throw AssertionError("native host job timed out")
            }
        }
    }
}
