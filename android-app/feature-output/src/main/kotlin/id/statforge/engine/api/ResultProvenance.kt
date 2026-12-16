package id.statforge.engine.api

import kotlinx.serialization.json.JsonElement
import kotlinx.serialization.json.JsonPrimitive
import kotlinx.serialization.json.intOrNull

/** Optional provenance is informational; invalid fields are never guessed or displayed as facts. */
data class ResultProvenance(val commandIndex: Int?, val sourceLine: Int?, val methodId: String?)

fun resultProvenance(command: JsonElement?, line: JsonElement?, method: JsonElement?): ResultProvenance {
    fun positive(value: JsonElement?): Int? = (value as? JsonPrimitive)?.let {
        if (it.isString) null else it.intOrNull?.takeIf { n -> n > 0 }
    }
    val methodId = (method as? JsonPrimitive)?.takeIf { it.isString }?.content
        ?.takeIf { it.isNotBlank() && it.length <= 200 && it.none(Char::isISOControl) }
    return ResultProvenance(positive(command), positive(line), methodId)
}
