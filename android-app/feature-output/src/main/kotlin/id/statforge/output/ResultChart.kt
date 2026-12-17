package id.statforge.output

import androidx.compose.foundation.Canvas
import androidx.compose.foundation.horizontalScroll
import androidx.compose.foundation.rememberScrollState
import androidx.compose.foundation.gestures.detectTapGestures
import androidx.compose.foundation.layout.*
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.OutlinedButton
import androidx.compose.material3.Text
import androidx.compose.runtime.*
import androidx.compose.ui.Modifier
import androidx.compose.ui.geometry.Offset
import androidx.compose.ui.geometry.Size
import androidx.compose.ui.input.pointer.pointerInput
import androidx.compose.ui.platform.LocalDensity
import androidx.compose.ui.res.stringResource
import androidx.compose.ui.semantics.LiveRegionMode
import androidx.compose.ui.semantics.liveRegion
import androidx.compose.ui.platform.testTag
import androidx.compose.ui.semantics.contentDescription
import androidx.compose.ui.semantics.semantics
import androidx.compose.ui.unit.dp
import id.statforge.feature.output.R
import kotlinx.serialization.json.JsonObject
import kotlin.math.abs

private data class SelectedPoint(val series: String, val point: ChartPoint)

/** Generic renderer for supported series; unsupported shapes are never guessed. */
@Composable
fun ResultChart(block: JsonObject) {
    val chart = remember(block) { parseChart(block) }
    if (chart.hasUnsupportedSeries) {
        Text(stringResource(R.string.chart_unsupported))
        return
    }
    val bounds = chart.bounds
    if (bounds == null) {
        Column {
            if (chart.hasInvalidCoordinates) Text(stringResource(R.string.chart_invalid_coordinates), color = MaterialTheme.colorScheme.error)
            if (chart.hasAnnotations) Text(stringResource(R.string.chart_annotations_omitted), color = MaterialTheme.colorScheme.error)
            Text(stringResource(R.string.chart_unavailable))
        }
        return
    }
    var selectedIndex by remember(block) { mutableIntStateOf(-1) }
    var showValues by remember(block) { mutableStateOf(false) }
    var valuePage by remember(block) { mutableIntStateOf(0) }
    val values = remember(chart) {
        buildList {
            chart.series.forEach { series ->
                series.points.forEach { point ->
                    if (point != null && (point.y != null || (point.low != null && point.high != null))) add(SelectedPoint(series.name, point))
                }
            }
        }
    }
    val selected = values.getOrNull(selectedIndex)
    val canDraw = remember(chart) { canDrawInteractiveChart(chart) }
    val colors = listOf(MaterialTheme.colorScheme.primary, MaterialTheme.colorScheme.tertiary, MaterialTheme.colorScheme.secondary)
    val axisColor = MaterialTheme.colorScheme.outline
    val pad = with(LocalDensity.current) { 24.dp.toPx() }
    val description = stringResource(R.string.chart_description)
    Column(verticalArrangement = Arrangement.spacedBy(4.dp)) {
        if (chart.hasAnnotations) Text(stringResource(R.string.chart_annotations_omitted), color = MaterialTheme.colorScheme.error, style = MaterialTheme.typography.bodySmall)
        if (chart.hasInvalidCoordinates) Text(stringResource(R.string.chart_invalid_coordinates), color = MaterialTheme.colorScheme.error, style = MaterialTheme.typography.bodySmall)
        if (chart.yLabel.isNotBlank()) Text(chart.yLabel, style = MaterialTheme.typography.labelSmall)
        if (canDraw) Canvas(
            Modifier.fillMaxWidth().height(220.dp)
                .semantics { contentDescription = description }
                .pointerInput(chart, pad, values) {
                    detectTapGestures { position ->
                        val width = (size.width.toFloat() - 2 * pad).coerceAtLeast(1f)
                        val height = (size.height.toFloat() - 2 * pad).coerceAtLeast(1f)
                        val touchX = ((position.x - pad) / width).coerceIn(0f, 1f).toDouble()
                        val touchY = (1f - (position.y - pad) / height).coerceIn(0f, 1f).toDouble()
                        selectedIndex = values.indices.minByOrNull { index ->
                            val point = values[index].point
                            val x = (point.x - bounds.minX) / (bounds.maxX - bounds.minX)
                            val value = point.y ?: (requireNotNull(point.low) / 2.0 + requireNotNull(point.high) / 2.0)
                            val y = (value - bounds.minY) / (bounds.maxY - bounds.minY)
                            val dx = x - touchX; val dy = y - touchY
                            dx * dx + dy * dy
                        } ?: -1
                    }
                },
        ) {
            val w = (size.width - 2 * pad).coerceAtLeast(1f)
            val h = (size.height - 2 * pad).coerceAtLeast(1f)
            fun px(x: Double) = pad + ((x - bounds.minX) / (bounds.maxX - bounds.minX)).toFloat() * w
            fun py(y: Double) = pad + (1f - ((y - bounds.minY) / (bounds.maxY - bounds.minY)).toFloat()) * h
            drawLine(axisColor, Offset(pad, pad), Offset(pad, pad + h), strokeWidth = 1.dp.toPx())
            drawLine(axisColor, Offset(pad, pad + h), Offset(pad + w, pad + h), strokeWidth = 1.dp.toPx())
            chart.series.forEachIndexed { seriesIndex, series ->
                val color = colors[seriesIndex % colors.size]
                var previous: ChartPoint? = null
                series.points.forEach pointLoop@ { point ->
                    if (point == null) { previous = null; return@pointLoop }
                    val y = point.y
                    if (series.kind != "band" && point.low != null && point.high != null) {
                        drawLine(color.copy(alpha = 0.5f), Offset(px(point.x), py(point.low)), Offset(px(point.x), py(point.high)), strokeWidth = 3.dp.toPx())
                    }
                    when (series.kind) {
                        "band" -> {
                            if (point.low != null && point.high != null) drawLine(color.copy(alpha = 0.5f), Offset(px(point.x), py(point.low)), Offset(px(point.x), py(point.high)), strokeWidth = 3.dp.toPx())
                            if (y != null) drawCircle(color, radius = 2.dp.toPx(), center = Offset(px(point.x), py(y)))
                        }
                        "bars" -> if (y != null) {
                            val zero = 0.0.coerceIn(bounds.minY, bounds.maxY)
                            val top = minOf(py(y), py(zero)); val height = abs(py(y) - py(zero))
                            drawRect(color, Offset(px(point.x) - 3.dp.toPx(), top), Size(6.dp.toPx(), height))
                        }
                        "points" -> if (y != null) drawCircle(color, radius = 3.dp.toPx(), center = Offset(px(point.x), py(y)))
                        else -> if (y != null) {
                            val last = previous
                            if (last?.y != null) {
                                if (series.kind == "step") {
                                    drawLine(color, Offset(px(last.x), py(last.y)), Offset(px(point.x), py(last.y)), strokeWidth = 2.dp.toPx())
                                    drawLine(color, Offset(px(point.x), py(last.y)), Offset(px(point.x), py(y)), strokeWidth = 2.dp.toPx())
                                } else drawLine(color, Offset(px(last.x), py(last.y)), Offset(px(point.x), py(y)), strokeWidth = 2.dp.toPx())
                            }
                            drawCircle(color, radius = 2.dp.toPx(), center = Offset(px(point.x), py(y)))
                        }
                    }
                    previous = if (y == null) null else point
                }
            }
            selected?.let {
                drawLine(axisColor, Offset(px(it.point.x), pad), Offset(px(it.point.x), pad + h), strokeWidth = 1.dp.toPx())
                // For an interval-only point, a horizontal crosshair would imply an estimate that was not supplied.
                it.point.y?.let { y -> drawLine(axisColor, Offset(pad, py(y)), Offset(pad + w, py(y)), strokeWidth = 1.dp.toPx()) }
            }
        }
        if (!canDraw) Text(stringResource(R.string.chart_too_dense), style = MaterialTheme.typography.bodySmall)
        if (chart.xLabel.isNotBlank()) Text(chart.xLabel, style = MaterialTheme.typography.labelSmall)
        if (canDraw) Text(stringResource(R.string.chart_hint), style = MaterialTheme.typography.bodySmall)
        if (values.isNotEmpty()) {
            Row(Modifier.horizontalScroll(rememberScrollState()), horizontalArrangement = Arrangement.spacedBy(8.dp)) {
                OutlinedButton(onClick = { selectedIndex-- }, enabled = selectedIndex > 0, modifier = Modifier.testTag("chart_previous_point")) {
                    Text(stringResource(R.string.chart_previous_point))
                }
                OutlinedButton(onClick = { selectedIndex++ }, enabled = selectedIndex < values.lastIndex, modifier = Modifier.testTag("chart_next_point")) {
                    Text(stringResource(R.string.chart_next_point))
                }
            }
        }
        selected?.let { selection ->
            val point = selection.point
            Text(stringResource(R.string.chart_selected_position, selectedIndex + 1, values.size) + ": " +
                listOfNotNull(selection.series.takeIf(String::isNotBlank), "x=${point.xText}", point.yText?.let { "y=$it" }, point.lowText?.let { "lo=$it" }, point.highText?.let { "hi=$it" }).joinToString(" · "),
                Modifier.semantics { liveRegion = LiveRegionMode.Polite }.testTag("chart_selected_point"),
                style = MaterialTheme.typography.bodyMedium.copy(fontFeatureSettings = "tnum"))
        }
        chart.series.forEachIndexed { index, series ->
            if (series.name.isNotBlank()) Text(series.name, color = colors[index % colors.size], style = MaterialTheme.typography.labelSmall)
        }
        OutlinedButton(onClick = { showValues = !showValues }) {
            Text(stringResource(if (showValues) R.string.hide_chart_values else R.string.show_chart_values))
        }
        if (showValues) {
            val start = valuePage * 25
            val end = start + minOf(25, values.size - start)
            values.subList(start, end).forEach { selection ->
                val point = selection.point
                Text(listOfNotNull(selection.series.takeIf(String::isNotBlank), "x=${point.xText}",
                    point.yText?.let { "y=$it" }, point.lowText?.let { "lo=$it" }, point.highText?.let { "hi=$it" }).joinToString(" · "),
                    style = MaterialTheme.typography.bodyMedium.copy(fontFeatureSettings = "tnum"))
            }
            Row(Modifier.horizontalScroll(rememberScrollState()), horizontalArrangement = Arrangement.spacedBy(8.dp)) {
                OutlinedButton(onClick = { valuePage-- }, enabled = valuePage > 0) { Text(stringResource(R.string.chart_previous)) }
                OutlinedButton(onClick = { valuePage++ }, enabled = end < values.size) { Text(stringResource(R.string.chart_next)) }
            }
            Text(stringResource(R.string.chart_value_range, start + 1, end, values.size), style = MaterialTheme.typography.bodySmall)
        }
    }
}
