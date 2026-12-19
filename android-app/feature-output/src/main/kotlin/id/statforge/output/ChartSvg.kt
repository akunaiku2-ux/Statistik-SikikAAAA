package id.statforge.output

import kotlinx.serialization.json.JsonObject
import kotlinx.serialization.json.JsonPrimitive
import java.util.Locale

private const val MAX_SVG_POINTS = 20_000L
private const val MAX_SVG_SERIES = 6
private const val MAX_SVG_LABEL_LENGTH = 80

/** Bound output work and reject charts whose content cannot be faithfully represented. */
private fun canExportSvgChart(block: JsonObject, chart: ChartData): Boolean {
    val title = (block["title"] as? JsonPrimitive)?.content.orEmpty()
    // Reject characters the XML writer would otherwise drop, rather than silently changing a label.
    fun safeLabel(value: String) = value.length <= MAX_SVG_LABEL_LENGTH && value.none {
        it.isISOControl() || Character.isSurrogate(it) || it == '\uFFFE' || it == '\uFFFF'
    }
    return !hasSplitGroupMetadata(block) && !chart.hasUnsupportedSeries && !chart.hasAnnotations && !chart.hasInvalidCoordinates && chart.bounds != null &&
        chart.series.size <= MAX_SVG_SERIES && chart.series.fold(0L) { count, series -> count + series.points.size } <= MAX_SVG_POINTS &&
        safeLabel(title) && safeLabel(chart.xLabel) && safeLabel(chart.yLabel) && chart.series.all { safeLabel(it.name) }
}

fun canExportChartSvg(block: JsonObject): Boolean = canExportSvgChart(block, parseChart(block))

/** Exports supported bounded series as the on-screen generic chart, without engine calls. */
fun chartToSvg(block: JsonObject): String? {
    val chart = parseChart(block)
    if (!canExportSvgChart(block, chart)) return null
    val bounds = chart.bounds ?: return null
    val left = 80.0; val top = 50.0; val width = 800.0; val height = 430.0
    fun num(value: Double) = String.format(Locale.ROOT, "%.2f", value)
    fun x(value: Double) = num(left + (value - bounds.minX) / (bounds.maxX - bounds.minX) * width)
    fun y(value: Double) = num(top + (1.0 - (value - bounds.minY) / (bounds.maxY - bounds.minY)) * height)
    val title = (block["title"] as? JsonPrimitive)?.content.orEmpty()
    val colors = listOf("#315fa8", "#875298", "#8b5b32", "#246c61", "#ae453c")
    val legendRows = (chart.series.size + 2) / 3
    val svgHeight = 570 + legendRows * 24
    fun tick(value: Double) = String.format(Locale.ROOT, "%.5g", value)
    return buildString {
        append("<svg xmlns=\"http://www.w3.org/2000/svg\" width=\"960\" height=\"").append(svgHeight).append("\" viewBox=\"0 0 960 ").append(svgHeight).append("\" role=\"img\">")
        append("<title>").append(svgText(title.ifBlank { "Chart" })).append("</title>")
        append("<rect width=\"960\" height=\"").append(svgHeight).append("\" fill=\"white\"/>")
        append("<path d=\"M 80 50 V 480 H 880\" fill=\"none\" stroke=\"#4a4a4a\" stroke-width=\"2\"/>")
        chart.series.forEachIndexed { index, series ->
            val color = colors[index % colors.size]
            var previous: ChartPoint? = null
            for (point in series.points) {
                if (point == null) { previous = null; continue }
                val value = point.y
                if (series.kind != "band" && point.low != null && point.high != null) {
                    append("<line x1=\"").append(x(point.x)).append("\" y1=\"").append(y(point.low)).append("\" x2=\"").append(x(point.x)).append("\" y2=\"").append(y(point.high)).append("\" stroke=\"").append(color).append("\" stroke-opacity=\"0.5\" stroke-width=\"3\"/>")
                }
                when (series.kind) {
                    "band" -> {
                        if (point.low != null && point.high != null) append("<line x1=\"").append(x(point.x)).append("\" y1=\"").append(y(point.low)).append("\" x2=\"").append(x(point.x)).append("\" y2=\"").append(y(point.high)).append("\" stroke=\"").append(color).append("\" stroke-opacity=\"0.5\" stroke-width=\"3\"/>")
                        if (value != null) circle(x(point.x), y(value), color)
                    }
                    "bars" -> if (value != null) {
                        val zero = 0.0.coerceIn(bounds.minY, bounds.maxY)
                        append("<line x1=\"").append(x(point.x)).append("\" y1=\"").append(y(zero)).append("\" x2=\"").append(x(point.x)).append("\" y2=\"").append(y(value)).append("\" stroke=\"").append(color).append("\" stroke-width=\"6\"/>")
                    }
                    "points" -> if (value != null) circle(x(point.x), y(value), color)
                    else -> if (value != null) {
                        val last = previous
                        if (last?.y != null) {
                            append("<path d=\"M ").append(x(last.x)).append(' ').append(y(last.y))
                            if (series.kind == "step") append(" H ").append(x(point.x)).append(" V ").append(y(value))
                            else append(" L ").append(x(point.x)).append(' ').append(y(value))
                            append("\" fill=\"none\" stroke=\"").append(color).append("\" stroke-width=\"2\"/>")
                        }
                        circle(x(point.x), y(value), color)
                    }
                }
                previous = if (value == null) null else point
            }
        }
        append("<g fill=\"#222\" font-family=\"sans-serif\" font-size=\"16\">")
        for (i in 0..4) {
            val fraction = i / 4.0
            val xv = bounds.minX * (1.0 - fraction) + bounds.maxX * fraction
            val yv = bounds.minY * (1.0 - fraction) + bounds.maxY * fraction
            append("<text x=\"").append(num(left + fraction * width)).append("\" y=\"500\" text-anchor=\"middle\">").append(tick(xv)).append("</text>")
            append("<text x=\"72\" y=\"").append(num(top + (1.0 - fraction) * height + 5)).append("\" text-anchor=\"end\">").append(tick(yv)).append("</text>")
        }
        if (title.isNotBlank()) {
            append("<text x=\"480\" y=\"19\" text-anchor=\"middle\"")
            if (title.length > 60) append(" textLength=\"850\" lengthAdjust=\"spacingAndGlyphs\"")
            append(">").append(svgText(title)).append("</text>")
        }
        append("<text x=\"480\" y=\"525\" text-anchor=\"middle\"")
        if (chart.xLabel.length > 55) append(" textLength=\"780\" lengthAdjust=\"spacingAndGlyphs\"")
        append(">").append(svgText(chart.xLabel)).append("</text>")
        append("<text x=\"80\" y=\"39\"")
        if (chart.yLabel.length > 55) append(" textLength=\"800\" lengthAdjust=\"spacingAndGlyphs\"")
        append(">").append(svgText(chart.yLabel)).append("</text>")
        chart.series.forEachIndexed { index, series ->
            if (series.name.isNotBlank()) {
                append("<text x=\"").append(80 + (index % 3) * 280).append("\" y=\"").append(555 + (index / 3) * 24)
                    .append("\" fill=\"").append(colors[index % colors.size]).append("\"")
                if (series.name.length > 24) append(" textLength=\"260\" lengthAdjust=\"spacingAndGlyphs\"")
                append(">").append(svgText(series.name)).append("</text>")
            }
        }
        append("</g></svg>")
    }
}

private fun StringBuilder.circle(x: String, y: String, color: String) {
    append("<circle cx=\"").append(x).append("\" cy=\"").append(y).append("\" r=\"3\" fill=\"").append(color).append("\"/>")
}

/** Escape untrusted labels and drop characters disallowed by XML 1.0. */
private fun svgText(value: String): String = buildString {
    var index = 0
    while (index < value.length) {
        val cp = Character.codePointAt(value, index)
        index += Character.charCount(cp)
        if (!(cp == 9 || cp == 10 || cp == 13 || cp in 0x20..0xd7ff || cp in 0xe000..0xfffd || cp in 0x10000..0x10ffff)) continue
        when (cp) {
            0x26 -> append("&amp;")
            0x3c -> append("&lt;")
            0x3e -> append("&gt;")
            0x22 -> append("&quot;")
            0x27 -> append("&apos;")
            else -> appendCodePoint(cp)
        }
    }
}
