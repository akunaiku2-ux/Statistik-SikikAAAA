package id.statforge.engine.api

import kotlinx.serialization.json.JsonArray
import kotlinx.serialization.json.JsonElement
import kotlinx.serialization.json.JsonNull
import kotlinx.serialization.json.JsonPrimitive
import kotlinx.serialization.json.buildJsonObject
import kotlinx.serialization.json.doubleOrNull

/** A deliberately smaller UI limit than CORE's 256-rule limit. */
const val MAX_RECODE_RULES = 16

data class RecodeRuleInput(val from: String, val to: String, val toMissing: Boolean)

fun parseRecodeValue(dtype: String, input: String): JsonElement? = when (dtype) {
    "date" -> input.trim().takeIf { it.length <= 128 }?.toIntOrNull()?.let(::JsonPrimitive)
    "datetime" -> input.trim().takeIf { it.length <= 128 }?.toLongOrNull()?.let(::JsonPrimitive)
    else -> parseCellEdit(dtype, input, false)
}

/** Null is invalid; a missing target is deliberately represented by JsonNull. */
fun recodeColumnOperation(dataset: DatasetInfo, source: String, output: String, targetType: String,
                          rules: List<RecodeRuleInput>, otherwise: String): JsonElement? {
    if (!validSplitName(dataset, source) || targetType !in SUPPORTED_SPLIT_DTYPES ||
        output.isBlank() || output != output.trim() || output.length > 120 ||
        !Charsets.UTF_8.newEncoder().canEncode(output) || dataset.columns.any { it.name == output } ||
        rules.size !in 1..MAX_RECODE_RULES || otherwise !in setOf("missing", "keep")) return null
    val sourceType = dataset.columns.single { it.name == source }.dtype
    if (otherwise == "keep" && sourceType != targetType) return null
    val keys = mutableSetOf<Any>()
    val mapped = rules.map { rule ->
        val from = parseRecodeValue(sourceType, rule.from) as? JsonPrimitive ?: return null
        val key: Any = if (sourceType == "f64") {
            val number = from.doubleOrNull ?: return null
            if (number == 0.0) 0.0 else number
        } else from
        if (!keys.add(key)) return null
        val to = if (rule.toMissing) JsonNull else parseRecodeValue(targetType, rule.to) ?: return null
        buildJsonObject { put("from", from); put("to", to) }
    }
    return buildJsonObject {
        put("op", JsonPrimitive("recode"))
        put("column", JsonPrimitive(source))
        put("new_column", JsonPrimitive(output))
        put("target_type", JsonPrimitive(targetType))
        put("rules", JsonArray(mapped))
        put("otherwise", JsonPrimitive(otherwise))
    }
}
