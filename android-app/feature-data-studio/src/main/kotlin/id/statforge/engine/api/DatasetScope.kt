package id.statforge.engine.api

import kotlinx.serialization.json.JsonElement
import kotlinx.serialization.json.JsonNull
import kotlinx.serialization.json.JsonPrimitive
import kotlinx.serialization.json.intOrNull

/** Names are optional: unknown or malformed metadata must not be mistaken for inactive scope. */
data class DatasetScope(val filterActive: Boolean, val weightActive: Boolean, val weightName: String?,
                        val splitActive: Boolean, val splitNames: List<String>, val splitIncomplete: Boolean)

fun datasetScope(dataset: DatasetInfo): DatasetScope {
    fun name(value: JsonElement): String? {
        val primitive = value as? JsonPrimitive ?: return null
        if (primitive.isString) return null
        val index = primitive.intOrNull?.takeIf { it >= 0 } ?: return null
        val matches = dataset.columns.filter { it.index == index }
        val name = matches.singleOrNull()?.name ?: return null
        if (name.length > 128 || !Charsets.UTF_8.newEncoder().canEncode(name)) return null
        return JsonPrimitive(name).toString()
    }
    val weight = dataset.weightColumn?.takeUnless { it is JsonNull }
    val split = dataset.splitColumns
    val names = split.take(12).mapNotNull(::name)
    return DatasetScope(dataset.filterActive, weight != null, weight?.let(::name), split.isNotEmpty(), names,
        names.size != split.size)
}
