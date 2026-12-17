package id.statforge.engine.api

import kotlinx.serialization.json.JsonElement
import kotlinx.serialization.json.JsonNull
import kotlinx.serialization.json.JsonPrimitive
import kotlinx.serialization.json.booleanOrNull

private const val MAX_MISSING_CODES = 1024

private fun validMissingCode(dtype: String, value: JsonElement): Boolean {
    val p = value as? JsonPrimitive ?: return false
    if (p is JsonNull) return false
    return when (dtype) {
        "str" -> p.isString && parseCellEdit(dtype, p.content, false) != null
        "bool" -> !p.isString && p.booleanOrNull != null
        "i64", "f64" -> !p.isString && parseCellEdit(dtype, p.content, false) != null
        else -> false
    }
}

private fun equivalentCode(dtype: String, a: JsonElement, b: JsonElement): Boolean {
    if (!validMissingCode(dtype, a) || !validMissingCode(dtype, b)) return false
    val x = (a as JsonPrimitive).content
    val y = (b as JsonPrimitive).content
    return when (dtype) {
        "f64" -> x.toDouble() == y.toDouble()
        "i64" -> x.toLong() == y.toLong()
        else -> x == y
    }
}

/** Compare engine-normalized numeric representations without rounding strings or reordering entries. */
fun missingCodesMatch(dtype: String, expected: List<JsonElement>, actual: List<JsonElement>): Boolean =
    expected.size == actual.size && expected.zip(actual).all { (a, b) -> equivalentCode(dtype, a, b) }

/** Never replace unknown/range-shaped definitions or silently coerce an existing code. */
fun appendMissingCode(dtype: String, existing: List<JsonElement>, input: String): List<JsonElement>? {
    if (existing.size >= MAX_MISSING_CODES || dtype !in setOf("str", "bool", "i64", "f64")) return null
    if (!existing.all { validMissingCode(dtype, it) }) return null
    val candidate = parseCellEdit(dtype, input, false) ?: return null
    if (existing.any { equivalentCode(dtype, it, candidate) }) return null
    return existing + candidate
}

/** Remove exactly one known code; unsupported definitions must never be rewritten. */
fun removeMissingCode(dtype: String, existing: List<JsonElement>, index: Int): List<JsonElement>? {
    if (dtype !in setOf("str", "bool", "i64", "f64") || existing.size > MAX_MISSING_CODES || index !in existing.indices) return null
    if (!existing.all { validMissingCode(dtype, it) }) return null
    return existing.filterIndexed { i, _ -> i != index }
}
