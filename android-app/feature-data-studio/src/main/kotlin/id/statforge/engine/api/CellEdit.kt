package id.statforge.engine.api

import kotlinx.serialization.json.Json
import kotlinx.serialization.json.JsonElement
import kotlinx.serialization.json.JsonNull
import kotlinx.serialization.json.JsonPrimitive

private val jsonNumber = Regex("-?(?:0|[1-9][0-9]*)(?:\\.[0-9]+)?(?:[eE][+-]?[0-9]+)?")

/** Parse only storage types whose input representation is unambiguous. Null is a deliberate missing value. */
fun parseCellEdit(dtype: String, input: String, systemMissing: Boolean): JsonElement? {
    if (dtype !in setOf("str", "bool", "i64", "f64")) return null
    if (systemMissing) return JsonNull
    if (dtype == "str") return if (input.length <= 4096 && Charsets.UTF_8.newEncoder().canEncode(input)) JsonPrimitive(input) else null
    val value = input.trim()
    if (value.length > 128) return null
    return when (dtype) {
        "bool" -> when (value) { "true" -> JsonPrimitive(true); "false" -> JsonPrimitive(false); else -> null }
        "i64" -> value.toLongOrNull()?.let(::JsonPrimitive)
        "f64" -> {
            if (!jsonNumber.matches(value)) return null
            val decimal = value.toBigDecimalOrNull() ?: return null
            val number = value.toDoubleOrNull()?.takeIf { it.isFinite() } ?: return null
            if (number == 0.0 && decimal.signum() != 0) return null
            // Require strict JSON numeric syntax and retain the user's numeric spelling.
            val json = runCatching { Json.parseToJsonElement(value) }.getOrNull() as? JsonPrimitive ?: return null
            if (json.isString || json is JsonNull) null else json
        }
        else -> null
    }
}
