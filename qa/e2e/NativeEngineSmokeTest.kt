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

    @Test(timeout = 180_000)
    fun realBridgeRunsGroupedFrequencySummary() {
        val file = File.createTempFile("platform-weight-", ".csv", InstrumentationRegistry.getInstrumentation().targetContext.cacheDir)
        try {
            file.writeText("region,x,freq\nA,1,1.0\nA,3,2.0\nB,10,1.0\nB,20,1.0\n,4,2.0\n,8,1.0\n")
            requireNotNull(EngineGatewayLoader.load()).newSession().use { session ->
                val id = JSONObject(session.datasetOpen(file.absolutePath, "csv", "{}")).getString("dataset_id")
                fun apply(op: String) = JSONObject(session.datasetApply(id, op))
                fun rows() = JSONObject(session.datasetRows(id, 0, 6, intArrayOf(0, 1, 2)))
                val before = rows()
                val split = apply("""{"op":"split","columns":["region"]}""")
                assertEquals(0, split.getJSONArray("split_cols").getInt(0))
                val weighted = apply("""{"op":"weight","column":"freq"}""")
                assertEquals(2, weighted.getInt("weight_col"))
                assertEquals(0, weighted.getJSONArray("split_cols").getInt(0))
                for (invalid in listOf("0.5", "-1")) {
                    try {
                        session.datasetApply(id, """{"op":"edit_cell","column":"freq","row":0,"value":$invalid}""")
                        throw AssertionError("invalid active weight accepted: $invalid")
                    } catch (error: EngineException) {
                        assertEquals("E_INVALID_REQUEST", JSONObject(error.errorJson).getString("code"))
                    }
                    assertEquals(weighted.getLong("revision"), rows().getLong("revision"))
                    assertEquals(before.getJSONArray("columns").toString(), rows().getJSONArray("columns").toString())
                }
                val request = JSONObject().put("contract", "1.0").put("method_id", "general.descriptives.summary")
                    .put("dataset_id", id).put("profile", "neutral")
                    .put("roles", JSONObject().put("variables", JSONArray().put("x"))).put("options", JSONObject()).put("seed", 99)
                session.runMethod(request.toString()).use { job ->
                    val deadline = SystemClock.elapsedRealtime() + 30_000
                    var result: JSONObject? = null
                    while (SystemClock.elapsedRealtime() < deadline) {
                        val poll = JSONObject(job.poll())
                        when (poll.getString("state")) {
                            "succeeded" -> { result = poll.getJSONObject("result"); break }
                            "queued", "running" -> SystemClock.sleep(50)
                            else -> throw AssertionError("weighted summary failed: $poll")
                        }
                    }
                    if (result == null) { job.cancel(); throw AssertionError("weighted summary timed out") }
                    val blocks = result.getJSONArray("blocks")
                    assertEquals(3, blocks.length())
                    // Explicit replication: A=[1,3,3], B=[10,20], missing=[4,4,8].
                    val means = listOf(7.0 / 3.0, 15.0, 16.0 / 3.0)
                    val counts = listOf(3.0, 2.0, 3.0)
                    val medians = listOf(3.0, 15.0, 4.0)
                    for (i in 0 until 3) {
                        val block = blocks.getJSONObject(i)
                        assertEquals("split_group_${i + 1}_descriptives.summary", block.getString("id"))
                        val group = block.getJSONObject("split_group")
                        assertEquals(i + 1, group.getInt("index"))
                        val keys = group.getJSONObject("keys")
                        if (i == 2) assertTrue(keys.isNull("region")) else assertEquals(listOf("A", "B")[i], keys.getString("region"))
                        val columns = block.getJSONArray("columns")
                        val indices = (0 until columns.length()).associateBy { columns.getJSONObject(it).getString("key") }
                        val data = block.getJSONArray("rows")
                        assertEquals(1, data.length())
                        val row = data.getJSONArray(0)
                        assertEquals("x", row.getString(indices.getValue("variable")))
                        assertEquals(counts[i], row.getDouble(indices.getValue("n")), 1e-10)
                        assertEquals(means[i], row.getDouble(indices.getValue("mean")), 1e-10)
                        assertEquals(medians[i], row.getDouble(indices.getValue("median")), 1e-10)
                    }
                }
                val cleared = apply("""{"op":"weight","column":null}""")
                assertTrue(cleared.isNull("weight_col"))
                assertEquals(0, cleared.getJSONArray("split_cols").getInt(0))
                val undone = JSONObject(session.datasetUndo(id))
                assertEquals(2, undone.getInt("weight_col"))
                assertEquals(0, undone.getJSONArray("split_cols").getInt(0))
                assertEquals(before.getJSONArray("columns").toString(), rows().getJSONArray("columns").toString())
            }
        } finally {
            file.delete()
        }
    }

    @Test(timeout = 180_000)
    fun realBridgeComputesRawColumnsWithFilterAndHistory() {
        val file = File.createTempFile("platform-compute-", ".csv", InstrumentationRegistry.getInstrumentation().targetContext.cacheDir)
        try {
            file.writeText("x,marker\n-2,0\n0,1\n2,2\n,3\n")
            requireNotNull(EngineGatewayLoader.load()).newSession().use { session ->
                val id = JSONObject(session.datasetOpen(file.absolutePath, "csv", "{}")).getString("dataset_id")
                fun apply(op: String) = JSONObject(session.datasetApply(id, op))
                fun rows() = JSONObject(session.datasetRows(id, 0, 4, intArrayOf()))
                val filtered = apply("""{"op":"filter","column":"marker","comparison":"gte","value":2}""")
                assertTrue(filtered.getBoolean("filter_active"))
                val z = apply("""{"op":"compute","new_column":"z","expression":"zscore(x)"}""")
                assertTrue(z.getBoolean("filter_active"))
                assertEquals("z", z.getJSONArray("columns").getJSONObject(2).getString("name"))
                apply("""{"op":"compute","new_column":"square","expression":"x^2"}""")
                val lag = apply("""{"op":"compute","new_column":"lag2","expression":"lag(x,2)"}""")
                assertTrue(lag.getBoolean("filter_active"))
                val computed = rows()
                val cols = computed.getJSONArray("columns")
                assertEquals(5, cols.length())
                fun check(index: Int, name: String, expected: List<Double?>) {
                    val col = cols.getJSONObject(index)
                    assertEquals(name, col.getString("name"))
                    val values = col.getJSONArray("values")
                    assertEquals(expected.size, values.length())
                    expected.forEachIndexed { i, value ->
                        if (value == null) assertTrue(values.isNull(i))
                        else assertEquals(value, values.getDouble(i), 1e-10)
                    }
                }
                // zscore and lag operate on raw cases, not the active filter.
                check(2, "z", listOf(-1.0, 0.0, 1.0, null))
                check(3, "square", listOf(4.0, 0.0, 4.0, null))
                check(4, "lag2", listOf(null, null, -2.0, 0.0))
                try {
                    session.datasetApply(id, """{"op":"compute","new_column":"bad","expression":"x^^2"}""")
                    throw AssertionError("invalid expression accepted")
                } catch (error: EngineException) {
                    assertEquals("E_INVALID_REQUEST", JSONObject(error.errorJson).getString("code"))
                }
                assertEquals(computed.toString(), rows().toString())
                val undone = JSONObject(session.datasetUndo(id))
                assertEquals(4, undone.getInt("n_cols"))
                assertTrue(undone.getBoolean("filter_active"))
                val redone = JSONObject(session.datasetRedo(id))
                assertEquals(5, redone.getInt("n_cols"))
                assertTrue(redone.getBoolean("filter_active"))
                assertEquals(computed.getJSONArray("columns").toString(), rows().getJSONArray("columns").toString())
            }
        } finally {
            file.delete()
        }
    }

    @Test(timeout = 180_000)
    fun realBridgeRecodesTypedMissingValuesAndHistory() {
        val file = File.createTempFile("platform-recode-", ".csv", InstrumentationRegistry.getInstrumentation().targetContext.cacheDir)
        try {
            file.writeText("code,group,x\n1,A,0.0\n2,B,1.0\n99,C,2.0\n,A,3.0\n")
            requireNotNull(EngineGatewayLoader.load()).newSession().use { session ->
                val id = JSONObject(session.datasetOpen(file.absolutePath, "csv", "{}")).getString("dataset_id")
                fun apply(op: String) = JSONObject(session.datasetApply(id, op))
                fun rows() = JSONObject(session.datasetRows(id, 0, 4, intArrayOf()))
                apply("""{"op":"set_user_missing","column":"code","values":[99]}""")
                apply("""{"op":"recode","column":"group","new_column":"group_code","target_type":"i64","rules":[{"from":"A","to":10},{"from":"B","to":20}],"otherwise":"missing"}""")
                apply("""{"op":"recode","column":"code","new_column":"only_one","target_type":"i64","rules":[{"from":1,"to":10}],"otherwise":"missing"}""")
                apply("""{"op":"recode","column":"code","new_column":"keep_copy","target_type":"i64","rules":[{"from":1,"to":10}],"otherwise":"keep"}""")
                val info = apply("""{"op":"recode","column":"code","new_column":"mapped_missing","target_type":"i64","rules":[{"from":99,"to":0}],"otherwise":"keep"}""")
                assertEquals(7, info.getInt("n_cols"))
                val metadata = info.getJSONArray("columns")
                listOf("group_code", "only_one", "keep_copy", "mapped_missing").forEachIndexed { i, name ->
                    assertEquals(name, metadata.getJSONObject(i + 3).getString("name"))
                    assertEquals("i64", metadata.getJSONObject(i + 3).getString("dtype"))
                }
                val before = rows()
                val columns = before.getJSONArray("columns")
                fun check(index: Int, expected: List<Int?>, missingFlags: List<Boolean>) {
                    val col = columns.getJSONObject(index)
                    val values = col.getJSONArray("values")
                    val flags = col.getJSONArray("user_missing_flags")
                    assertEquals(expected.size, values.length())
                    expected.forEachIndexed { i, value ->
                        if (value == null) assertTrue(values.isNull(i)) else assertEquals(value.toInt(), values.getInt(i))
                        assertEquals(missingFlags[i], flags.getBoolean(i))
                    }
                }
                check(3, listOf(10, 20, null, 10), listOf(false, false, false, false))
                check(4, listOf(10, null, null, null), listOf(false, false, false, false))
                check(5, listOf(10, 2, 99, null), listOf(false, false, true, false))
                check(6, listOf(1, 2, 0, null), listOf(false, false, false, false))
                for ((op, code) in listOf(
                    """{"op":"recode","column":"group","new_column":"bad","target_type":"i64","rules":[{"from":1,"to":1}],"otherwise":"missing"}""" to "E_TYPE_MISMATCH",
                    """{"op":"recode","column":"x","new_column":"bad","target_type":"f64","rules":[{"from":0.0,"to":1.0},{"from":-0.0,"to":2.0}],"otherwise":"missing"}""" to "E_INVALID_REQUEST"
                )) {
                    try { session.datasetApply(id, op); throw AssertionError("invalid recode accepted") }
                    catch (error: EngineException) { assertEquals(code, JSONObject(error.errorJson).getString("code")) }
                    assertEquals(before.toString(), rows().toString())
                }
                assertEquals(6, JSONObject(session.datasetUndo(id)).getInt("n_cols"))
                assertEquals(7, JSONObject(session.datasetRedo(id)).getInt("n_cols"))
                assertEquals(before.getJSONArray("columns").toString(), rows().getJSONArray("columns").toString())
            }
        } finally { file.delete() }
    }

    @Test(timeout = 180_000)
    fun realBridgeCreatesIndicatorsFromRawCasesAndMissing() {
        val file = File.createTempFile("platform-dummy-", ".csv", InstrumentationRegistry.getInstrumentation().targetContext.cacheDir)
        try {
            file.writeText("group,marker,freq\nB,0,1\nA,1,2\nC,2,1\nB,3,1\n,4,1\n")
            requireNotNull(EngineGatewayLoader.load()).newSession().use { session ->
                val id = JSONObject(session.datasetOpen(file.absolutePath, "csv", "{}")).getString("dataset_id")
                fun apply(op: String) = JSONObject(session.datasetApply(id, op))
                fun rows() = JSONObject(session.datasetRows(id, 0, 5, intArrayOf()))
                apply("""{"op":"set_user_missing","column":"group","values":["C"]}""")
                apply("""{"op":"filter","column":"marker","comparison":"gte","value":3}""")
                apply("""{"op":"weight","column":"freq"}""")
                val full = apply("""{"op":"make_dummies","column":"group","prefix":"grp","include_missing":true}""")
                assertTrue(full.getBoolean("filter_active"))
                assertEquals(2, full.getInt("weight_col"))
                assertEquals(6, full.getInt("n_cols"))
                val meta = full.getJSONArray("columns")
                for ((i, name) in listOf("grp_level_1", "grp_level_2", "grp_missing").withIndex()) {
                    val col = meta.getJSONObject(i + 3)
                    assertEquals(name, col.getString("name"))
                    assertEquals("bool", col.getString("dtype"))
                    assertEquals("nominal", col.getString("measure"))
                }
                assertEquals("group = Str(\"A\")", meta.getJSONObject(3).getString("label"))
                assertEquals("group = missing", meta.getJSONObject(5).getString("label"))
                val before = rows()
                val columns = before.getJSONArray("columns")
                fun check(index: Int, expected: List<Boolean>) {
                    val values = columns.getJSONObject(index).getJSONArray("values")
                    assertEquals(expected.size, values.length())
                    expected.forEachIndexed { i, value -> assertEquals(value, values.getBoolean(i)) }
                }
                // Raw cases, not the filter/weight, define levels A and B.
                check(3, listOf(false, true, false, false, false))
                check(4, listOf(true, false, false, true, false))
                check(5, listOf(false, false, true, false, true))
                try {
                    session.datasetApply(id, """{"op":"make_dummies","column":"group","prefix":"grp","include_missing":true}""")
                    throw AssertionError("duplicate output names accepted")
                } catch (error: EngineException) {
                    assertEquals("E_INVALID_REQUEST", JSONObject(error.errorJson).getString("code"))
                }
                assertEquals(before.toString(), rows().toString())
                val undone = JSONObject(session.datasetUndo(id))
                assertEquals(3, undone.getInt("n_cols"))
                assertTrue(undone.getBoolean("filter_active"))
                assertEquals(2, undone.getInt("weight_col"))
                assertEquals(6, JSONObject(session.datasetRedo(id)).getInt("n_cols"))
                assertEquals(before.getJSONArray("columns").toString(), rows().getJSONArray("columns").toString())
                JSONObject(session.datasetUndo(id))
                val reduced = apply("""{"op":"make_dummies","column":"group","prefix":"ref","drop_first":true,"include_missing":true}""")
                assertEquals(5, reduced.getInt("n_cols"))
                assertTrue(reduced.getBoolean("filter_active"))
                assertEquals(2, reduced.getInt("weight_col"))
                val reducedCols = rows().getJSONArray("columns")
                assertEquals("ref_level_2", reducedCols.getJSONObject(3).getString("name"))
                assertEquals("ref_missing", reducedCols.getJSONObject(4).getString("name"))
                assertEquals(columns.getJSONObject(4).getJSONArray("values").toString(), reducedCols.getJSONObject(3).getJSONArray("values").toString())
                assertEquals(columns.getJSONObject(5).getJSONArray("values").toString(), reducedCols.getJSONObject(4).getJSONArray("values").toString())
            }
        } finally { file.delete() }
    }

    @Test(timeout = 180_000)
    fun realBridgeSortsMultipleKeysWithFilterWeightAndHistory() {
        val file = File.createTempFile("platform-sort-", ".csv", InstrumentationRegistry.getInstrumentation().targetContext.cacheDir)
        try {
            file.writeText("group,score,marker,freq\nB,4,0,1\nA,2,1,2\nA,2,2,3\nB,,3,4\n,3,4,5\nA,99,5,6\nA,5,6,7\n,,7,8\n")
            requireNotNull(EngineGatewayLoader.load()).newSession().use { session ->
                val id = JSONObject(session.datasetOpen(file.absolutePath, "csv", "{}")).getString("dataset_id")
                fun apply(op: String) = JSONObject(session.datasetApply(id, op))
                fun rows() = JSONObject(session.datasetRows(id, 0, 8, intArrayOf(0, 1, 2, 3)))
                apply("""{"op":"set_user_missing","column":"score","values":[99]}""")
                apply("""{"op":"filter","column":"marker","comparison":"gte","value":2}""")
                val info = apply("""{"op":"weight","column":"freq"}""")
                val request = JSONObject().put("contract", "1.0").put("method_id", "general.descriptives.summary")
                    .put("dataset_id", id).put("profile", "neutral")
                    .put("roles", JSONObject().put("variables", JSONArray().put("marker")))
                    .put("options", JSONObject()).put("seed", 15)
                fun check(expected: List<Int>) {
                    val window = rows()
                    val cols = window.getJSONArray("columns")
                    val markers = cols.getJSONObject(2).getJSONArray("values")
                    val weights = cols.getJSONObject(3).getJSONArray("values")
                    val scores = cols.getJSONObject(1).getJSONArray("values")
                    val missing = cols.getJSONObject(1).getJSONArray("user_missing_flags")
                    val groups = cols.getJSONObject(0).getJSONArray("values")
                    val sourceGroups = listOf("B", "A", "A", "B", null, "A", "A", null)
                    val sourceScores = listOf(4, 2, 2, null, 3, 99, 5, null)
                    expected.forEachIndexed { i, row ->
                        assertEquals(row, markers.getInt(i))
                        assertEquals(row + 1, weights.getInt(i))
                        if (sourceGroups[row] == null) assertTrue(groups.isNull(i)) else assertEquals(sourceGroups[row], groups.getString(i))
                        if (sourceScores[row] == null) assertTrue(scores.isNull(i)) else assertEquals(sourceScores[row], scores.getInt(i))
                        assertEquals(row == 5, missing.getBoolean(i))
                    }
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
                                    val cols2 = table.getJSONArray("columns")
                                    val index = (0 until cols2.length()).associateBy { cols2.getJSONObject(it).getString("key") }
                                    val data = table.getJSONArray("rows")
                                    assertEquals(1, data.length())
                                    val row = data.getJSONArray(0)
                                    assertEquals("marker", row.getString(index.getValue("variable")))
                                    // Filter marker >=2; replicate IDs with frequencies ID+1.
                                    assertEquals(33.0, row.getDouble(index.getValue("n")), 0.0)
                                    assertEquals(166.0 / 33.0, row.getDouble(index.getValue("mean")), 1e-10)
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
                val before = rows()
                try {
                    session.datasetApply(id, """{"op":"sort_by","keys":[{"column":"group","direction":"asc"},{"column":"group","direction":"desc"}]}""")
                    throw AssertionError("duplicate sort key accepted")
                } catch (error: EngineException) {
                    assertEquals("E_INVALID_REQUEST", JSONObject(error.errorJson).getString("code"))
                }
                assertEquals(info.getLong("revision"), rows().getLong("revision"))
                assertEquals(before.toString(), rows().toString())
                check(listOf(0, 1, 2, 3, 4, 5, 6, 7))
                val sorted = apply("""{"op":"sort_by","keys":[{"column":"group","direction":"asc"},{"column":"score","direction":"desc"}]}""")
                assertTrue(sorted.getBoolean("filter_active"))
                assertEquals(3, sorted.getInt("weight_col"))
                check(listOf(6, 1, 2, 5, 0, 3, 4, 7))
                JSONObject(session.datasetUndo(id))
                check(listOf(0, 1, 2, 3, 4, 5, 6, 7))
                JSONObject(session.datasetRedo(id))
                check(listOf(6, 1, 2, 5, 0, 3, 4, 7))
                apply("""{"op":"sort_by","keys":[{"column":"group","direction":"desc"},{"column":"score","direction":"asc"}]}""")
                check(listOf(0, 3, 1, 2, 6, 5, 4, 7))
            }
        } finally { file.delete() }
    }

    @Test(timeout = 180_000)
    fun realBridgeProfilesAndExportsGoldenV1Shapes() {
        val context = InstrumentationRegistry.getInstrumentation().targetContext
        val file = File.createTempFile("platform-profile-", ".csv", context.cacheDir)
        try {
            file.writeText("score,group\n1,red\n,blue\n3,red\n99,\n")
            requireNotNull(EngineGatewayLoader.load()).newSession().use { session ->
                val id = JSONObject(session.datasetOpen(file.absolutePath, "csv", "{}")).getString("dataset_id")
                session.datasetApply(id, """{"op":"set_user_missing","column":"score","values":[99]}""")
                session.datasetApply(id, """{"op":"set_user_missing","column":"group","values":["blue"]}""")
                val before = session.datasetRows(id, 0, 4, intArrayOf())

                val score = JSONObject(session.datasetColumnProfile(id, 0))
                assertEquals(id, score.getString("dataset_id"))
                assertEquals("score", score.getString("column"))
                assertEquals(2, score.getInt("missing_count"))
                assertEquals(2, score.getInt("n_unique"))
                val stats = score.getJSONObject("stats")
                assertEquals(2, stats.getInt("n"))
                assertEquals(2, stats.getInt("missing"))
                assertEquals(2.0, stats.getDouble("mean"), 1e-10)
                assertEquals(Math.sqrt(2.0), stats.getDouble("sample_std_dev"), 1e-10)
                assertEquals(1.0, stats.getDouble("standard_error_mean"), 1e-10)
                assertEquals(1.0, stats.getDouble("min"), 1e-10)
                assertEquals(1.5, stats.getDouble("q1"), 1e-10)
                assertEquals(2.0, stats.getDouble("median"), 1e-10)
                assertEquals(2.5, stats.getDouble("q3"), 1e-10)
                assertEquals(3.0, stats.getDouble("max"), 1e-10)
                assertEquals(1.0, stats.getDouble("iqr"), 1e-10)
                val bins = score.getJSONArray("sparkline_bins")
                assertEquals(8, bins.length())
                assertEquals(1, bins.getInt(0))
                assertEquals(1, bins.getInt(7))

                val group = JSONObject(session.datasetColumnProfile(id, 1))
                assertEquals(2, group.getInt("missing_count"))
                assertEquals(1, group.getInt("n_unique"))
                assertTrue(group.isNull("stats"))
                val groupBins = group.getJSONArray("sparkline_bins")
                assertEquals(8, groupBins.length())
                for (index in 0 until 8) assertEquals(0, groupBins.getInt(index))

                val table = """{
                    "columns": [
                        {"key":"value","label":"Nilai, Δ","align":"right","format":"text","decimals":0},
                        {"key":"name","label":"東京","align":"left","format":"text","decimals":0}
                    ],
                    "rows": [["a,b","café"],["<script>","x\"y"]]
                }"""
                val expected = mapOf(
                    "csv" to "\"Nilai, Δ\",東京\n\"a,b\",café\n<script>,\"x\"\"y\"\n",
                    "html" to "<table><thead><tr><th>Nilai, Δ</th><th>東京</th></tr></thead><tbody><tr><td>a,b</td><td>café</td></tr><tr><td>&lt;script&gt;</td><td>x&quot;y</td></tr></tbody></table>",
                    "latex_booktabs" to "\\begin{tabular}{rl}\n" +
                        "\\toprule\n" +
                        "Nilai, Δ & 東京 " + "\\\\" + "\n" +
                        "\\midrule\n" +
                        "a,b & café " + "\\\\" + "\n" +
                        "<script> & x\"y " + "\\\\" + "\n" +
                        "\\bottomrule\n" +
                        "\\end{tabular}\n"
                )
                for ((format, content) in expected) {
                    val exported = JSONObject(session.exportTable(table, format))
                    assertEquals(format, exported.getString("format"))
                    assertEquals(content, exported.getString("content"))
                }
                try {
                    session.exportTable(table, "pdf")
                    throw AssertionError("unsupported export format accepted")
                } catch (error: EngineException) {
                    assertEquals("E_FILE_FORMAT_UNSUPPORTED", JSONObject(error.errorJson).getString("code"))
                }
                try {
                    session.exportTable("""{"columns":[{"key":"value"}],"rows":[[1,2]]}""", "csv")
                    throw AssertionError("malformed table accepted")
                } catch (error: EngineException) {
                    assertEquals("E_INVALID_REQUEST", JSONObject(error.errorJson).getString("code"))
                }
                assertEquals(before, session.datasetRows(id, 0, 4, intArrayOf()))
            }
        } finally {
            file.delete()
        }
    }

}
