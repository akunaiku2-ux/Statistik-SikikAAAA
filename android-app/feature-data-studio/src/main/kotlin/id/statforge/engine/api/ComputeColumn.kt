package id.statforge.engine.api

import kotlinx.serialization.json.JsonElement
import kotlinx.serialization.json.JsonPrimitive
import kotlinx.serialization.json.buildJsonObject

/** UI bounds transport/name only. CORE is the authority on expression grammar and types. */
fun computeColumnOperation(dataset: DatasetInfo, name: String, expression: String): JsonElement? {
    if (name.isBlank() || name != name.trim() || name.length > 120 ||
        !Charsets.UTF_8.newEncoder().canEncode(name) || dataset.columns.any { it.name == name }) return null
    if (expression.isBlank() || !Charsets.UTF_8.newEncoder().canEncode(expression) ||
        expression.toByteArray(Charsets.UTF_8).size > 4096) return null
    return buildJsonObject {
        put("op", JsonPrimitive("compute"))
        put("new_column", JsonPrimitive(name))
        put("expression", JsonPrimitive(expression))
    }
}
