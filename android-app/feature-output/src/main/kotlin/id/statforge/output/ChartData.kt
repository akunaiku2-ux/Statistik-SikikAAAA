package id.statforge.output

import kotlinx.serialization.json.JsonArray
import kotlinx.serialization.json.JsonObject
import kotlinx.serialization.json.JsonPrimitive
import kotlinx.serialization.json.doubleOrNull

internal data class ChartPoint(val x: Double, val y: Double?, val low: Double?, val high: Double?)
internal data class ChartSeries(val name: String, val kind: String, val points: List<ChartPoint?>)
internal data class ChartBounds(val minX: Double, val maxX: Double, val minY: Double, val maxY: Double)
internal data class ChartData(val series: List<ChartSeries>, val xLabel: String, val yLabel: String, val bounds: ChartBounds?, val hasUnsupportedSeries: Boolean, val hasAnnotations: Boolean)

private val supportedKinds = setOf("line", "points", "band", "bars", "step")

/** Preserve missing points as gaps, ignore unknown fields, and never invent coordinates. */
internal fun parseChart(block: JsonObject): ChartData {
    fun number(value: Any?): Double? {
        val primitive = value as? JsonPrimitive ?: return null
        return if (primitive.isString) null else primitive.doubleOrNull?.takeIf { it.isFinite() }
    }
    fun label(key: String): String = ((block[key] as? JsonObject)?.get("label") as? JsonPrimitive)?.content.orEmpty()
    val series = (block["series"] as? JsonArray).orEmpty().mapNotNull { raw ->
        val item = raw as? JsonObject ?: return@mapNotNull null
        val xs = item["x"] as? JsonArray ?: return@mapNotNull null
        val ys = item["y"] as? JsonArray
        val low = item["lo"] as? JsonArray
        val high = item["hi"] as? JsonArray
        val points = xs.mapIndexed { index, value ->
            number(value)?.let { x -> ChartPoint(x, number(ys?.getOrNull(index)), number(low?.getOrNull(index)), number(high?.getOrNull(index))) }
        }
        ChartSeries((item["name"] as? JsonPrimitive)?.content.orEmpty(), (item["kind"] as? JsonPrimitive)?.content.orEmpty(), points)
    }
    val all = series.flatMap { it.points.filterNotNull() }.filter { it.y != null || (it.low != null && it.high != null) }
    val x = all.map { it.x }
    val y = all.flatMap { listOfNotNull(it.y, it.low, it.high) } + if (series.any { it.kind == "bars" && it.points.any { point -> point?.y != null } }) listOf(0.0) else emptyList()
    val bounds = if (x.isEmpty() || y.isEmpty()) null else {
        fun expand(low: Double, high: Double): Pair<Double, Double>? {
            if (low < high && (high - low).isFinite()) return low to high
            if (low != high) return null
            val margin = (kotlin.math.abs(low) * 0.05).coerceAtLeast(1.0)
            val a = low - margin; val b = high + margin
            return if (a.isFinite() && b.isFinite() && (b - a).isFinite() && a < b) a to b else null
        }
        val bx = expand(x.minOrNull()!!, x.maxOrNull()!!)
        val by = expand(y.minOrNull()!!, y.maxOrNull()!!)
        if (bx == null || by == null) null else ChartBounds(bx.first, bx.second, by.first, by.second)
    }
    val unsupported = (block["series"] as? JsonArray).orEmpty().size != series.size || series.any { it.kind !in supportedKinds }
    val annotations = when (val value = block["annotations"]) {
        null, is kotlinx.serialization.json.JsonNull -> false
        is JsonArray -> value.isNotEmpty()
        else -> true
    }
    return ChartData(series, label("x_axis"), label("y_axis"), bounds, unsupported, annotations)
}
