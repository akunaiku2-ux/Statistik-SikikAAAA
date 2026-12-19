package id.statforge.engine.api

import kotlinx.serialization.json.JsonArray
import kotlinx.serialization.json.JsonElement
import kotlinx.serialization.json.JsonObject
import kotlinx.serialization.json.JsonPrimitive
import kotlinx.serialization.json.buildJsonObject

private val comparisons = setOf("eq", "ne", "lt", "lte", "gt", "gte", "is_missing", "is_not_missing")
private val missingComparisons = setOf("is_missing", "is_not_missing")

/** Strict, typed predicate; null means invalid, not a missing-value predicate. */
fun caseFilterOperation(column: DatasetColumn, comparison: String, input: String): JsonElement? {
    if (column.dtype !in SUPPORTED_SPLIT_DTYPES || comparison !in comparisons) return null
    val value = if (comparison in missingComparisons) null else when (column.dtype) {
        "date" -> input.trim().takeIf { it.length <= 128 }?.toIntOrNull()?.let(::JsonPrimitive)
        "datetime" -> input.trim().takeIf { it.length <= 128 }?.toLongOrNull()?.let(::JsonPrimitive)
        else -> parseCellEdit(column.dtype, input, false)
    } ?: if (comparison in missingComparisons) null else return null
    return buildJsonObject {
        put("op", JsonPrimitive("filter"))
        put("column", JsonPrimitive(column.name))
        put("comparison", JsonPrimitive(comparison))
        if (value != null) put("value", value)
    }
}

fun clearCaseFilterOperation(): JsonElement = buildJsonObject {
    put("op", JsonPrimitive("filter"))
    put("clear", JsonPrimitive(true))
}

/** One flat group only; each condition is typed against the current dataset snapshot. */
data class CaseFilterCondition(val column: String, val comparison: String, val input: String)
const val MAX_FILTER_GROUP_CONDITIONS = 16

fun caseFilterGroupOperation(dataset: DatasetInfo, logic: String, conditions: List<CaseFilterCondition>): JsonElement? {
    if (logic !in setOf("and", "or") || conditions.size !in 2..MAX_FILTER_GROUP_CONDITIONS) return null
    val predicates = conditions.map { condition ->
        if (!validSplitName(dataset, condition.column)) return null
        val column = dataset.columns.single { it.name == condition.column }
        val single = caseFilterOperation(column, condition.comparison, condition.input) as? JsonObject ?: return null
        JsonObject(single.filterKeys { it != "op" })
    }
    return buildJsonObject {
        put("op", JsonPrimitive("filter_group"))
        put("logic", JsonPrimitive(logic))
        put("conditions", JsonArray(predicates))
    }
}
