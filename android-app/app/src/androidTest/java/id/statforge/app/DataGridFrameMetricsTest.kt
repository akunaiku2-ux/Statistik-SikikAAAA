package id.statforge.app

import android.os.Build
import android.os.Debug
import android.os.Handler
import android.os.HandlerThread
import android.os.SystemClock
import android.util.Log
import android.view.FrameMetrics
import android.view.InputDevice
import android.view.MotionEvent
import android.view.Window
import androidx.activity.ComponentActivity
import androidx.compose.foundation.horizontalScroll
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.height
import androidx.compose.foundation.layout.width
import androidx.compose.foundation.lazy.LazyColumn
import androidx.compose.foundation.lazy.items
import androidx.compose.foundation.rememberScrollState
import androidx.compose.material3.Text
import androidx.compose.runtime.mutableStateOf
import androidx.compose.ui.Modifier
import androidx.compose.ui.test.hasTestTag
import androidx.compose.ui.test.junit4.createAndroidComposeRule
import androidx.compose.ui.test.onNodeWithTag
import androidx.compose.ui.test.performScrollToNode
import androidx.compose.ui.platform.testTag
import androidx.compose.ui.unit.dp
import androidx.test.ext.junit.runners.AndroidJUnit4
import androidx.test.platform.app.InstrumentationRegistry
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

    private fun swipeGridInRealtime(activity: ComponentActivity, up: Boolean) {
        val bounds = compose.onNodeWithTag("data_list").fetchSemanticsNode().boundsInRoot
        val rootLocation = IntArray(2)
        activity.window.decorView.getLocationOnScreen(rootLocation)
        val x = rootLocation[0] + bounds.center.x.toInt()
        val upperY = rootLocation[1] + (bounds.top + bounds.height * 0.35f).toInt()
        val lowerY = rootLocation[1] + (bounds.top + bounds.height * 0.65f).toInt()
        val startY = if (up) lowerY else upperY
        val endY = if (up) upperY else lowerY
        val instrumentation = InstrumentationRegistry.getInstrumentation()
        val downTime = SystemClock.uptimeMillis()

        fun send(action: Int, y: Int, eventTime: Long) {
            val event = MotionEvent.obtain(downTime, eventTime, action, x.toFloat(), y.toFloat(), 0)
            event.source = InputDevice.SOURCE_TOUCHSCREEN
            try {
                check(instrumentation.uiAutomation.injectInputEvent(event, false)) { "Touch event injection failed" }
            } finally {
                event.recycle()
            }
        }

        send(MotionEvent.ACTION_DOWN, startY, downTime)
        repeat(30) { index ->
            val targetEventTime = downTime + (index + 1) * 16L
            val remainingDelay = targetEventTime - SystemClock.uptimeMillis()
            if (remainingDelay > 0L) SystemClock.sleep(remainingDelay)
            val fraction = (index + 1) / 30f
            send(MotionEvent.ACTION_MOVE, (startY + (endY - startY) * fraction).toInt(), targetEventTime)
        }
        val upEventTime = downTime + 31 * 16L
        val remainingDelay = upEventTime - SystemClock.uptimeMillis()
        if (remainingDelay > 0L) SystemClock.sleep(remainingDelay)
        send(MotionEvent.ACTION_UP, endY, upEventTime)
        SystemClock.sleep(150L)
    }

    @Test fun reportsFrameTimingForPlainTableControl() {
        val durationsNanos = CopyOnWriteArrayList<Long>()
        val timestampsNanos = CopyOnWriteArrayList<Long>()
        val droppedReports = java.util.concurrent.atomic.AtomicInteger()
        val handlerThread = HandlerThread("statforge-grid-control-metrics").apply { start() }
        val activity = compose.activity
        val listener = Window.OnFrameMetricsAvailableListener { _, metrics, dropped ->
            metrics.getMetric(FrameMetrics.TOTAL_DURATION).takeIf { it > 0L }?.let(durationsNanos::add)
            val timestamp = if (Build.VERSION.SDK_INT >= Build.VERSION_CODES.S) {
                metrics.getMetric(FrameMetrics.VSYNC_TIMESTAMP).takeIf { it > 0L } ?: System.nanoTime()
            } else {
                System.nanoTime()
            }
            timestampsNanos.add(timestamp)
            if (dropped > 0) droppedReports.addAndGet(dropped)
        }
        var listenerAttached = false
        try {
            val rows = (0 until 50).toList()
            compose.setContent {
                StatForgeTheme {
                    val horizontal = rememberScrollState()
                    LazyColumn(Modifier.fillMaxSize().testTag("data_list")) {
                        items(rows) { index ->
                            Row(Modifier.fillMaxWidth().height(48.dp).testTag("control_row_$index")) {
                                Text((index + 1).toString(), Modifier.width(64.dp))
                                Row(Modifier.weight(1f).horizontalScroll(horizontal)) {
                                    repeat(10) { column -> Text("v$column:$index", Modifier.width(140.dp)) }
                                }
                            }
                        }
                    }
                }
            }
            compose.onNodeWithTag("data_list").performScrollToNode(hasTestTag("control_row_49"))
            compose.waitForIdle()
            val runtime = Runtime.getRuntime()
            val javaHeapBefore = runtime.totalMemory() - runtime.freeMemory()
            val nativeHeapBefore = Debug.getNativeHeapAllocatedSize()
            activity.window.addOnFrameMetricsAvailableListener(listener, Handler(handlerThread.looper))
            listenerAttached = true
            repeat(4) {
                swipeGridInRealtime(activity, up = true)
                swipeGridInRealtime(activity, up = false)
            }
            compose.waitForIdle()
            Thread.sleep(250)

            val sortedDurations = durationsNanos.sorted()
            val sortedTimestamps = timestampsNanos.sorted()
            val intervals = sortedTimestamps.zipWithNext { previous, next -> next - previous }
                .filter { it > 0L }
                .sorted()
            assertTrue("Expected timing samples from the plain table control", sortedDurations.size >= 10)
            assertTrue("Expected timestamp intervals from the plain table control", intervals.size >= 5)
            val durationP50Millis = sortedDurations[sortedDurations.size / 2] / 1_000_000.0
            val durationP95Millis = sortedDurations[((sortedDurations.size - 1) * 95) / 100] / 1_000_000.0
            val durationMaxMillis = sortedDurations.last() / 1_000_000.0
            val intervalP50Nanos = intervals[intervals.size / 2]
            val intervalP95Millis = intervals[((intervals.size - 1) * 95) / 100] / 1_000_000.0
            val estimatedMedianHz = 1_000_000_000.0 / intervalP50Nanos
            @Suppress("DEPRECATION")
            val configuredRefreshHz = if (Build.VERSION.SDK_INT >= Build.VERSION_CODES.R) {
                activity.display?.refreshRate ?: 0f
            } else {
                activity.windowManager.defaultDisplay.refreshRate
            }
            val javaHeapAfter = runtime.totalMemory() - runtime.freeMemory()
            val nativeHeapAfter = Debug.getNativeHeapAllocatedSize()
            val metricsLine =
                "STATFORGE_GRID_CONTROL_METRICS samples=${sortedDurations.size} " +
                    "scroll_driver=ui_automation_60hz_nominal configured_refresh_hz=$configuredRefreshHz " +
                    "estimated_median_frame_hz=$estimatedMedianHz frame_interval_p95_ms=$intervalP95Millis " +
                    "total_duration_p50_ms=$durationP50Millis total_duration_p95_ms=$durationP95Millis " +
                    "total_duration_max_ms=$durationMaxMillis dropped_frame_reports=${droppedReports.get()} " +
                    "java_heap_delta_bytes=${javaHeapAfter - javaHeapBefore} " +
                    "native_heap_delta_bytes=${nativeHeapAfter - nativeHeapBefore}"
            Log.i("StatForgeGridMetrics", metricsLine)
            println(metricsLine)
        } finally {
            if (listenerAttached) activity.window.removeOnFrameMetricsAvailableListener(listener)
            handlerThread.quitSafely()
            handlerThread.join(TimeUnit.SECONDS.toMillis(2))
        }
    }

    @Test fun reportsFrameTimingForAWindowedGridScroll() {
        val frameDurationsNanos = CopyOnWriteArrayList<Long>()
        val frameTimestampsNanos = CopyOnWriteArrayList<Long>()
        val droppedFrameReports = java.util.concurrent.atomic.AtomicInteger()
        val handlerThread = HandlerThread("statforge-grid-frame-metrics").apply { start() }
        val activity = compose.activity
        val listener = Window.OnFrameMetricsAvailableListener { _, metrics, droppedReports ->
            metrics.getMetric(FrameMetrics.TOTAL_DURATION)
                .takeIf { it > 0L }
                ?.let(frameDurationsNanos::add)
            val frameTimestampNanos = if (Build.VERSION.SDK_INT >= Build.VERSION_CODES.S) {
                metrics.getMetric(FrameMetrics.VSYNC_TIMESTAMP).takeIf { it > 0L } ?: System.nanoTime()
            } else {
                System.nanoTime()
            }
            frameTimestampsNanos.add(frameTimestampNanos)
            if (droppedReports > 0) droppedFrameReports.addAndGet(droppedReports)
        }
        val controller = WorkspaceController(false) { null }
        var listenerAttached = false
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
            val runtime = Runtime.getRuntime()
            compose.setContent {
                StatForgeTheme { StatForgeScreen(state.value, controller, indonesian = false) }
            }
            compose.onNodeWithTag("data_list").performScrollToNode(hasTestTag("data_cell_0_49"))
            compose.waitForIdle()
            val javaHeapBefore = runtime.totalMemory() - runtime.freeMemory()
            val nativeHeapBefore = Debug.getNativeHeapAllocatedSize()
            activity.window.addOnFrameMetricsAvailableListener(listener, Handler(handlerThread.looper))
            listenerAttached = true
            repeat(4) {
                swipeGridInRealtime(activity, up = true)
                swipeGridInRealtime(activity, up = false)
            }
            compose.waitForIdle()
            // Give Window's asynchronous frame-metrics callback time to deliver its queue.
            Thread.sleep(250)

            val sortedDurations = frameDurationsNanos.sorted()
            val sortedTimestamps = frameTimestampsNanos.sorted()
            val frameIntervals = sortedTimestamps.zipWithNext { previous, next -> next - previous }
                .filter { it > 0L }
                .sorted()
            assertTrue("Expected frame timing samples from the Data grid", sortedDurations.size >= 10)
            assertTrue("Expected consecutive frame timestamps from the Data grid", frameIntervals.size >= 5)
            val durationP50Millis = sortedDurations[sortedDurations.size / 2] / 1_000_000.0
            val durationP95Millis = sortedDurations[((sortedDurations.size - 1) * 95) / 100] / 1_000_000.0
            val durationMaxMillis = sortedDurations.last() / 1_000_000.0
            val intervalP50Nanos = frameIntervals[frameIntervals.size / 2]
            val intervalP95Millis = frameIntervals[((frameIntervals.size - 1) * 95) / 100] / 1_000_000.0
            val estimatedMedianHz = 1_000_000_000.0 / intervalP50Nanos
            @Suppress("DEPRECATION")
            val configuredRefreshHz = if (Build.VERSION.SDK_INT >= Build.VERSION_CODES.R) {
                activity.display?.refreshRate ?: 0f
            } else {
                activity.windowManager.defaultDisplay.refreshRate
            }
            val frameTimestampSource = if (Build.VERSION.SDK_INT >= Build.VERSION_CODES.S) "vsync" else "callback"
            val javaHeapAfter = runtime.totalMemory() - runtime.freeMemory()
            val nativeHeapAfter = Debug.getNativeHeapAllocatedSize()
            val metricsLine =
                "STATFORGE_GRID_FRAME_METRICS samples=${sortedDurations.size} scroll_driver=ui_automation_60hz_nominal " +
                    "configured_refresh_hz=$configuredRefreshHz frame_timestamp_source=$frameTimestampSource " +
                    "estimated_median_frame_hz=$estimatedMedianHz " +
                    "frame_interval_p95_ms=$intervalP95Millis " +
                    "total_duration_p50_ms=$durationP50Millis total_duration_p95_ms=$durationP95Millis " +
                    "total_duration_max_ms=$durationMaxMillis dropped_frame_reports=${droppedFrameReports.get()} " +
                    "java_heap_delta_bytes=${javaHeapAfter - javaHeapBefore} " +
                    "native_heap_delta_bytes=${nativeHeapAfter - nativeHeapBefore}"
            Log.i("StatForgeGridMetrics", metricsLine)
            println(metricsLine)
        } finally {
            if (listenerAttached) activity.window.removeOnFrameMetricsAvailableListener(listener)
            handlerThread.quitSafely()
            handlerThread.join(TimeUnit.SECONDS.toMillis(2))
            compose.runOnIdle { controller.close() }
        }
    }
}
