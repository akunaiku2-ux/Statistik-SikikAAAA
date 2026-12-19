package id.statforge.app

import id.statforge.engine.api.EngineGateway
import id.statforge.engine.api.EngineSession
import java.util.concurrent.Executors
import kotlinx.coroutines.asCoroutineDispatcher
import kotlinx.coroutines.delay
import kotlinx.coroutines.flow.first
import kotlinx.coroutines.runBlocking
import kotlinx.coroutines.withContext
import kotlinx.coroutines.withTimeout
import kotlinx.serialization.json.*
import org.junit.Assert.*
import org.junit.Test

class DatasetWindowControllerTest {
    @Test fun boundsColumnRequestsAndAllowsRowJump() = runBlocking {
        val dispatcher = Executors.newSingleThreadExecutor().asCoroutineDispatcher()
        val fake = FakeEngineGateway()
        val requests = mutableListOf<Pair<Long, List<Int>>>()
        val dataset = buildJsonObject {
            put("dataset_id", "wide"); put("name", "Wide"); put("n_rows", 100_001); put("n_cols", 23); put("revision", 1)
            put("can_undo", false); put("can_redo", false); put("filter_active", false); put("weight_col", JsonNull); put("split_cols", buildJsonArray {})
            put("columns", buildJsonArray { repeat(23) { i -> add(buildJsonObject {
                put("index", i); put("name", "v$i"); put("dtype", "f64"); put("measure", "scale"); put("n_missing", 0)
            }) } })
        }.toString()
        val session = object : EngineSession by fake.session {
            override fun loadSampleDataset(sampleId: String) = dataset
            override fun datasetRows(datasetId: String, offset: Long, limit: Int, cols: IntArray): String {
                requests.add(offset to cols.toList())
                val count = minOf(limit.toLong(), 100_001L - offset).toInt()
                return buildJsonObject {
                    put("dataset_id", datasetId); put("revision", 1); put("offset", offset); put("row_count", count)
                    put("columns", buildJsonArray { cols.forEach { i -> add(buildJsonObject {
                        put("index", i); put("name", "v$i"); put("values", buildJsonArray { repeat(count) { add(JsonPrimitive(it)) } })
                        put("user_missing_flags", buildJsonArray { repeat(count) { add(JsonPrimitive(false)) } })
                    }) } })
                }.toString()
            }
        }
        val gateway = object : EngineGateway by fake {
            override fun newSession() = session
        }
        val c = WorkspaceController(false, dispatcher) { gateway }
        try {
            withContext(dispatcher) { c.start() }; withTimeout(5000) { c.state.first { it.connection == Connection.Ready && !it.busy } }
            withContext(dispatcher) { c.loadSample("wide") }; withTimeout(5000) { c.state.first { it.rows != null && !it.busy } }
            assertEquals(0L to (0..9).toList(), requests.last())
            withContext(dispatcher) { c.showColumns(20) }; withTimeout(5000) { c.state.first { it.columnOffset == 20 && !it.busy } }
            assertEquals(0L to (20..22).toList(), requests.last())
            withContext(dispatcher) { c.showPage(100_000) }; val end = withTimeout(5000) { c.state.first { it.rows?.offset == 100_000L && !it.busy } }
            assertEquals(100_000L to (20..22).toList(), requests.last())
            assertEquals(1, end.rows?.rowCount)
        } finally {
            withContext(dispatcher) { c.close() }; withTimeout(5000) { while (!fake.session.closed) delay(10) }; dispatcher.close()
        }
    }

    @Test fun metadataChangesEvenIfFirstWindowFails() = runBlocking {
        val dispatcher = Executors.newSingleThreadExecutor().asCoroutineDispatcher()
        val fake = FakeEngineGateway()
        val session = object : EngineSession by fake.session {
            override fun loadSampleDataset(sampleId: String): String = fake.session.loadSampleDataset("sample.test").replace("test-dataset", if (sampleId == "new") "new-dataset" else "test-dataset")
            override fun datasetRows(datasetId: String, offset: Long, limit: Int, cols: IntArray): String {
                if (datasetId == "new-dataset") throw IllegalStateException("unavailable")
                return fake.session.datasetRows(datasetId, offset, limit, cols)
            }
        }
        val gateway = object : EngineGateway by fake {
            override fun newSession() = session
        }
        val c = WorkspaceController(false, dispatcher) { gateway }
        try {
            withContext(dispatcher) { c.start() }; withTimeout(5000) { c.state.first { it.connection == Connection.Ready && !it.busy } }
            withContext(dispatcher) { c.loadSample("old") }; withTimeout(5000) { c.state.first { it.rows != null && !it.busy } }
            withContext(dispatcher) { c.loadSample("new") }; val failed = withTimeout(5000) { c.state.first { it.error != null && !it.busy } }
            assertEquals("new-dataset", failed.dataset?.datasetId)
            assertNull(failed.rows)
            assertNull(failed.form)
            assertNull(failed.result)
        } finally {
            withContext(dispatcher) { c.close() }; withTimeout(5000) { while (!fake.session.closed) delay(10) }; dispatcher.close()
        }
    }
    @Test fun failedUndoInvalidatesPossiblyStaleDatasetInsteadOfUsingOldRevision() = runBlocking {
        val dispatcher = Executors.newSingleThreadExecutor().asCoroutineDispatcher()
        val fake = FakeEngineGateway()
        val session = object : EngineSession by fake.session {
            override fun loadSampleDataset(sampleId: String) = fake.session.loadSampleDataset(sampleId).replace("\"can_undo\":false", "\"can_undo\":true")
            override fun datasetUndo(datasetId: String) = """{"unexpected":"response after engine mutation"}"""
        }
        val gateway = object : EngineGateway by fake {
            override fun newSession() = session
        }
        val c = WorkspaceController(false, dispatcher) { gateway }
        try {
            withContext(dispatcher) { c.start() }; withTimeout(5000) { c.state.first { it.connection == Connection.Ready && !it.busy } }
            withContext(dispatcher) { c.loadSample("sample.test") }; withTimeout(5000) { c.state.first { it.rows != null && !it.busy } }
            withContext(dispatcher) { c.undo() }
            val failed = withTimeout(5000) { c.state.first { it.error != null && !it.busy } }
            assertNull(failed.dataset)
            assertNull(failed.rows)
            assertNull(failed.form)
            assertNull(failed.result)
            assertEquals("The dataset state is uncertain; reopen the dataset.", failed.notice)
        } finally {
            withContext(dispatcher) { c.close() }; withTimeout(5000) { while (!fake.session.closed) delay(10) }; dispatcher.close()
        }
    }

    @Test fun failedSampleReplacementInvalidatesOldDataset() = runBlocking {
        for (malformed in listOf(false, true)) {
            val dispatcher = Executors.newSingleThreadExecutor().asCoroutineDispatcher()
            val fake = FakeEngineGateway()
            val session = object : EngineSession by fake.session {
                override fun loadSampleDataset(sampleId: String): String {
                    if (sampleId == "sample.test") return fake.session.loadSampleDataset(sampleId)
                    if (malformed) return """{"unexpected":"committed but unreadable"}"""
                    throw IllegalStateException("response lost after engine call")
                }
            }
            val gateway = object : EngineGateway by fake { override fun newSession() = session }
            val c = WorkspaceController(false, dispatcher) { gateway }
            try {
                withContext(dispatcher) { c.start() }
                withTimeout(5000) { c.state.first { it.connection == Connection.Ready && !it.busy } }
                withContext(dispatcher) { c.loadSample("sample.test") }
                withTimeout(5000) { c.state.first { it.rows != null && !it.busy } }
                withContext(dispatcher) { c.loadSample("replacement") }
                val failed = withTimeout(5000) { c.state.first { it.error != null && !it.busy } }
                assertNull(failed.dataset); assertNull(failed.rows); assertNull(failed.sampleId)
                assertNull(failed.form); assertNull(failed.result)
                assertEquals("The dataset state is uncertain; reopen the dataset.", failed.notice)
            } finally {
                withContext(dispatcher) { c.close() }
                withTimeout(5000) { while (!fake.session.closed) delay(10) }
                dispatcher.close()
            }
        }
    }

    @Test fun changeMeasureUsesSnapshotAndRefreshesOnlyAfterVerifiedMutation() = runBlocking {
        val dispatcher = Executors.newSingleThreadExecutor().asCoroutineDispatcher()
        val fake = FakeEngineGateway()
        var calls = 0
        var revision = 1
        var mode = "ok"
        val session = object : EngineSession by fake.session {
            override fun datasetApply(datasetId: String, opJson: String): String {
                calls++
                val operation = Json.parseToJsonElement(opJson).jsonObject
                assertEquals("set_measure", operation.getValue("op").jsonPrimitive.content)
                assertEquals("score", operation.getValue("column").jsonPrimitive.content)
                assertEquals("ordinal", operation.getValue("measure").jsonPrimitive.content)
                if (mode == "malformed") return "{}"
                revision = 2
                return fake.session.loadSampleDataset("sample.test")
                    .replace("\"revision\":1", "\"revision\":2")
                    .replace("\"can_undo\":false", "\"can_undo\":true")
                    .replace("\"measure\":\"scale\"", "\"measure\":\"ordinal\"")
            }
            override fun datasetRows(datasetId: String, offset: Long, limit: Int, cols: IntArray): String =
                fake.session.datasetRows(datasetId, offset, limit, cols).replace("\"revision\":1", "\"revision\":$revision")
        }
        val gateway = object : EngineGateway by fake { override fun newSession() = session }
        val c = WorkspaceController(false, dispatcher) { gateway }
        try {
            withContext(dispatcher) { c.start() }; withTimeout(5000) { c.state.first { it.connection == Connection.Ready && !it.busy } }
            withContext(dispatcher) { c.loadSample("sample.test") }; withTimeout(5000) { c.state.first { it.rows != null && !it.busy } }
            withContext(dispatcher) { c.changeMeasure("test-dataset", 0, "score", "ordinal") }
            val stale = withTimeout(5000) { c.state.first { it.error != null && !it.busy } }
            assertEquals(0, calls); assertEquals(1L, stale.dataset?.revision)
            withContext(dispatcher) { c.changeMeasure("test-dataset", 1, "score", "ordinal") }
            val changed = withTimeout(5000) { c.state.first { it.dataset?.revision == 2L && !it.busy } }
            assertEquals(1, calls); assertEquals("ordinal", changed.dataset?.columns?.single()?.measure)
            assertTrue(changed.dataset!!.canUndo); assertEquals(2L, changed.rows?.revision)
            assertNull(changed.form); assertNull(changed.result)
            // Another attempt is allowed only against the new snapshot; malformed replies invalidate it.
            revision = 1
            withContext(dispatcher) { c.loadSample("sample.test") }; withTimeout(5000) { c.state.first { it.dataset?.revision == 1L && !it.busy } }
            mode = "malformed"
            withContext(dispatcher) { c.changeMeasure("test-dataset", 1, "score", "ordinal") }
            val failed = withTimeout(5000) { c.state.first { it.error != null && !it.busy } }
            assertEquals(2, calls); assertNull(failed.dataset); assertNull(failed.rows)
        } finally {
            withContext(dispatcher) { c.close() }; withTimeout(5000) { while (!fake.session.closed) delay(10) }; dispatcher.close()
        }
    }

    @Test fun renameRequiresValidNameAndSnapshotAndChecksEngineResponse() = runBlocking {
        val dispatcher = Executors.newSingleThreadExecutor().asCoroutineDispatcher()
        val fake = FakeEngineGateway()
        var calls = 0
        var renamed = false
        var wrongRevision = false
        val session = object : EngineSession by fake.session {
            override fun datasetApply(datasetId: String, opJson: String): String {
                calls++
                val operation = Json.parseToJsonElement(opJson).jsonObject
                assertEquals("rename", operation.getValue("op").jsonPrimitive.content)
                assertEquals("score", operation.getValue("column").jsonPrimitive.content)
                assertEquals("new score", operation.getValue("new_name").jsonPrimitive.content)
                renamed = true
                if (wrongRevision) return fake.session.loadSampleDataset("sample.test")
                return fake.session.loadSampleDataset("sample.test")
                    .replace("\"revision\":1", "\"revision\":2")
                    .replace("\"can_undo\":false", "\"can_undo\":true")
                    .replace("\"name\":\"score\"", "\"name\":\"new score\"")
            }
            override fun datasetRows(datasetId: String, offset: Long, limit: Int, cols: IntArray): String {
                val original = fake.session.datasetRows(datasetId, offset, limit, cols)
                return if (!renamed) original else original.replace("\"revision\":1", "\"revision\":2")
                    .replace("\"name\":\"score\"", "\"name\":\"new score\"")
            }
        }
        val gateway = object : EngineGateway by fake { override fun newSession() = session }
        val c = WorkspaceController(false, dispatcher) { gateway }
        try {
            withContext(dispatcher) { c.start() }; withTimeout(5000) { c.state.first { it.connection == Connection.Ready && !it.busy } }
            withContext(dispatcher) { c.loadSample("sample.test") }; withTimeout(5000) { c.state.first { it.rows != null && !it.busy } }
            withContext(dispatcher) { c.renameColumn("test-dataset", 0, "score", "new score") }
            withTimeout(5000) { c.state.first { it.error != null && !it.busy } }
            assertEquals(0, calls); assertEquals("score", c.state.value.dataset?.columns?.single()?.name)
            withContext(dispatcher) { c.renameColumn("test-dataset", 1, "score", " score ") }
            withTimeout(5000) { c.state.first { it.error != null && !it.busy } }
            assertEquals(0, calls)
            withContext(dispatcher) { c.renameColumn("test-dataset", 1, "score", "new score") }
            val changed = withTimeout(5000) { c.state.first { it.dataset?.revision == 2L && !it.busy } }
            assertEquals(1, calls); assertEquals("new score", changed.dataset?.columns?.single()?.name)
            assertEquals("new score", changed.rows?.columns?.single()?.name)
            assertTrue(changed.dataset!!.canUndo); assertNull(changed.result); assertNull(changed.form)
            renamed = false
            withContext(dispatcher) { c.loadSample("sample.test") }
            withTimeout(5000) { c.state.first { it.dataset?.revision == 1L && !it.busy } }
            wrongRevision = true
            withContext(dispatcher) { c.renameColumn("test-dataset", 1, "score", "new score") }
            val failed = withTimeout(5000) { c.state.first { it.error != null && !it.busy } }
            assertEquals(2, calls); assertNull(failed.dataset); assertNull(failed.rows)
        } finally {
            withContext(dispatcher) { c.close() }; withTimeout(5000) { while (!fake.session.closed) delay(10) }; dispatcher.close()
        }
    }

    @Test fun editCellChecksRevisionTypeAndRefreshesActualEngineValues() = runBlocking {
        val dispatcher = Executors.newSingleThreadExecutor().asCoroutineDispatcher()
        val fake = FakeEngineGateway()
        var calls = 0
        var edited = false
        var filtered = false
        val session = object : EngineSession by fake.session {
            override fun loadSampleDataset(sampleId: String): String = fake.session.loadSampleDataset(sampleId)
                .replace("\"filter_active\":false", "\"filter_active\":$filtered")
            override fun datasetApply(datasetId: String, opJson: String): String {
                calls++
                val op = Json.parseToJsonElement(opJson).jsonObject
                assertEquals("edit_cell", op.getValue("op").jsonPrimitive.content)
                assertEquals("score", op.getValue("column").jsonPrimitive.content)
                assertEquals("1", op.getValue("row").jsonPrimitive.content)
                assertEquals("7.5", op.getValue("value").jsonPrimitive.content)
                edited = true
                return fake.session.loadSampleDataset("sample.test").replace("\"revision\":1", "\"revision\":2")
                    .replace("\"can_undo\":false", "\"can_undo\":true")
            }
            override fun datasetRows(datasetId: String, offset: Long, limit: Int, cols: IntArray): String {
                val original = fake.session.datasetRows(datasetId, offset, limit, cols)
                return if (!edited) original else original.replace("\"revision\":1", "\"revision\":2").replace("[1,3]", "[1,7.5]")
            }
        }
        val gateway = object : EngineGateway by fake { override fun newSession() = session }
        val c = WorkspaceController(false, dispatcher) { gateway }
        try {
            withContext(dispatcher) { c.start() }; withTimeout(5000) { c.state.first { it.connection == Connection.Ready && !it.busy } }
            withContext(dispatcher) { c.loadSample("sample.test") }; withTimeout(5000) { c.state.first { it.rows != null && !it.busy } }
            withContext(dispatcher) { c.editCell("test-dataset", 0, "score", 1, "7.5", false) }
            withTimeout(5000) { c.state.first { it.error != null && !it.busy } }; assertEquals(0, calls)
            withContext(dispatcher) { c.editCell("test-dataset", 1, "score", 1, "NaN", false) }
            withTimeout(5000) { c.state.first { it.error != null && !it.busy } }; assertEquals(0, calls)
            withContext(dispatcher) { c.editCell("test-dataset", 1, "score", 1, "7.5", false) }
            val changed = withTimeout(5000) { c.state.first { it.dataset?.revision == 2L && !it.busy } }
            assertEquals(1, calls); assertEquals("7.5", changed.rows?.columns?.single()?.values?.get(1)?.jsonPrimitive?.content)
            assertTrue(changed.dataset!!.canUndo); assertNull(changed.form); assertNull(changed.result)
            edited = false; filtered = true
            withContext(dispatcher) { c.loadSample("sample.test") }
            withTimeout(5000) { c.state.first { it.dataset?.filterActive == true && !it.busy } }
            withContext(dispatcher) { c.editCell("test-dataset", 1, "score", 1, "7.5", false) }
            withTimeout(5000) { c.state.first { it.error != null && !it.busy } }
            assertEquals(1, calls); assertNotNull(c.state.value.dataset)
        } finally {
            withContext(dispatcher) { c.close() }; withTimeout(5000) { while (!fake.session.closed) delay(10) }; dispatcher.close()
        }
    }

    @Test fun dropColumnChecksSnapshotKeepsOneColumnAndRefreshes() = runBlocking {
        val dispatcher = Executors.newSingleThreadExecutor().asCoroutineDispatcher()
        val fake = FakeEngineGateway()
        var calls = 0
        var dropped = false
        fun metadata(): String = buildJsonObject {
            put("dataset_id", "d"); put("name", "D"); put("n_rows", 1); put("n_cols", if (dropped) 1 else 2)
            put("revision", if (dropped) 2 else 1); put("can_undo", dropped); put("can_redo", false); put("filter_active", false)
            put("split_cols", buildJsonArray {}); put("columns", buildJsonArray {
                listOf("a", "b").filter { !dropped || it != "a" }.forEachIndexed { index, name -> add(buildJsonObject {
                    put("index", index); put("name", name); put("dtype", "i64"); put("measure", "scale"); put("n_missing", 0)
                }) }
            })
        }.toString()
        val session = object : EngineSession by fake.session {
            override fun loadSampleDataset(sampleId: String) = metadata()
            override fun datasetApply(datasetId: String, opJson: String): String {
                calls++; val op = Json.parseToJsonElement(opJson).jsonObject
                assertEquals("drop_column", op.getValue("op").jsonPrimitive.content)
                assertEquals("a", op.getValue("column").jsonPrimitive.content)
                dropped = true; return metadata()
            }
            override fun datasetRows(datasetId: String, offset: Long, limit: Int, cols: IntArray): String = buildJsonObject {
                put("dataset_id", "d"); put("revision", if (dropped) 2 else 1); put("offset", offset); put("row_count", 1)
                put("columns", buildJsonArray { cols.forEach { index -> add(buildJsonObject {
                    put("index", index); put("name", if (dropped || index == 1) "b" else "a")
                    put("values", buildJsonArray { add(JsonPrimitive(1)) }); put("user_missing_flags", buildJsonArray { add(JsonPrimitive(false)) })
                }) } })
            }.toString()
        }
        val gateway = object : EngineGateway by fake { override fun newSession() = session }
        val c = WorkspaceController(false, dispatcher) { gateway }
        try {
            withContext(dispatcher) { c.start() }; withTimeout(5000) { c.state.first { it.connection == Connection.Ready && !it.busy } }
            withContext(dispatcher) { c.loadSample("x") }; withTimeout(5000) { c.state.first { it.rows != null && !it.busy } }
            withContext(dispatcher) { c.dropColumn("d", 0, "a") }
            withTimeout(5000) { c.state.first { it.error != null && !it.busy } }; assertEquals(0, calls)
            withContext(dispatcher) { c.dropColumn("d", 1, "a") }
            val changed = withTimeout(5000) { c.state.first { it.dataset?.revision == 2L && !it.busy } }
            assertEquals(1, calls); assertEquals(listOf("b"), changed.dataset?.columns?.map { it.name })
            assertEquals("b", changed.rows?.columns?.single()?.name); assertTrue(changed.dataset!!.canUndo)
            withContext(dispatcher) { c.dropColumn("d", 2, "b") }
            withTimeout(5000) { c.state.first { it.error != null && !it.busy } }; assertEquals(1, calls)
            assertEquals(listOf("b"), c.state.value.dataset?.columns?.map { it.name })
        } finally {
            withContext(dispatcher) { c.close() }; withTimeout(5000) { while (!fake.session.closed) delay(10) }; dispatcher.close()
        }
    }

    @Test fun measureChangeUndoRedoRehydratesVerifiedDatasetAndRows() = runBlocking {
        val dispatcher = Executors.newSingleThreadExecutor().asCoroutineDispatcher()
        val fake = FakeEngineGateway()
        var revision = 1
        var measure = "scale"
        var canUndo = false
        var canRedo = false
        var undoCalls = 0
        var redoCalls = 0
        fun datasetJson(): String = fake.session.loadSampleDataset("sample.test")
            .replace("\"revision\":1", "\"revision\":$revision")
            .replace("\"measure\":\"scale\"", "\"measure\":\"$measure\"")
            .replace("\"can_undo\":false", "\"can_undo\":$canUndo")
            .replace("\"can_redo\":false", "\"can_redo\":$canRedo")
        val session = object : EngineSession by fake.session {
            override fun loadSampleDataset(sampleId: String) = datasetJson()
            override fun datasetApply(datasetId: String, opJson: String): String {
                val operation = Json.parseToJsonElement(opJson).jsonObject
                assertEquals("set_measure", operation.getValue("op").jsonPrimitive.content)
                measure = operation.getValue("measure").jsonPrimitive.content
                revision++
                canUndo = true
                canRedo = false
                return datasetJson()
            }
            override fun datasetUndo(datasetId: String): String {
                undoCalls++
                assertEquals("test-dataset", datasetId)
                check(canUndo)
                measure = "scale"
                revision++
                canUndo = false
                canRedo = true
                return datasetJson()
            }
            override fun datasetRedo(datasetId: String): String {
                redoCalls++
                assertEquals("test-dataset", datasetId)
                check(canRedo)
                measure = "ordinal"
                revision++
                canUndo = true
                canRedo = false
                return datasetJson()
            }
            override fun datasetRows(datasetId: String, offset: Long, limit: Int, cols: IntArray): String =
                fake.session.datasetRows(datasetId, offset, limit, cols)
                    .replace("\"revision\":1", "\"revision\":$revision")
        }
        val gateway = object : EngineGateway by fake { override fun newSession() = session }
        val c = WorkspaceController(false, dispatcher) { gateway }
        try {
            withContext(dispatcher) { c.start() }
            withTimeout(5000) { c.state.first { it.connection == Connection.Ready && !it.busy } }
            withContext(dispatcher) { c.loadSample("sample.test") }
            val initial = withTimeout(5000) { c.state.first { it.dataset?.revision == 1L && it.rows != null && !it.busy } }
            assertEquals("scale", initial.dataset?.columns?.single()?.measure)
            assertFalse(initial.dataset!!.canUndo)
            assertFalse(initial.dataset!!.canRedo)

            withContext(dispatcher) { c.changeMeasure("test-dataset", 1, "score", "ordinal") }
            val changed = withTimeout(5000) { c.state.first { it.dataset?.revision == 2L && it.rows != null && !it.busy } }
            assertEquals("ordinal", changed.dataset?.columns?.single()?.measure)
            assertTrue(changed.dataset!!.canUndo)
            assertFalse(changed.dataset!!.canRedo)
            assertEquals(changed.dataset?.revision, changed.rows?.revision)

            withContext(dispatcher) { c.undo() }
            val undone = withTimeout(5000) { c.state.first { it.dataset?.revision == 3L && it.rows != null && !it.busy } }
            assertEquals("scale", undone.dataset?.columns?.single()?.measure)
            assertFalse(undone.dataset!!.canUndo)
            assertTrue(undone.dataset!!.canRedo)
            assertEquals(undone.dataset?.revision, undone.rows?.revision)
            assertEquals(1, undoCalls)

            withContext(dispatcher) { c.redo() }
            val redone = withTimeout(5000) { c.state.first { it.dataset?.revision == 4L && it.rows != null && !it.busy } }
            assertEquals("ordinal", redone.dataset?.columns?.single()?.measure)
            assertTrue(redone.dataset!!.canUndo)
            assertFalse(redone.dataset!!.canRedo)
            assertEquals(redone.dataset?.revision, redone.rows?.revision)
            assertEquals(1, redoCalls)
        } finally {
            withContext(dispatcher) { c.close() }
            withTimeout(5000) { while (!fake.session.closed) delay(10) }
            dispatcher.close()
        }
    }

    @Test fun historyRejectsForeignOrNonAdvancingDatasetResponses() = runBlocking {
        for (redo in listOf(false, true)) for (foreign in listOf(false, true)) {
            val dispatcher = Executors.newSingleThreadExecutor().asCoroutineDispatcher()
            val fake = FakeEngineGateway()
            val session = object : EngineSession by fake.session {
                override fun loadSampleDataset(sampleId: String) = fake.session.loadSampleDataset(sampleId)
                    .replace("\"can_undo\":false", "\"can_undo\":true")
                    .replace("\"can_redo\":false", "\"can_redo\":true")
                private fun response(): String = fake.session.loadSampleDataset("sample.test").let {
                    if (foreign) it.replace("test-dataset", "other-dataset").replace("\"revision\":1", "\"revision\":2") else it
                }
                override fun datasetUndo(datasetId: String) = response()
                override fun datasetRedo(datasetId: String) = response()
            }
            val gateway = object : EngineGateway by fake { override fun newSession() = session }
            val c = WorkspaceController(false, dispatcher) { gateway }
            try {
                withContext(dispatcher) { c.start() }; withTimeout(5000) { c.state.first { it.connection == Connection.Ready && !it.busy } }
                withContext(dispatcher) { c.loadSample("sample.test") }; withTimeout(5000) { c.state.first { it.rows != null && !it.busy } }
                withContext(dispatcher) { if (redo) c.redo() else c.undo() }
                val failed = withTimeout(5000) { c.state.first { it.error != null && !it.busy } }
                assertNull(failed.dataset); assertNull(failed.rows); assertNull(failed.result)
                assertEquals("The dataset state is uncertain; reopen the dataset.", failed.notice)
            } finally {
                withContext(dispatcher) { c.close() }; withTimeout(5000) { while (!fake.session.closed) delay(10) }; dispatcher.close()
            }
        }
    }

    @Test fun sortUsesEngineOrderingAndRejectsStaleOrFilteredData() = runBlocking {
        val dispatcher = Executors.newSingleThreadExecutor().asCoroutineDispatcher()
        val fake = FakeEngineGateway()
        var calls = 0
        var sorted = false
        var filtered = false
        val session = object : EngineSession by fake.session {
            override fun loadSampleDataset(sampleId: String): String = fake.session.loadSampleDataset(sampleId)
                .replace("\"filter_active\":false", "\"filter_active\":$filtered")
            override fun datasetApply(datasetId: String, opJson: String): String {
                calls++; val op = Json.parseToJsonElement(opJson).jsonObject
                assertEquals("sort", op.getValue("op").jsonPrimitive.content)
                assertEquals("score", op.getValue("column").jsonPrimitive.content)
                assertEquals("asc", op.getValue("direction").jsonPrimitive.content)
                sorted = true
                return fake.session.loadSampleDataset("sample.test").replace("\"revision\":1", "\"revision\":2")
                    .replace("\"can_undo\":false", "\"can_undo\":true")
            }
            override fun datasetRows(datasetId: String, offset: Long, limit: Int, cols: IntArray): String {
                val original = fake.session.datasetRows(datasetId, offset, limit, cols)
                return if (sorted) original.replace("\"revision\":1", "\"revision\":2") else original.replace("[1,3]", "[3,1]")
            }
        }
        val gateway = object : EngineGateway by fake { override fun newSession() = session }
        val c = WorkspaceController(false, dispatcher) { gateway }
        try {
            withContext(dispatcher) { c.start() }; withTimeout(5000) { c.state.first { it.connection == Connection.Ready && !it.busy } }
            withContext(dispatcher) { c.loadSample("sample.test") }; withTimeout(5000) { c.state.first { it.rows != null && !it.busy } }
            withContext(dispatcher) { c.sortRows("test-dataset", 0, "score", "asc") }
            withTimeout(5000) { c.state.first { it.error != null && !it.busy } }; assertEquals(0, calls)
            withContext(dispatcher) { c.sortRows("test-dataset", 1, "score", "asc") }
            val result = withTimeout(5000) { c.state.first { it.dataset?.revision == 2L && !it.busy } }
            assertEquals(1, calls); assertEquals(listOf("1", "3"), result.rows?.columns?.single()?.values?.map { it.jsonPrimitive.content })
            assertTrue(result.dataset!!.canUndo); assertNull(result.form); assertNull(result.result)
            sorted = false; filtered = true
            withContext(dispatcher) { c.loadSample("sample.test") }; withTimeout(5000) { c.state.first { it.dataset?.filterActive == true && !it.busy } }
            withContext(dispatcher) { c.sortRows("test-dataset", 1, "score", "asc") }
            withTimeout(5000) { c.state.first { it.error != null && !it.busy } }; assertEquals(1, calls)
        } finally {
            withContext(dispatcher) { c.close() }; withTimeout(5000) { while (!fake.session.closed) delay(10) }; dispatcher.close()
        }
    }

    @Test fun addMissingCodePreservesDefinitionsAndChecksEngineReply() = runBlocking {
        val dispatcher = Executors.newSingleThreadExecutor().asCoroutineDispatcher()
        val fake = FakeEngineGateway()
        var calls = 0
        var edited = false
        var badResponse = false
        val session = object : EngineSession by fake.session {
            override fun datasetApply(datasetId: String, opJson: String): String {
                calls++; val op = Json.parseToJsonElement(opJson).jsonObject
                assertEquals("set_user_missing", op.getValue("op").jsonPrimitive.content)
                assertEquals("score", op.getValue("column").jsonPrimitive.content)
                assertEquals(listOf("99"), op.getValue("values").jsonArray.map { it.jsonPrimitive.content })
                edited = true
                return fake.session.loadSampleDataset("sample.test").replace("\"revision\":1", "\"revision\":2")
                    .replace("\"can_undo\":false", "\"can_undo\":true")
                    .replace("\"user_missing\":[]", if (badResponse) "\"user_missing\":[100]" else "\"user_missing\":[99.0]")
            }
            override fun datasetRows(datasetId: String, offset: Long, limit: Int, cols: IntArray): String {
                val original = fake.session.datasetRows(datasetId, offset, limit, cols)
                return if (edited) original.replace("\"revision\":1", "\"revision\":2") else original
            }
        }
        val gateway = object : EngineGateway by fake { override fun newSession() = session }
        val c = WorkspaceController(false, dispatcher) { gateway }
        try {
            withContext(dispatcher) { c.start() }; withTimeout(5000) { c.state.first { it.connection == Connection.Ready && !it.busy } }
            withContext(dispatcher) { c.loadSample("sample.test") }; withTimeout(5000) { c.state.first { it.rows != null && !it.busy } }
            withContext(dispatcher) { c.addMissingCode("test-dataset", 0, "score", "99") }
            withTimeout(5000) { c.state.first { it.error != null && !it.busy } }; assertEquals(0, calls)
            withContext(dispatcher) { c.addMissingCode("test-dataset", 1, "score", "99") }
            val changed = withTimeout(5000) { c.state.first { it.dataset?.revision == 2L && !it.busy } }
            assertEquals(1, calls); assertEquals("99.0", changed.dataset?.columns?.single()?.userMissing?.single()?.jsonPrimitive?.content)
            assertTrue(changed.dataset!!.canUndo); assertNull(changed.form); assertNull(changed.result)
            withContext(dispatcher) { c.addMissingCode("test-dataset", 2, "score", "99.0") }
            withTimeout(5000) { c.state.first { it.error != null && !it.busy } }; assertEquals(1, calls)
            edited = false
            withContext(dispatcher) { c.loadSample("sample.test") }; withTimeout(5000) { c.state.first { it.dataset?.revision == 1L && !it.busy } }
            badResponse = true
            withContext(dispatcher) { c.addMissingCode("test-dataset", 1, "score", "99") }
            val failed = withTimeout(5000) { c.state.first { it.error != null && !it.busy } }
            assertEquals(2, calls); assertNull(failed.dataset); assertNull(failed.rows)
        } finally {
            withContext(dispatcher) { c.close() }; withTimeout(5000) { while (!fake.session.closed) delay(10) }; dispatcher.close()
        }
    }

    @Test fun addValueLabelPreservesExistingLabelsAndChecksResponse() = runBlocking {
        val dispatcher = Executors.newSingleThreadExecutor().asCoroutineDispatcher()
        val fake = FakeEngineGateway()
        var calls = 0; var edited = false; var badResponse = false
        val session = object : EngineSession by fake.session {
            override fun loadSampleDataset(sampleId: String) = fake.session.loadSampleDataset(sampleId)
                .replace("\"value_labels\":{}", "\"value_labels\":{\"1\":\"One\"}")
            override fun datasetApply(datasetId: String, opJson: String): String {
                calls++; val op = Json.parseToJsonElement(opJson).jsonObject
                assertEquals("set_value_labels", op.getValue("op").jsonPrimitive.content)
                assertEquals("score", op.getValue("column").jsonPrimitive.content)
                assertEquals("One", op.getValue("labels").jsonObject.getValue("1").jsonPrimitive.content)
                assertEquals("Two", op.getValue("labels").jsonObject.getValue("2").jsonPrimitive.content)
                edited = true
                return loadSampleDataset("sample.test").replace("\"revision\":1", "\"revision\":2")
                    .replace("\"can_undo\":false", "\"can_undo\":true")
                    .replace("\"value_labels\":{\"1\":\"One\"}", if (badResponse) "\"value_labels\":{}" else "\"value_labels\":{\"1\":\"One\",\"2\":\"Two\"}")
            }
            override fun datasetRows(datasetId: String, offset: Long, limit: Int, cols: IntArray): String {
                val original = fake.session.datasetRows(datasetId, offset, limit, cols)
                return if (edited) original.replace("\"revision\":1", "\"revision\":2") else original
            }
        }
        val gateway = object : EngineGateway by fake { override fun newSession() = session }
        val c = WorkspaceController(false, dispatcher) { gateway }
        try {
            withContext(dispatcher) { c.start() }; withTimeout(5000) { c.state.first { it.connection == Connection.Ready && !it.busy } }
            withContext(dispatcher) { c.loadSample("sample.test") }; withTimeout(5000) { c.state.first { it.rows != null && !it.busy } }
            withContext(dispatcher) { c.addValueLabel("test-dataset", 0, "score", "2", "Two") }
            withTimeout(5000) { c.state.first { it.error != null && !it.busy } }; assertEquals(0, calls)
            withContext(dispatcher) { c.addValueLabel("test-dataset", 1, "score", "2", "Two") }
            val changed = withTimeout(5000) { c.state.first { it.dataset?.revision == 2L && !it.busy } }
            assertEquals(1, calls); assertEquals(mapOf("1" to "One", "2" to "Two"), changed.dataset?.columns?.single()?.valueLabels)
            assertTrue(changed.dataset!!.canUndo); assertNull(changed.form); assertNull(changed.result)
            withContext(dispatcher) { c.addValueLabel("test-dataset", 2, "score", "1", "Other") }
            withTimeout(5000) { c.state.first { it.error != null && !it.busy } }; assertEquals(1, calls)
            edited = false
            withContext(dispatcher) { c.loadSample("sample.test") }; withTimeout(5000) { c.state.first { it.dataset?.revision == 1L && !it.busy } }
            badResponse = true
            withContext(dispatcher) { c.addValueLabel("test-dataset", 1, "score", "2", "Two") }
            val failed = withTimeout(5000) { c.state.first { it.error != null && !it.busy } }
            assertEquals(2, calls); assertNull(failed.dataset); assertNull(failed.rows)
        } finally {
            withContext(dispatcher) { c.close() }; withTimeout(5000) { while (!fake.session.closed) delay(10) }; dispatcher.close()
        }
    }

    @Test fun removeMissingCodeChecksSnapshotAndPreservesOtherDefinitions() = runBlocking {
        val dispatcher = Executors.newSingleThreadExecutor().asCoroutineDispatcher()
        val fake = FakeEngineGateway()
        var calls = 0; var edited = false; var malformed = false
        val session = object : EngineSession by fake.session {
            override fun loadSampleDataset(sampleId: String) = fake.session.loadSampleDataset(sampleId)
                .replace("\"user_missing\":[]", if (malformed) "\"user_missing\":[99,{\"range\":2}]" else "\"user_missing\":[99,-1]")
            override fun datasetApply(datasetId: String, opJson: String): String {
                calls++; val op = Json.parseToJsonElement(opJson).jsonObject
                assertEquals("set_user_missing", op.getValue("op").jsonPrimitive.content)
                assertEquals("score", op.getValue("column").jsonPrimitive.content)
                assertEquals(listOf("-1"), op.getValue("values").jsonArray.map { it.jsonPrimitive.content })
                edited = true
                return loadSampleDataset("sample.test").replace("\"revision\":1", "\"revision\":2")
                    .replace("\"user_missing\":[99,-1]", "\"user_missing\":[-1.0]")
                    .replace("\"can_undo\":false", "\"can_undo\":true")
            }
            override fun datasetRows(datasetId: String, offset: Long, limit: Int, cols: IntArray): String {
                val original = fake.session.datasetRows(datasetId, offset, limit, cols)
                return if (edited) original.replace("\"revision\":1", "\"revision\":2") else original
            }
        }
        val gateway = object : EngineGateway by fake { override fun newSession() = session }
        val c = WorkspaceController(false, dispatcher) { gateway }
        try {
            withContext(dispatcher) { c.start() }; withTimeout(5000) { c.state.first { it.connection == Connection.Ready && !it.busy } }
            withContext(dispatcher) { c.loadSample("sample.test") }; withTimeout(5000) { c.state.first { it.rows != null && !it.busy } }
            withContext(dispatcher) { c.removeMissingCode("test-dataset", 0, "score", 0) }
            withTimeout(5000) { c.state.first { it.error != null && !it.busy } }; assertEquals(0, calls)
            withContext(dispatcher) { c.removeMissingCode("test-dataset", 1, "score", 0) }
            val changed = withTimeout(5000) { c.state.first { it.dataset?.revision == 2L && !it.busy } }
            assertEquals(1, calls); assertEquals("-1.0", changed.dataset?.columns?.single()?.userMissing?.single()?.jsonPrimitive?.content)
            assertTrue(changed.dataset!!.canUndo); assertNull(changed.form); assertNull(changed.result)
            edited = false; malformed = true
            withContext(dispatcher) { c.loadSample("sample.test") }; withTimeout(5000) { c.state.first { it.dataset?.revision == 1L && !it.busy } }
            withContext(dispatcher) { c.removeMissingCode("test-dataset", 1, "score", 0) }
            val rejected = withTimeout(5000) { c.state.first { it.error != null && !it.busy } }
            assertEquals(1, calls); assertNotNull(rejected.dataset)
        } finally {
            withContext(dispatcher) { c.close() }; withTimeout(5000) { while (!fake.session.closed) delay(10) }; dispatcher.close()
        }
    }

    @Test fun editAndRemoveValueLabelsKeepOtherEntriesAndRejectStaleRequests() = runBlocking {
        val dispatcher = Executors.newSingleThreadExecutor().asCoroutineDispatcher()
        val fake = FakeEngineGateway()
        var calls = 0; var revision = 1
        var labels = mapOf("1" to "One", "2" to "Two")
        val session = object : EngineSession by fake.session {
            private fun metadata(): String {
                val labelJson = JsonObject(labels.mapValues { JsonPrimitive(it.value) }).toString()
                return fake.session.loadSampleDataset("sample.test").replace("\"revision\":1", "\"revision\":$revision")
                    .replace("\"value_labels\":{}", "\"value_labels\":$labelJson")
            }
            override fun loadSampleDataset(sampleId: String) = metadata()
            override fun datasetApply(datasetId: String, opJson: String): String {
                calls++; val op = Json.parseToJsonElement(opJson).jsonObject
                assertEquals("set_value_labels", op.getValue("op").jsonPrimitive.content)
                labels = op.getValue("labels").jsonObject.mapValues { it.value.jsonPrimitive.content }
                if (calls == 1) assertEquals(mapOf("1" to "First", "2" to "Two"), labels)
                if (calls == 2) assertEquals(mapOf("2" to "Two"), labels)
                revision++; return metadata()
            }
            override fun datasetRows(datasetId: String, offset: Long, limit: Int, cols: IntArray): String =
                fake.session.datasetRows(datasetId, offset, limit, cols).replace("\"revision\":1", "\"revision\":$revision")
        }
        val gateway = object : EngineGateway by fake { override fun newSession() = session }
        val c = WorkspaceController(false, dispatcher) { gateway }
        try {
            withContext(dispatcher) { c.start() }; withTimeout(5000) { c.state.first { it.connection == Connection.Ready && !it.busy } }
            withContext(dispatcher) { c.loadSample("sample.test") }; withTimeout(5000) { c.state.first { it.rows != null && !it.busy } }
            withContext(dispatcher) { c.updateValueLabel("test-dataset", 0, "score", "1", "First") }
            withTimeout(5000) { c.state.first { it.error != null && !it.busy } }; assertEquals(0, calls)
            withContext(dispatcher) { c.updateValueLabel("test-dataset", 1, "score", "1", "First") }
            val changed = withTimeout(5000) { c.state.first { it.dataset?.revision == 2L && !it.busy } }
            assertEquals(mapOf("1" to "First", "2" to "Two"), changed.dataset?.columns?.single()?.valueLabels)
            withContext(dispatcher) { c.updateValueLabel("test-dataset", 2, "score", "1", null) }
            val removed = withTimeout(5000) { c.state.first { it.dataset?.revision == 3L && !it.busy } }
            assertEquals(2, calls); assertEquals(mapOf("2" to "Two"), removed.dataset?.columns?.single()?.valueLabels)
            assertNull(removed.form); assertNull(removed.result)
            withContext(dispatcher) { c.updateValueLabel("test-dataset", 3, "score", "1", null) }
            withTimeout(5000) { c.state.first { it.error != null && !it.busy } }; assertEquals(2, calls)
        } finally {
            withContext(dispatcher) { c.close() }; withTimeout(5000) { while (!fake.session.closed) delay(10) }; dispatcher.close()
        }
    }

}
