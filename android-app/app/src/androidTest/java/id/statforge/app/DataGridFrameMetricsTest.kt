package id.statforge.app

import android.os.Build
import android.os.Handler
import android.os.HandlerThread
import android.view.FrameMetrics
import android.view.Window
import androidx.activity.ComponentActivity
import androidx.compose.runtime.mutableStateOf
import androidx.compose.ui.test.hasTestTag
import androidx.compose.ui.test.junit4.createAndroidComposeRule
import androidx.compose.ui.test.onNodeWithTag
import androidx.compose.ui.test.performScrollToNode
import androidx.compose.ui.test.performTouchInput
import androidx.compose.ui.test.swipeDown
import androidx.compose.ui.test.swipeUp
import androidx.test.ext.junit.runners.AndroidJUnit4
import id.statforge.engine.api.DatasetColumn
import id.statforge.engine.api.DatasetInfo
import id.statforge.engine.api.RowsWindow
import id.statforge.engine.api.WindowColumn
import kotlinx.serialization.json.JsonPrimitive
import org.junit.Assert.assertTrue
import org.junit.Rule
import org.junit.Test
import org.junit.runner.RunWith
import java.util.concurrent.CopyOnWriteArrayList
import java.util.concurrent.TimeUnit

/** Diagnostic only: records Android frame durations while the bounded Data grid is scrolled. */
@RunWith(AndroidJUnit4::class)
class DataGridFrameMetricsTest {
    @get:Rule val compose = createAndroidComposeRule<ComponentActivity>()

    @Test fun reportsFrameTimingForAWindowedGridScroll() {
        val frameDurationsNanos = CopyOnWriteArrayList<Long>()
        val handlerThread = HandlerThread("statforge-grid-frame-metrics").apply { start() }
        val activity = compose.activity
        val listener = Window.OnFrameMetricsAvailableListener { _, metrics, _ ->
            metrics.getMetric(FrameMetrics.TOTAL_DURATION)
                .takeIf { it > 0L }
                ?.let(frameDurationsNanos::add)
        }
        val controller = WorkspaceController(false) { null }
        activity.window.addOnFrameMetricsAvailableListener(listener, Handler(handlerThread.looper))
        try {
            val columns = (0 until 30).map { index ->
                DatasetColumn(index, "v$index", dtype = "f64", measure = "scale", missingCount = 0)
            }
            val dataset = DatasetInfo(
                datasetId = "grid-performance-diagnostic",
                name = "Synthetic 100k × 30",
                rowCount = 100_001,
                columnCount = 30,
                revision = 1,
                canUndo = false,
                canRedo = false,
                filterActive = false,
                splitColumns = emptyList(),
                columns = columns,
            )
            val rows = RowsWindow(
                datasetId = dataset.datasetId,
                revision = dataset.revision,
                offset = 0,
                rowCount = 50,
                columns = (0 until 10).map { index ->
                    WindowColumn(
                        index = index,
                        name = "v$index",
                        values = List(50) { JsonPrimitive(it) },
                        userMissingFlags = List(50) { false },
                    )
                },
            )
            val state = mutableStateOf(
                WorkspaceState(connection = Connection.Ready, dataset = dataset, rows = rows),
            )
            compose.setContent {
                StatForgeTheme { StatForgeScreen(state.value, controller, indonesian = false) }
            }
            compose.onNodeWithTag("data_list").performScrollToNode(hasTestTag("data_cell_0_49"))
            repeat(4) {
                compose.onNodeWithTag("data_list").performTouchInput { swipeUp() }
                compose.onNodeWithTag("data_list").performTouchInput { swipeDown() }
            }
            compose.waitForIdle()
            // Give Window's asynchronous frame-metrics callback time to deliver its queue.
            Thread.sleep(250)

            val sorted = frameDurationsNanos.sorted()
            assertTrue("Expected frame timing samples from the Data grid", sorted.size >= 10)
            val p50Millis = sorted[sorted.size / 2] / 1_000_000.0
            val p95Millis = sorted[((sorted.size - 1) * 95) / 100] / 1_000_000.0
            val maxMillis = sorted.last() / 1_000_000.0
            val configuredRefreshHz = if (Build.VERSION.SDK_INT >= Build.VERSION_CODES.R) {
                activity.display?.refreshRate ?: 0f
            } else {
                @Suppress("DEPRECATION") activity.windowManager.defaultDisplay.refreshRate
            }
            println(
                "STATFORGE_GRID_FRAME_METRICS samples=${sorted.size} " +
                    "configured_refresh_hz=$configuredRefreshHz " +
                    "total_duration_p50_ms=$p50Millis total_duration_p95_ms=$p95Millis " +
                    "total_duration_max_ms=$maxMillis",
            )
        } finally {
            activity.window.removeOnFrameMetricsAvailableListener(listener)
            handlerThread.quitSafely()
            handlerThread.join(TimeUnit.SECONDS.toMillis(2))
            compose.runOnIdle { controller.close() }
        }
    }
}
