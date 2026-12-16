package id.statforge.engine.api

import kotlinx.serialization.json.Json
import kotlinx.serialization.json.JsonArray
import kotlinx.serialization.json.JsonObject
import kotlinx.serialization.json.JsonNull
import kotlinx.serialization.json.JsonPrimitive
import kotlinx.serialization.json.doubleOrNull
import kotlinx.serialization.json.longOrNull

/** The bridge does not fully specify stats/bin shapes; accept known primitive values only. */
data class ColumnProfile(
    val missingCount: Long?,
    val uniqueCount: Long?,
    val stats: Map<String, String>,
    val sparkline: List<Double>,
    val unsupportedSparkline: Boolean = false,
    val sparklineValues: List<String> = sparkline.map { it.toString() },
    val unsupportedStats: Boolean = false,
)

fun parseColumnProfile(source: String): ColumnProfile {
    val obj = Json.parseToJsonElement(source) as? JsonObject ?: throw IllegalArgumentException("Expected profile object")
    fun count(key: String): Long? {
        val value = obj[key] as? JsonPrimitive ?: return null
        return if (value.isString) null else value.longOrNull?.takeIf { it >= 0 }
    }
    val rawStats = obj["stats"]
    val statsObject = rawStats as? JsonObject
    val unsupportedStats = (rawStats != null && rawStats !is JsonNull && statsObject == null) ||
        statsObject?.values?.any { it !is JsonPrimitive || it is JsonNull } == true
    val stats = statsObject.orEmpty().mapNotNull { (key, value) ->
        val primitive = value as? JsonPrimitive
        if (primitive == null || primitive is JsonNull) null else key to primitive.content
    }.toMap()
    val rawBins = obj["sparkline_bins"]
    val array = rawBins as? JsonArray
    val parsed = array?.map { value ->
        val primitive = value as? JsonPrimitive
        val number = primitive?.takeUnless { it.isString || it is JsonNull }?.doubleOrNull
        if (number == null || !number.isFinite() || number < 0) null
        else if (number == 0.0 && primitive.content.toBigDecimalOrNull()?.signum() != 0) null
        else number
    }
    val unsupported = (rawBins != null && rawBins !is JsonNull && array == null) || parsed?.any { it == null } == true
    // Dropping individual invalid bins would change their positions and misrepresent the distribution.
    val bins = if (unsupported) emptyList() else parsed.orEmpty().filterNotNull()
    val originalValues = if (unsupported) emptyList() else array.orEmpty().map { (it as JsonPrimitive).content }
    return ColumnProfile(count("missing_count"), count("n_unique"), stats, bins, unsupported, originalValues, unsupportedStats)
}

/** Avoid overlapping dense bars and unbounded drawing work; exact values remain available as text. */
const val MAX_PROFILE_CHART_BINS = 500
fun canDrawProfileDistribution(profile: ColumnProfile): Boolean =
    !profile.unsupportedSparkline && profile.sparkline.isNotEmpty() && profile.sparkline.size <= MAX_PROFILE_CHART_BINS
