package id.statforge.engine.api

import kotlinx.serialization.decodeFromString
import kotlinx.serialization.encodeToString
import kotlinx.serialization.Required
import kotlinx.serialization.SerialName
import kotlinx.serialization.Serializable
import kotlinx.serialization.json.Json
import kotlinx.serialization.json.JsonElement

/** Decodes additive contract changes without displaying engine diagnostics directly. */
object ContractJson {
    private val json = Json { ignoreUnknownKeys = true }
    fun methods(source: String): MethodCatalog = json.decodeFromString(source)
    fun samples(source: String): List<SampleDataset> = json.decodeFromString(source)
    fun validation(source: String): ValidationResult = json.decodeFromString(source)
    fun error(source: String): EngineError = json.decodeFromString(source)
    fun request(value: MethodRequest): String = json.encodeToString(value)
    fun dataset(source: String): DatasetInfo = json.decodeFromString<DatasetInfo>(source).also { info ->
        require(info.datasetId.isNotBlank() && info.rowCount >= 0 && info.revision >= 0) { "Invalid dataset metadata" }
        require(info.columnCount >= 0 && info.columnCount == info.columns.size) { "Invalid column count" }
        require(info.columns.all { it.index >= 0 && it.name.isNotBlank() && it.missingCount >= 0 }) { "Invalid column metadata" }
        require(info.columns.map { it.index }.distinct().size == info.columns.size &&
            info.columns.map { it.name }.distinct().size == info.columns.size) { "Duplicate columns" }
    }
    fun rows(source: String): RowsWindow = json.decodeFromString(source)
    fun job(source: String): JobStatus = json.decodeFromString(source)
    fun result(source: String): AnalysisResult = json.decodeFromString(source)
}

@Serializable
data class MethodCatalog(val contract: String, val methods: List<Method>)

@Serializable
data class Method(
    val id: String, val tier: String, val family: String,
    @SerialName("title_id") val titleId: String,
    @SerialName("title_en") val titleEn: String,
    @SerialName("description_id") val descriptionId: String,
    @SerialName("description_en") val descriptionEn: String,
    val status: String,
    @SerialName("profiles_supported") val profilesSupported: List<String>,
    val slots: List<MethodSlot>, val options: List<MethodOption>,
    val references: List<JsonElement> = emptyList(),
    @SerialName("supports_canvas") val supportsCanvas: Boolean = false,
)

@Serializable
data class MethodSlot(
    val key: String,
    @SerialName("label_id") val labelId: String,
    @SerialName("label_en") val labelEn: String,
    val accepts: SlotAcceptance, val min: Int, val max: Int, val required: Boolean,
)

@Serializable
data class SlotAcceptance(val measures: List<String>, val dtypes: List<String>)

@Serializable
data class MethodOption(
    val key: String, val type: String,
    @SerialName("default") val defaultValue: JsonElement,
    @SerialName("default_by_profile") val defaultByProfile: Map<String, JsonElement> = emptyMap(),
    val advanced: Boolean,
    val choices: List<JsonElement> = emptyList(),
    val min: JsonElement? = null, val max: JsonElement? = null,
    @SerialName("label_id") val labelId: String,
    @SerialName("label_en") val labelEn: String,
)

@Serializable
data class SampleDataset(
    val id: String,
    @SerialName("title_id") val titleId: String,
    @SerialName("title_en") val titleEn: String,
    @SerialName("description_id") val descriptionId: String,
    @SerialName("description_en") val descriptionEn: String,
    @SerialName("suitable_for") val suitableFor: List<String>,
    // Keep an optional extension as raw JSON: malformed or future templates must not
    // make the entire sample catalog unreadable.
    @SerialName("quick_templates") val quickTemplates: JsonElement? = null,
)

@Serializable
data class MethodRequest(
    @Required val contract: String = "1.0",
    @SerialName("method_id") val methodId: String,
    @SerialName("dataset_id") val datasetId: String,
    val profile: String,
    val roles: Map<String, List<String>>,
    val options: Map<String, JsonElement>,
    val seed: ULong,
    val model: JsonElement? = null,
)

@Serializable
data class ValidationResult(val ok: Boolean, val issues: List<ValidationIssue>)

@Serializable
data class ValidationIssue(
    val severity: String, val slot: String? = null, val column: String? = null,
    val code: String,
    @SerialName("message_id") val messageId: String,
    @SerialName("message_en") val messageEn: String,
    val fix: SuggestedAction? = null,
)

@Serializable
data class SuggestedAction(
    @SerialName("action_id") val actionId: String,
    @SerialName("label_id") val labelId: String,
    @SerialName("label_en") val labelEn: String,
    val payload: JsonElement? = null,
)

@Serializable
data class EngineError(
    val code: String,
    @SerialName("message_id") val messageId: String,
    @SerialName("message_en") val messageEn: String,
    @SerialName("suggested_actions") val suggestedActions: List<SuggestedAction> = emptyList(),
    // Deliberately do not deserialize `technical`; it must not leak into normal UI.
)
