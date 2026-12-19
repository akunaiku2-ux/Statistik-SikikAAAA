package id.statforge.engine.api

import kotlinx.serialization.json.JsonArray
import kotlinx.serialization.json.JsonNull
import kotlinx.serialization.json.JsonObject
import kotlinx.serialization.json.JsonPrimitive

/** Reject nested cells and bound the number and size of labels and cells sent for export. */
fun canExportResultTable(block: JsonObject): Boolean {
    if (id.statforge.output.hasSplitGroupMetadata(block)) return false
    val columns = block["columns"] as? JsonArray ?: return false
    val rows = block["rows"] as? JsonArray ?: return false
    if (columns.size > 200 || rows.size > 20_000 || columns.size.toLong() * rows.size > 100_000) return false
    var characters = 0L
    fun withinBudget(value: String): Boolean {
        characters += value.length
        return value.length <= 32_768 && characters <= 4_000_000
    }
    val numericColumns = ArrayList<Boolean>(columns.size)
    for (column in columns) {
        val spec = column as? JsonObject ?: return false
        val label = (spec["label"] as? JsonPrimitive)?.takeIf { it.isString }?.content
            ?: (spec["key"] as? JsonPrimitive)?.takeIf { it.isString }?.content ?: return false
        if (!withinBudget(label)) return false
        val format = (spec["format"] as? JsonPrimitive)?.content
        numericColumns.add(format in setOf("num", "int", "p"))
    }
    for (row in rows) {
        val cells = row as? JsonArray ?: return false
        if (cells.size != columns.size) return false
        for ((index, cell) in cells.withIndex()) {
            if (cell is JsonNull) continue
            val primitive = cell as? JsonPrimitive ?: return false
            if (!withinBudget(primitive.content)) return false
            if (numericColumns[index] && !primitive.isString && !isRepresentableResultNumber(primitive)) return false
        }
    }
    return true
}
