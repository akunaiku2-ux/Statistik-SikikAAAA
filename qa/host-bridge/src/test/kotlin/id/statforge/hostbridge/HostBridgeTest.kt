package id.statforge.hostbridge

import id.statforge.bridge.BridgeException
import id.statforge.bridge.newSession
import id.statforge.engine.api.EngineException
import id.statforge.engine.api.EngineGatewayLoader
import org.json.JSONArray
import org.json.JSONObject
import org.junit.Assert.*
import org.junit.Test
import java.nio.file.Files
import java.nio.file.Path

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
    @Test(timeout = 180_000)
    fun realHostGatewayRunsSummaryOracleFixtures() {
        val fixtureDir = Path.of(requireNotNull(System.getProperty("statforge.fixtures")))
        val output = Path.of(requireNotNull(System.getProperty("statforge.oracleOutput")))
        val files = Files.list(fixtureDir).use { stream ->
            stream.filter { it.fileName.toString().matches(Regex("summary_[0-9]+\\.json")) }.sorted().toList()
        }
        assertEquals("expected exactly twelve independent summary fixtures", 12, files.size)
        val responses = JSONObject()
        val gateway = requireNotNull(EngineGatewayLoader.load())
        for (file in files) {
            val fixture = JSONObject(Files.readString(file))
            val data = fixture.getJSONObject("dataset").getJSONObject("columns").getJSONArray("z")
            val csv = Files.createTempFile("host-bridge-fixture-", ".csv")
            try {
                val text = buildString {
                    append("z,marker\n")
                    for (i in 0 until data.length()) {
                        if (!data.isNull(i)) {
                            val value = data.get(i)
                            require(value is Number && value.toDouble().isFinite())
                            append(value.toString())
                        }
                        append(",1\n")
                    }
                }
                Files.writeString(csv, text)
                gateway.newSession().use { session ->
                    val info = JSONObject(session.datasetOpen(csv.toString(), "csv", "{}"))
                    val id = info.getString("dataset_id")
                    val rows = JSONObject(session.datasetRows(id, 0, data.length(), intArrayOf(0)))
                    val values = rows.getJSONArray("columns").getJSONObject(0).getJSONArray("values")
                    assertEquals(data.length(), values.length())
                    for (i in 0 until data.length()) {
                        if (data.isNull(i)) assertTrue("missing value changed", values.isNull(i))
                        else assertEquals("fixture value changed", data.getDouble(i), values.getDouble(i), 0.0)
                    }
                    val request = fixture.getJSONObject("request").put("dataset_id", id)
                    assertTrue("fixture request invalid", JSONObject(session.validateRequest(request.toString())).getBoolean("ok"))
                    session.runMethod(request.toString()).use { job ->
                        val deadline = System.nanoTime() + 20_000_000_000L
                        var terminal: JSONObject? = null
                        while (System.nanoTime() < deadline) {
                            val poll = JSONObject(job.poll())
                            when (poll.getString("state")) {
                                "succeeded", "failed", "cancelled" -> { terminal = poll; break }
                                "queued", "running" -> Thread.sleep(10)
                                else -> throw AssertionError("unknown job state: $poll")
                            }
                        }
                        responses.put(file.fileName.toString(), requireNotNull(terminal) { "summary job timed out" })
                    }
                }
            } finally {
                Files.deleteIfExists(csv)
            }
        }
        Files.writeString(output, responses.toString())
    }

    @Test(timeout = 180_000)
    fun realHostGatewayRunsOlsOracleFixtures() {
        val fixtureDir = Path.of(requireNotNull(System.getProperty("statforge.olsFixtures")))
        val output = Path.of(requireNotNull(System.getProperty("statforge.olsOutput")))
        val files = Files.list(fixtureDir).use { stream ->
            stream.filter { it.fileName.toString().matches(Regex("ols_[0-9]+\\.json")) }.sorted().toList()
        }
        assertEquals("expected exactly twelve OLS fixtures", 12, files.size)
        val responses = JSONObject()
        val gateway = requireNotNull(EngineGatewayLoader.load())
        for (file in files) {
            val fixture = JSONObject(Files.readString(file))
            val columns = fixture.getJSONObject("dataset").getJSONObject("columns")
            val xs = columns.getJSONArray("x")
            val ys = columns.getJSONArray("y")
            assertEquals(xs.length(), ys.length())
            val csv = Files.createTempFile("host-bridge-ols-", ".csv")
            try {
                val text = buildString {
                    append("x,y\n")
                    for (i in 0 until xs.length()) {
                        for ((j, data) in listOf(xs, ys).withIndex()) {
                            if (j > 0) append(',')
                            if (!data.isNull(i)) {
                                val value = data.get(i)
                                require(value is Number && value.toDouble().isFinite())
                                append(value.toString())
                            }
                        }
                        append('\n')
                    }
                }
                Files.writeString(csv, text)
                gateway.newSession().use { session ->
                    val info = JSONObject(session.datasetOpen(csv.toString(), "csv", "{}"))
                    val id = info.getString("dataset_id")
                    val rows = JSONObject(session.datasetRows(id, 0, xs.length(), intArrayOf(0, 1)))
                    val actualColumns = rows.getJSONArray("columns")
                    for ((index, expected) in listOf(xs, ys).withIndex()) {
                        val actual = actualColumns.getJSONObject(index)
                        assertEquals(if (index == 0) "x" else "y", actual.getString("name"))
                        val values = actual.getJSONArray("values")
                        assertEquals(expected.length(), values.length())
                        for (i in 0 until expected.length()) {
                            if (expected.isNull(i)) assertTrue("missing value changed", values.isNull(i))
                            else assertEquals("fixture value changed", expected.getDouble(i), values.getDouble(i), 0.0)
                        }
                    }
                    val request = fixture.getJSONObject("request")
                    val roles = request.getJSONObject("roles")
                    val options = request.getJSONObject("options")
                    request.put("dataset_id", id)
                        .put("roles", JSONObject().put("dependent", roles.getJSONArray("y")).put("predictors", roles.getJSONArray("x")))
                        .put("options", JSONObject().put("include_intercept", options.getBoolean("intercept")))
                    assertTrue("OLS request invalid", JSONObject(session.validateRequest(request.toString())).getBoolean("ok"))
                    session.runMethod(request.toString()).use { job ->
                        val deadline = System.nanoTime() + 20_000_000_000L
                        var terminal: JSONObject? = null
                        while (System.nanoTime() < deadline) {
                            val poll = JSONObject(job.poll())
                            when (poll.getString("state")) {
                                "succeeded", "failed", "cancelled" -> { terminal = poll; break }
                                "queued", "running" -> Thread.sleep(10)
                                else -> throw AssertionError("unknown job state: $poll")
                            }
                        }
                        responses.put(file.fileName.toString(), requireNotNull(terminal) { "OLS job timed out" })
                    }
                }
            } finally {
                Files.deleteIfExists(csv)
            }
        }
        Files.writeString(output, responses.toString())
    }

    @Test(timeout = 180_000)
    fun realHostGatewayRunsMultivariateOlsFixtures() {
        val fixtureDir = Path.of(requireNotNull(System.getProperty("statforge.multiFixtures")))
        val output = Path.of(requireNotNull(System.getProperty("statforge.multiOutput")))
        val files = Files.list(fixtureDir).use { stream ->
            stream.filter { it.fileName.toString().matches(Regex("multi_[0-9]+\\.json")) }.sorted().toList()
        }
        assertEquals("expected exactly twelve multivariable OLS fixtures", 12, files.size)
        val names = listOf("x1", "x2", "x3", "y")
        val responses = JSONObject()
        val gateway = requireNotNull(EngineGatewayLoader.load())
        for (file in files) {
            val fixture = JSONObject(Files.readString(file))
            val columns = fixture.getJSONObject("dataset").getJSONObject("columns")
            val data = names.map { columns.getJSONArray(it) }
            assertTrue(data.all { it.length() == 20 })
            val csv = Files.createTempFile("host-bridge-multi-ols-", ".csv")
            try {
                val text = buildString {
                    append(names.joinToString(",")); append('\n')
                    for (i in 0 until 20) {
                        for ((j, col) in data.withIndex()) {
                            if (j > 0) append(',')
                            if (!col.isNull(i)) {
                                val value = col.get(i)
                                require(value is Number && value.toDouble().isFinite())
                                append(value.toString())
                            }
                        }
                        append('\n')
                    }
                }
                Files.writeString(csv, text)
                gateway.newSession().use { session ->
                    val info = JSONObject(session.datasetOpen(csv.toString(), "csv", "{}"))
                    val id = info.getString("dataset_id")
                    val rows = JSONObject(session.datasetRows(id, 0, 20, intArrayOf(0, 1, 2, 3)))
                    val actualColumns = rows.getJSONArray("columns")
                    assertEquals(names.size, actualColumns.length())
                    for ((index, expected) in data.withIndex()) {
                        val actual = actualColumns.getJSONObject(index)
                        assertEquals(names[index], actual.getString("name"))
                        val values = actual.getJSONArray("values")
                        assertEquals(expected.length(), values.length())
                        for (i in 0 until expected.length()) {
                            if (expected.isNull(i)) assertTrue("missing value changed", values.isNull(i))
                            else assertEquals("fixture value changed", expected.getDouble(i), values.getDouble(i), 0.0)
                        }
                    }
                    val request = fixture.getJSONObject("request").put("dataset_id", id)
                    assertTrue("OLS request invalid", JSONObject(session.validateRequest(request.toString())).getBoolean("ok"))
                    session.runMethod(request.toString()).use { job ->
                        val deadline = System.nanoTime() + 20_000_000_000L
                        var terminal: JSONObject? = null
                        while (System.nanoTime() < deadline) {
                            val poll = JSONObject(job.poll())
                            when (poll.getString("state")) {
                                "succeeded", "failed", "cancelled" -> { terminal = poll; break }
                                "queued", "running" -> Thread.sleep(10)
                                else -> throw AssertionError("unknown job state: $poll")
                            }
                        }
                        responses.put(file.fileName.toString(), requireNotNull(terminal) { "multivariable OLS job timed out" })
                    }
                }
            } finally {
                Files.deleteIfExists(csv)
            }
        }
        Files.writeString(output, responses.toString())
    }

}
