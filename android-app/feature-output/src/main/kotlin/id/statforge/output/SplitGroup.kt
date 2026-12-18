package id.statforge.output

import kotlinx.serialization.json.JsonElement
import kotlinx.serialization.json.JsonObject
import kotlinx.serialization.json.JsonPrimitive
import kotlinx.serialization.json.intOrNull

/** A bounded, explicitly incomplete representation of engine-supplied group provenance. */
data class SplitGroupDisplay(val index: Int?, val keys: List<Pair<String, String>>, val incomplete: Boolean)

fun splitGroupDisplay(value: JsonElement?): SplitGroupDisplay? {
    if (value == null) return null
    val group = value as? JsonObject ?: return SplitGroupDisplay(null, emptyList(), true)
    val rawIndex = group["index"] as? JsonPrimitive
    val index = rawIndex?.takeUnless { it.isString }?.intOrNull?.takeIf { it > 0 }
    val rawKeys = group["keys"] as? JsonObject ?: return SplitGroupDisplay(index, emptyList(), true)
    var incomplete = index == null || rawKeys.isEmpty() || rawKeys.size > 12
    val keys = buildList {
        for ((name, element) in rawKeys.entries.take(12)) {
            val primitive = element as? JsonPrimitive
            if (name.length > 128 || primitive == null || primitive.content.length > 128 ||
                !Charsets.UTF_8.newEncoder().canEncode(name) || !Charsets.UTF_8.newEncoder().canEncode(primitive.content)) {
                incomplete = true
                continue
            }
            // JSON quoting preserves the distinction between a string "null" and a missing value.
            add(JsonPrimitive(name).toString() to primitive.toString())
        }
    }
    return SplitGroupDisplay(index, keys, incomplete)
}

/** Current table and chart exporters do not preserve group identity. Fail closed. */
fun hasSplitGroupMetadata(block: JsonObject): Boolean = block.containsKey("split_group")
