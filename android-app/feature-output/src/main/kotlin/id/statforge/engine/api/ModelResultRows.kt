package id.statforge.engine.api

import kotlinx.serialization.json.JsonElement
import kotlinx.serialization.json.JsonNull
import kotlinx.serialization.json.JsonObject
import kotlinx.serialization.json.JsonPrimitive

/** Read-only presentation; identifiers and scalar values are never interpreted as estimates. */
enum class ModelResultSection { NODE, EDGE, FLAG }
enum class ModelValueKind { SCALAR, MISSING, NESTED, EMPTY_RECORD, INVALID_SECTION }
data class ModelResultRow(val section: ModelResultSection, val entity: String?, val field: String?, val kind: ModelValueKind, val text: String? = null)

/** Keeps engine ordering and signals shapes the generic UI cannot display instead of dropping them. */
fun modelResultRows(block: JsonObject): List<ModelResultRow> = buildList {
    fun scalar(section: ModelResultSection, entity: String?, field: String, value: JsonElement): ModelResultRow = when (value) {
        is JsonNull -> ModelResultRow(section, entity, field, ModelValueKind.MISSING)
        is JsonPrimitive -> ModelResultRow(section, entity, field, ModelValueKind.SCALAR, value.content)
        else -> ModelResultRow(section, entity, field, ModelValueKind.NESTED)
    }
    fun records(key: String, section: ModelResultSection) {
        val data = block[key] as? JsonObject
        if (data == null) {
            add(ModelResultRow(section, null, null, ModelValueKind.INVALID_SECTION))
            return
        }
        data.forEach { (entity, value) ->
            if (value !is JsonObject) {
                add(ModelResultRow(section, entity, null, ModelValueKind.NESTED))
            } else if (value.isEmpty()) {
                add(ModelResultRow(section, entity, null, ModelValueKind.EMPTY_RECORD))
            } else value.forEach { (field, entry) -> add(scalar(section, entity, field, entry)) }
        }
    }
    records("node_stats", ModelResultSection.NODE)
    records("edge_stats", ModelResultSection.EDGE)
    val flags = block["flags"] as? JsonObject
    if (flags == null) add(ModelResultRow(ModelResultSection.FLAG, null, null, ModelValueKind.INVALID_SECTION))
    else flags.forEach { (field, value) -> add(scalar(ModelResultSection.FLAG, null, field, value)) }
}
