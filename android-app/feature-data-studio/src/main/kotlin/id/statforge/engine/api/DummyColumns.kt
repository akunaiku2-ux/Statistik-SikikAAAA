package id.statforge.engine.api

import kotlinx.serialization.json.JsonElement
import kotlinx.serialization.json.JsonPrimitive
import kotlinx.serialization.json.buildJsonObject

/** CORE finds levels in raw rows and validates collisions and output limits atomically. */
fun dummyColumnsOperation(dataset: DatasetInfo, columnName: String, prefix: String,
                          dropFirst: Boolean, includeMissing: Boolean): JsonElement? {
    val column = dataset.columns.singleOrNull { it.name == columnName } ?: return null
    if (column.dtype !in SUPPORTED_SPLIT_DTYPES || column.index < 0 || dataset.columns.count { it.index == column.index } != 1) return null
    if (prefix.isBlank() || prefix != prefix.trim() || prefix.length > 100 ||
        !Charsets.UTF_8.newEncoder().canEncode(prefix)) return null
    return buildJsonObject {
        put("op", JsonPrimitive("make_dummies"))
        put("column", JsonPrimitive(columnName))
        put("prefix", JsonPrimitive(prefix))
        put("drop_first", JsonPrimitive(dropFirst))
        put("include_missing", JsonPrimitive(includeMissing))
    }
}
