package id.statforge.engine.api

import kotlinx.serialization.json.JsonArray
import kotlinx.serialization.json.JsonObject

/** A malformed table must not look like a complete, rectangular table. */
fun hasUnsupportedTableShape(block: JsonObject): Boolean {
    val columns = block["columns"] as? JsonArray ?: return true
    val rows = block["rows"] as? JsonArray ?: return true
    if (columns.any { it !is JsonObject }) return true
    return rows.any { row -> row !is JsonArray || row.size != columns.size }
}
