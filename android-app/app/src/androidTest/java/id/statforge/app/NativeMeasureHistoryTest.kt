package id.statforge.app

import androidx.test.ext.junit.runners.AndroidJUnit4
import androidx.test.platform.app.InstrumentationRegistry
import id.statforge.engine.api.EngineGatewayLoader
import java.io.File
import org.json.JSONObject
import org.junit.Assert.assertEquals
import org.junit.Assert.assertTrue
import org.junit.Test
import org.junit.runner.RunWith

/** Exercises measurement metadata history through the APK's real JNI engine, without a fake gateway. */
@RunWith(AndroidJUnit4::class)
class NativeMeasureHistoryTest {
    @Test(timeout = 180_000)
    fun realBridgeSetMeasureUndoRedoRestoresMetadataAndPreservesRows() {
        val file = File.createTempFile(
            "statforge-measure-history-",
            ".csv",
            InstrumentationRegistry.getInstrumentation().targetContext.cacheDir,
        )
        try {
            file.writeText("score\n1\n3\n")
            val gateway = requireNotNull(EngineGatewayLoader.load()) {
                "NativeEngineGateway must be packaged in this instrumentation APK"
            }
            gateway.newSession().use { session ->
                val opened = JSONObject(session.datasetOpen(file.absolutePath, "csv", "{}"))
                val datasetId = opened.getString("dataset_id")
                val score = (0 until opened.getJSONArray("columns").length())
                    .map { opened.getJSONArray("columns").getJSONObject(it) }
                    .single { it.getString("name") == "score" }
                val columnIndex = score.getInt("index")
                val originalMeasure = score.getString("measure")
                val nextMeasure = if (originalMeasure == "ordinal") "scale" else "ordinal"
                val initialRevision = opened.getLong("revision")

                fun rows(): JSONObject = JSONObject(
                    session.datasetRows(datasetId, 0, 2, intArrayOf(columnIndex)),
                )
                fun scoreColumn(window: JSONObject): JSONObject =
                    window.getJSONArray("columns").getJSONObject(0)

                val initialRows = rows()
                val originalValues = scoreColumn(initialRows).getJSONArray("values").toString()
                val originalMissingFlags = scoreColumn(initialRows).getJSONArray("user_missing_flags").toString()

                val changed = JSONObject(
                    session.datasetApply(
                        datasetId,
                        JSONObject()
                            .put("op", "set_measure")
                            .put("column", "score")
                            .put("measure", nextMeasure)
                            .toString(),
                    ),
                )
                assertEquals(nextMeasure, changed.getJSONArray("columns").getJSONObject(0).getString("measure"))
                assertTrue("set_measure must advance revision", changed.getLong("revision") > initialRevision)
                assertTrue("set_measure should create undo history", changed.getBoolean("can_undo"))

                val undone = JSONObject(session.datasetUndo(datasetId))
                assertEquals(originalMeasure, undone.getJSONArray("columns").getJSONObject(0).getString("measure"))
                assertTrue("undo must advance revision", undone.getLong("revision") > changed.getLong("revision"))
                assertTrue("undo should enable redo", undone.getBoolean("can_redo"))
                val rowsAfterUndo = rows()
                assertEquals(undone.getLong("revision"), rowsAfterUndo.getLong("revision"))
                assertEquals(originalValues, scoreColumn(rowsAfterUndo).getJSONArray("values").toString())
                assertEquals(originalMissingFlags, scoreColumn(rowsAfterUndo).getJSONArray("user_missing_flags").toString())

                val redone = JSONObject(session.datasetRedo(datasetId))
                assertEquals(nextMeasure, redone.getJSONArray("columns").getJSONObject(0).getString("measure"))
                assertTrue("redo must advance revision", redone.getLong("revision") > undone.getLong("revision"))
                assertTrue("redo should restore undo history", redone.getBoolean("can_undo"))
                val rowsAfterRedo = rows()
                assertEquals(redone.getLong("revision"), rowsAfterRedo.getLong("revision"))
                assertEquals(originalValues, scoreColumn(rowsAfterRedo).getJSONArray("values").toString())
                assertEquals(originalMissingFlags, scoreColumn(rowsAfterRedo).getJSONArray("user_missing_flags").toString())
            }
        } finally {
            file.delete()
        }
    }
}
