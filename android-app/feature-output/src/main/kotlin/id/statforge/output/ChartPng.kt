package id.statforge.output

import android.graphics.Bitmap
import android.graphics.Canvas
import android.graphics.Color
import android.graphics.Paint
import kotlinx.serialization.json.JsonObject
import kotlinx.serialization.json.JsonPrimitive
import java.io.ByteArrayOutputStream
import java.util.Locale

private const val PNG_WIDTH = 1920
private const val PNG_HEIGHT = 1200

/** Bound work and labels; do not export a graphic that would silently omit unsupported content. */
fun canExportChartPng(block: JsonObject): Boolean {
    val chart = parseChart(block)
    val title = (block["title"] as? JsonPrimitive)?.content.orEmpty()
    fun safeLabel(text: String) = text.length <= 80 && text.none { it.isISOControl() || Character.isSurrogate(it) }
    return !hasSplitGroupMetadata(block) && !chart.hasUnsupportedSeries && !chart.hasAnnotations && !chart.hasInvalidCoordinates && chart.bounds != null &&
        chart.series.size <= 6 && canDrawInteractiveChart(chart) &&
        safeLabel(title) && safeLabel(chart.xLabel) && safeLabel(chart.yLabel) && chart.series.all { safeLabel(it.name) }
}

/** Render on a background thread; the caller owns the destination stream. */
fun chartToPng(block: JsonObject): ByteArray? {
    if (!canExportChartPng(block)) return null
    val chart = parseChart(block)
    val bounds = chart.bounds ?: return null
    val bitmap = Bitmap.createBitmap(PNG_WIDTH, PNG_HEIGHT, Bitmap.Config.ARGB_8888)
    try {
        val canvas = Canvas(bitmap)
        canvas.drawColor(Color.WHITE)
        canvas.scale(2f, 2f)
        val paint = Paint(Paint.ANTI_ALIAS_FLAG).apply { strokeCap = Paint.Cap.ROUND }
        val left = 110f; val top = 65f; val width = 740f; val height = 390f
        fun x(value: Double) = left + ((value - bounds.minX) / (bounds.maxX - bounds.minX)).toFloat() * width
        fun y(value: Double) = top + (1f - ((value - bounds.minY) / (bounds.maxY - bounds.minY)).toFloat()) * height
        fun line(x1: Float, y1: Float, x2: Float, y2: Float, color: Int, stroke: Float, alpha: Int = 255) {
            paint.color = color; paint.alpha = alpha; paint.strokeWidth = stroke
            canvas.drawLine(x1, y1, x2, y2, paint)
        }
        fun label(text: String, x: Float, y: Float, maxWidth: Float, align: Paint.Align = Paint.Align.LEFT, color: Int = Color.DKGRAY) {
            if (text.isBlank()) return
            paint.color = color; paint.alpha = 255; paint.style = Paint.Style.FILL; paint.textAlign = align; paint.textSize = 16f
            val measured = paint.measureText(text)
            if (measured > maxWidth) paint.textSize *= maxWidth / measured
            canvas.drawText(text, x, y, paint)
        }
        line(left, top, left, top + height, Color.DKGRAY, 1.5f)
        line(left, top + height, left + width, top + height, Color.DKGRAY, 1.5f)
        val colors = listOf(Color.rgb(49, 95, 168), Color.rgb(135, 82, 152), Color.rgb(139, 91, 50), Color.rgb(36, 108, 97), Color.rgb(174, 69, 60), Color.rgb(75, 77, 130))
        chart.series.forEachIndexed { index, series ->
            val color = colors[index]
            var previous: ChartPoint? = null
            series.points.forEach { point ->
                if (point == null) { previous = null; return@forEach }
                if (point.low != null && point.high != null) line(x(point.x), y(point.low), x(point.x), y(point.high), color, 3f, 128)
                val value = point.y
                if (value != null) {
                    val px = x(point.x); val py = y(value)
                    when (series.kind) {
                        "bars" -> line(px, y(0.0.coerceIn(bounds.minY, bounds.maxY)), px, py, color, 6f)
                        "line", "step" -> {
                            previous?.let { last ->
                                last.y?.let { lastY ->
                                    if (series.kind == "step") {
                                        line(x(last.x), y(lastY), px, y(lastY), color, 2f)
                                        line(px, y(lastY), px, py, color, 2f)
                                    } else line(x(last.x), y(lastY), px, py, color, 2f)
                                }
                            }
                            paint.color = color; paint.alpha = 255; canvas.drawCircle(px, py, 3f, paint)
                        }
                        else -> { paint.color = color; paint.alpha = 255; canvas.drawCircle(px, py, 3f, paint) }
                    }
                }
                previous = if (value == null) null else point
            }
        }
        for (index in 0..4) {
            val fraction = index / 4.0
            val xv = bounds.minX * (1.0 - fraction) + bounds.maxX * fraction
            val yv = bounds.minY * (1.0 - fraction) + bounds.maxY * fraction
            label(String.format(Locale.ROOT, "%.5g", xv), left + width * fraction.toFloat(), 478f, 140f, Paint.Align.CENTER)
            label(String.format(Locale.ROOT, "%.5g", yv), left - 8f, top + height * (1f - fraction.toFloat()) + 5f, 95f, Paint.Align.RIGHT)
        }
        label((block["title"] as? JsonPrimitive)?.content.orEmpty(), 480f, 25f, 900f, Paint.Align.CENTER)
        label(chart.yLabel, left, 49f, 740f)
        label(chart.xLabel, left + width / 2f, 506f, 740f, Paint.Align.CENTER)
        chart.series.forEachIndexed { index, series ->
            val column = index % 2; val row = index / 2
            label(series.name, left + column * 390f, 535f + row * 22f, 360f, color = colors[index])
        }
        return ByteArrayOutputStream().use { output ->
            if (!bitmap.compress(Bitmap.CompressFormat.PNG, 100, output)) null else output.toByteArray()
        }
    } finally {
        bitmap.recycle()
    }
}
