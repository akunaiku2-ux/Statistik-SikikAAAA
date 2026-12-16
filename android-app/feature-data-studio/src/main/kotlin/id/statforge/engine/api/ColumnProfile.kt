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
)

fun parseColumnProfile(source: String): ColumnProfile {
    val obj = Json.parseToJsonElement(source) as? JsonObject ?: throw IllegalArgumentException("Expected profile object")
    fun count(key: String): Long? {
        val value = obj[key] as? JsonPrimitive ?: return null
        return if (value.isString) null else value.longOrNull?.takeIf { it >= 0 }
    }
    val stats = (obj["stats"] as? JsonObject).orEmpty().mapNotNull { (key, value) ->
        val primitive = value as? JsonPrimitive
        if (primitive == null || primitive is JsonNull) null else key to primitive.content
    }.toMap()
    val bins = (obj["sparkline_bins"] as? JsonArray).orEmpty().mapNotNull { value ->
        val primitive = value as? JsonPrimitive ?: return@mapNotNull null
        if (primitive.isString) null else primitive.doubleOrNull?.takeIf { it.isFinite() && it >= 0 }
    }
    return ColumnProfile(count("missing_count"), count("n_unique"), stats, bins)
}
