package id.statforge.engine.api

import kotlinx.serialization.json.JsonElement
import kotlinx.serialization.json.JsonPrimitive

/** Returns null for invalid user input. Catalog defaults are retained until valid input is supplied. */
fun parseOptionInput(option: MethodOption, input: String): JsonElement? {
    if (option.type == "string") return JsonPrimitive(input)
    if (option.type != "int" && option.type != "float") return null
    val normalized = input.trim()
    if (normalized.length > 128) return null
    val decimal = normalized.toBigDecimalOrNull() ?: return null
    val lower = (option.min as? JsonPrimitive)?.content?.toBigDecimalOrNull()
    val upper = (option.max as? JsonPrimitive)?.content?.toBigDecimalOrNull()
    if ((lower != null && decimal < lower) || (upper != null && decimal > upper)) return null
    return if (option.type == "int") {
        normalized.toLongOrNull()?.let(::JsonPrimitive)
    } else {
        normalized.toDoubleOrNull()?.takeIf { it.isFinite() && (it != 0.0 || decimal.signum() == 0) }?.let(::JsonPrimitive)
    }
}
