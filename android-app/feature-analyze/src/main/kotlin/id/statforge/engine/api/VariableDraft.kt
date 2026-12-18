package id.statforge.engine.api

import java.security.MessageDigest
import kotlinx.serialization.json.Json
import kotlinx.serialization.json.JsonArray
import kotlinx.serialization.json.JsonNull
import kotlinx.serialization.json.JsonObject
import kotlinx.serialization.json.JsonPrimitive
import kotlinx.serialization.json.buildJsonArray
import kotlinx.serialization.json.buildJsonObject
import kotlinx.serialization.json.contentOrNull
import kotlinx.serialization.json.intOrNull
import kotlinx.serialization.json.put

private const val MAX_DRAFT_LENGTH = 65_536
private const val MAX_DRAFT_COLUMNS = 10_000
private const val MAX_SCHEMA_CHARS = 250_000L

/** Only variable selections are saved, not data values, options, seed, or an engine session. */
data class VariableDraft(val methodId: String, val schema: String, val roles: Map<String, List<String>>)

/** A conservative schema check, not proof that two datasets contain the same observations. */
fun variableDraftSchema(data: DatasetInfo): String? {
    if (data.filterActive || (data.weightColumn != null && data.weightColumn !is JsonNull) || data.splitColumns.isNotEmpty() ||
        data.columns.size > MAX_DRAFT_COLUMNS) return null
    val schemaChars = data.columns.fold(data.name.length.toLong()) { total, column ->
        total + column.name.length + column.dtype.length + column.measure.length
    }
    if (schemaChars > MAX_SCHEMA_CHARS) return null
    val digest = MessageDigest.getInstance("SHA-256")
    fun field(value: String) {
        // Prefix the exact UTF-16 length and code units so distinct strings cannot alias by concatenation or invalid surrogates.
        val size = value.length
        digest.update((size ushr 24).toByte()); digest.update((size ushr 16).toByte())
        digest.update((size ushr 8).toByte()); digest.update(size.toByte())
        value.forEach { ch -> digest.update((ch.code ushr 8).toByte()); digest.update(ch.code.toByte()) }
    }
    field(data.name); field(data.rowCount.toString()); field(data.revision.toString()); field(data.columns.size.toString())
    data.columns.forEach { column -> field(column.index.toString()); field(column.name); field(column.dtype); field(column.measure) }
    return digest.digest().joinToString("") { "%02x".format(it.toInt() and 0xff) }
}

fun encodeVariableDraft(form: AnalysisForm): String? {
    val schema = variableDraftSchema(form.dataset) ?: return null
    if (form.method.id.isBlank() || form.roles.size > 200) return null
    val candidate = VariableDraft(form.method.id, schema, form.roles)
    if (restoreVariableDraft(candidate, form) == null) return null
    val document = buildJsonObject {
        put("version", 1)
        put("method", candidate.methodId)
        put("schema", candidate.schema)
        put("roles", buildJsonObject {
            candidate.roles.forEach { (key, names) -> put(key, buildJsonArray { names.forEach { add(JsonPrimitive(it)) } }) }
        })
    }.toString()
    return document.takeIf { it.length <= MAX_DRAFT_LENGTH }
}

/** Invalid or future versions are rejected whole; callers must not overwrite them silently. */
fun decodeVariableDraft(source: String): VariableDraft? {
    if (source.length > MAX_DRAFT_LENGTH) return null
    return runCatching {
        val root = Json.parseToJsonElement(source) as? JsonObject ?: return null
        val version = root["version"] as? JsonPrimitive ?: return null
        if (version.isString || version.intOrNull != 1) return null
        val method = (root["method"] as? JsonPrimitive)?.takeIf { it.isString }?.contentOrNull?.takeIf { it.isNotBlank() } ?: return null
        val schema = (root["schema"] as? JsonPrimitive)?.takeIf { it.isString }?.contentOrNull ?: return null
        if (!schema.matches(Regex("[0-9a-f]{64}"))) return null
        val rawRoles = root["roles"] as? JsonObject ?: return null
        if (rawRoles.size > 200) return null
        val roles = rawRoles.mapValues { (_, value) ->
            val array = value as? JsonArray ?: return null
            if (array.size > MAX_DRAFT_COLUMNS) return null
            array.map { (it as? JsonPrimitive)?.takeIf { primitive -> primitive.isString }?.contentOrNull ?: return null }
        }
        VariableDraft(method, schema, roles)
    }.getOrNull()
}

/** Only compatible roles are restored; the engine still validates and the user explicitly runs. */
fun restoreVariableDraft(draft: VariableDraft, form: AnalysisForm): AnalysisForm? {
    if (draft.methodId != form.method.id || variableDraftSchema(form.dataset) != draft.schema || !isMethodSelectable(form.method)) return null
    val restored = form.copy(roles = draft.roles.mapValues { it.value.toList() })
    if (restored.problems().any { it.code != "too_few" }) return null
    return restored
}
