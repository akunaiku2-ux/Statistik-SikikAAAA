package id.statforge.engine.api

import kotlinx.serialization.json.JsonArray
import kotlinx.serialization.json.JsonElement
import kotlinx.serialization.json.JsonNull
import kotlinx.serialization.json.JsonObject
import kotlinx.serialization.json.JsonPrimitive

/** JSON Pointer paths preserve identity even when option keys contain slashes or tildes. */
enum class EffectiveValueKind { SCALAR, NULL, EMPTY_OBJECT, EMPTY_ARRAY, TOO_LONG, TOO_DEEP, PATH_TOO_LONG, LIMIT_REACHED }
data class EffectiveOption(val path: String, val kind: EffectiveValueKind, val text: String? = null)

/** Bound work and presentation. Any omitted subtree or remainder has an explicit marker. */
fun effectiveOptions(root: JsonObject, limit: Int = 1_000, maxDepth: Int = 12): List<EffectiveOption> {
    require(limit > 0 && maxDepth > 0)
    val output = ArrayList<EffectiveOption>(minOf(limit, 128))
    var truncated = false
    fun visit(value: JsonElement, path: String, depth: Int) {
        if (output.size >= limit) { truncated = true; return }
        if (path.length > 512) { output.add(EffectiveOption("…", EffectiveValueKind.PATH_TOO_LONG)); return }
        if (depth > maxDepth) { output.add(EffectiveOption(path, EffectiveValueKind.TOO_DEEP)); return }
        when (value) {
            is JsonNull -> output.add(EffectiveOption(path, EffectiveValueKind.NULL))
            is JsonPrimitive -> if (value.content.length > 4096) output.add(EffectiveOption(path, EffectiveValueKind.TOO_LONG))
                else output.add(EffectiveOption(path, EffectiveValueKind.SCALAR, value.toString()))
            is JsonObject -> if (value.isEmpty()) output.add(EffectiveOption(path, EffectiveValueKind.EMPTY_OBJECT))
                else {
                    for ((key, item) in value) {
                        if (truncated) break
                        if (key.length > 512) {
                            if (output.size >= limit) { truncated = true; break }
                            output.add(EffectiveOption("$path/…", EffectiveValueKind.PATH_TOO_LONG))
                        } else visit(item, "$path/${key.replace("~", "~0").replace("/", "~1")}", depth + 1)
                    }
                }
            is JsonArray -> if (value.isEmpty()) output.add(EffectiveOption(path, EffectiveValueKind.EMPTY_ARRAY))
                else {
                    for ((index, item) in value.withIndex()) {
                        if (truncated) break
                        visit(item, "$path/$index", depth + 1)
                    }
                }
        }
    }
    for ((key, value) in root) {
        if (truncated) break
        if (key.length > 512) {
            if (output.size >= limit) { truncated = true; break }
            output.add(EffectiveOption("/…", EffectiveValueKind.PATH_TOO_LONG))
        } else visit(value, "/${key.replace("~", "~0").replace("/", "~1")}", 1)
    }
    if (truncated) output.add(EffectiveOption("", EffectiveValueKind.LIMIT_REACHED))
    return output
}
