package id.statforge.engine.api

import kotlinx.serialization.json.Json
import kotlinx.serialization.json.JsonObject
import kotlinx.serialization.json.JsonPrimitive

/** Decode the JSON envelope returned by the engine, not the envelope itself as a document. */
fun decodeTableExport(source: String, expectedFormat: String): String {
    require(expectedFormat in setOf("csv", "html", "latex_booktabs"))
    val response = Json.parseToJsonElement(source) as? JsonObject ?: throw IllegalArgumentException("Invalid table export")
    val format = response["format"] as? JsonPrimitive ?: throw IllegalArgumentException("Missing export format")
    val content = response["content"] as? JsonPrimitive ?: throw IllegalArgumentException("Missing export content")
    require(format.isString && format.content == expectedFormat && content.isString) { "Invalid table export" }
    return content.content
}
