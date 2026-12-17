package id.statforge.output

import kotlinx.serialization.json.JsonArray
import kotlinx.serialization.json.JsonObject
import kotlinx.serialization.json.JsonElement
import kotlinx.serialization.json.JsonNull
import kotlinx.serialization.json.JsonPrimitive
import kotlinx.serialization.json.doubleOrNull

internal data class ChartPoint(
    val x: Double, val y: Double?, val low: Double?, val high: Double?,
    val xText: String, val yText: String?, val lowText: String?, val highText: String?,
)
internal data class ChartSeries(val name: String, val kind: String, val points: List<ChartPoint?>)
internal data class ChartBounds(val minX: Double, val maxX: Double, val minY: Double, val maxY: Double)
internal data class ChartData(val series: List<ChartSeries>, val xLabel: String, val yLabel: String, val bounds: ChartBounds?, val hasUnsupportedSeries: Boolean, val hasAnnotations: Boolean, val hasInvalidCoordinates: Boolean)

private val supportedKinds = setOf("line", "points", "band", "bars", "step")

/** Preserve missing points as gaps, ignore unknown fields, and never invent coordinates. */
internal fun parseChart(block: JsonObject): ChartData {
    var invalidCoordinates = false
    fun number(value: JsonElement?): Double? {
        if (value == null || value is JsonNull) return null
        val primitive = value as? JsonPrimitive
        if (primitive == null || primitive.isString || primitive.content.length > 128) {
            invalidCoordinates = true; return null
        }
        val number = primitive.doubleOrNull?.takeIf { it.isFinite() }
        if (number == null) { invalidCoordinates = true; return null }
        if (number == 0.0) {
            val exact = primitive.content.toBigDecimalOrNull()
            if (exact == null || exact.signum() != 0) { invalidCoordinates = true; return null }
        }
        return number
    }
    fun label(key: String): String = ((block[key] as? JsonObject)?.get("label") as? JsonPrimitive)?.content.orEmpty()
    val series = (block["series"] as? JsonArray).orEmpty().mapNotNull { raw ->
        val item = raw as? JsonObject ?: return@mapNotNull null
        val xs = item["x"] as? JsonArray ?: return@mapNotNull null
        fun coordinates(key: String): JsonArray? {
            val value = item[key]
            if (value != null && value !is JsonNull && value !is JsonArray) invalidCoordinates = true
            return value as? JsonArray
        }
        val ys = coordinates("y")
        val low = coordinates("lo")
        val high = coordinates("hi")
        val kind = (item["kind"] as? JsonPrimitive)?.content.orEmpty()
        // Empty optional arrays are common, but nonempty arrays must correspond to x.
        if (listOfNotNull(ys, low, high).any { it.isNotEmpty() && it.size != xs.size }) invalidCoordinates = true
        if (kind == "band" && (low?.size != xs.size || high?.size != xs.size)) invalidCoordinates = true
        if (kind in setOf("line", "step", "bars", "points") && ys?.size != xs.size) invalidCoordinates = true
        val points = xs.mapIndexed { index, value ->
            val x = number(value)
            val y = number(ys?.getOrNull(index))
            val lo = number(low?.getOrNull(index))
            val hi = number(high?.getOrNull(index))
            val invalidBounds = (lo == null) != (hi == null) || (lo != null && hi != null && lo > hi)
            if (invalidBounds) invalidCoordinates = true
            x?.let {
                ChartPoint(it, y, if (invalidBounds) null else lo, if (invalidBounds) null else hi,
                    (value as JsonPrimitive).content,
                    y?.let { (ys?.getOrNull(index) as JsonPrimitive).content },
                    lo?.takeUnless { invalidBounds }?.let { (low?.getOrNull(index) as JsonPrimitive).content },
                    hi?.takeUnless { invalidBounds }?.let { (high?.getOrNull(index) as JsonPrimitive).content })
            }
        }
        ChartSeries((item["name"] as? JsonPrimitive)?.content.orEmpty(), kind, points)
    }
    // Compute extents in one pass rather than creating several large temporary point lists.
    var minX = Double.POSITIVE_INFINITY; var maxX = Double.NEGATIVE_INFINITY
    var minY = Double.POSITIVE_INFINITY; var maxY = Double.NEGATIVE_INFINITY
    var hasBars = false
    for (line in series) for (point in line.points) {
        if (point == null || (point.y == null && (point.low == null || point.high == null))) continue
        minX = minOf(minX, point.x); maxX = maxOf(maxX, point.x)
        point.y?.let { minY = minOf(minY, it); maxY = maxOf(maxY, it) }
        point.low?.let { minY = minOf(minY, it); maxY = maxOf(maxY, it) }
        point.high?.let { minY = minOf(minY, it); maxY = maxOf(maxY, it) }
        if (line.kind == "bars" && point.y != null) hasBars = true
    }
    if (hasBars) { minY = minOf(minY, 0.0); maxY = maxOf(maxY, 0.0) }
    val bounds = if (!minX.isFinite() || !minY.isFinite()) null else {
        fun expand(low: Double, high: Double): Pair<Double, Double>? {
            if (low < high && (high - low).isFinite()) return low to high
            if (low != high) return null
            val margin = (kotlin.math.abs(low) * 0.05).coerceAtLeast(1.0)
            val a = low - margin; val b = high + margin
            return if (a.isFinite() && b.isFinite() && (b - a).isFinite() && a < b) a to b else null
        }
        val bx = expand(minX, maxX)
        val by = expand(minY, maxY)
        if (bx == null || by == null) null else ChartBounds(bx.first, bx.second, by.first, by.second)
    }
    val unsupported = (block["series"] as? JsonArray).orEmpty().size != series.size || series.any { it.kind !in supportedKinds }
    val annotations = when (val value = block["annotations"]) {
        null, is kotlinx.serialization.json.JsonNull -> false
        is JsonArray -> value.isNotEmpty()
        else -> true
    }
    return ChartData(series, label("x_axis"), label("y_axis"), bounds, unsupported, annotations, invalidCoordinates)
}

/** Do not draw thousands of overlapping marks on the main thread. Values remain available. */
internal const val MAX_INTERACTIVE_CHART_POINTS = 5_000L
internal fun canDrawInteractiveChart(chart: ChartData): Boolean =
    chart.series.fold(0L) { total, series -> total + series.points.size } <= MAX_INTERACTIVE_CHART_POINTS
