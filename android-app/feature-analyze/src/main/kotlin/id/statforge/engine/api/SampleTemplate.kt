package id.statforge.engine.api

import kotlinx.serialization.SerialName
import kotlinx.serialization.Serializable
import kotlinx.serialization.json.Json
import kotlinx.serialization.json.JsonArray
import kotlinx.serialization.json.JsonElement
import kotlinx.serialization.json.JsonPrimitive
import kotlinx.serialization.json.booleanOrNull
import kotlinx.serialization.json.decodeFromJsonElement

@Serializable
private data class QuickTemplate(
    @SerialName("sample_id") val sampleId: String,
    @SerialName("template_id") val templateId: String,
    @SerialName("template_version") val version: Int,
    @SerialName("method_id") val methodId: String,
    val profile: String,
    val roles: Map<String, List<String>>,
    val options: Map<String, JsonElement>,
)

/** Optional, versioned engine suggestions are never executed without form review/validation. */
fun sampleTemplateForm(sample: SampleDataset?, method: Method, dataset: DatasetInfo): AnalysisForm? {
    if (sample == null || !isMethodSelectable(method)) return null
    val raw = sample.quickTemplates as? JsonArray ?: return null
    val json = Json { ignoreUnknownKeys = true }
    val candidates = raw.mapNotNull { element ->
        runCatching { json.decodeFromJsonElement<QuickTemplate>(element) }.getOrNull()
    }.filter { it.sampleId == sample.id && it.methodId == method.id && it.version == 1 && it.templateId.isNotBlank() }
    // Ambiguous suggestions are not silently prioritized.
    val candidate = candidates.singleOrNull() ?: return null
    if (candidate.profile !in method.profilesSupported) return null
    val optionsByKey = method.options.associateBy { it.key }
    if (candidate.options.any { (key, value) ->
        val option = optionsByKey[key] ?: return@any true
        val primitive = value as? JsonPrimitive ?: return@any true
        when (option.type) {
            "bool" -> primitive.isString || primitive.booleanOrNull == null
            "string" -> !primitive.isString || parseOptionInput(option, primitive.content) == null
            "enum" -> value !in option.choices
            "int", "float" -> primitive.isString || parseOptionInput(option, primitive.content) == null
            else -> true
        }
    }) return null
    val form = AnalysisForm(method, dataset, candidate.profile, candidate.roles, candidate.options)
    return form.takeIf { it.problems().isEmpty() }
}
