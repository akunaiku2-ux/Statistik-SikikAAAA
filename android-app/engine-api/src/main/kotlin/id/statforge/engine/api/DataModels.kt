package id.statforge.engine.api

import kotlinx.serialization.SerialName
import kotlinx.serialization.Serializable
import kotlinx.serialization.json.JsonElement
import kotlinx.serialization.json.JsonObject
import kotlinx.serialization.json.jsonPrimitive

@Serializable
data class DatasetInfo(
    @SerialName("dataset_id") val datasetId: String,
    val name: String,
    @SerialName("n_rows") val rowCount: Long,
    @SerialName("n_cols") val columnCount: Int,
    val revision: Long,
    @SerialName("can_undo") val canUndo: Boolean,
    @SerialName("can_redo") val canRedo: Boolean,
    @SerialName("filter_active") val filterActive: Boolean,
    @SerialName("weight_col") val weightColumn: JsonElement? = null,
    @SerialName("split_cols") val splitColumns: List<JsonElement>,
    val columns: List<DatasetColumn>,
)

@Serializable
data class DatasetColumn(
    val index: Int, val name: String, val label: String? = null,
    val dtype: String, val measure: String,
    @SerialName("value_labels") val valueLabels: Map<String, String> = emptyMap(),
    @SerialName("user_missing") val userMissing: List<JsonElement> = emptyList(),
    @SerialName("n_missing") val missingCount: Long,
)

@Serializable
data class RowsWindow(
    @SerialName("dataset_id") val datasetId: String,
    val revision: Long, val offset: Long,
    @SerialName("row_count") val rowCount: Int,
    val columns: List<WindowColumn>,
)

@Serializable
data class WindowColumn(
    val index: Int, val name: String, val values: List<JsonElement>,
    @SerialName("user_missing_flags") val userMissingFlags: List<Boolean>,
)

@Serializable
data class JobStatus(
    val state: String, val progress: Int, val stage: String,
    val result: AnalysisResult? = null, val error: EngineError? = null,
)

@Serializable
data class AnalysisResult(
    val contract: String,
    @SerialName("method_id") val methodId: String,
    val profile: String, val seed: ULong,
    @SerialName("engine_version") val engineVersion: String,
    @SerialName("options_effective") val optionsEffective: JsonObject,
    val warnings: List<ResultWarning>,
    // Keep blocks as JSON objects: newer block kinds must not break older clients.
    val blocks: List<JsonObject>,
    val references: List<JournalReference>,
) {
    /** Only known kinds are suitable for the current renderer; others remain available for diagnostics. */
    fun knownBlocks(): List<JsonObject> = blocks.filter { block ->
        val kind = block["type"]
        kind is kotlinx.serialization.json.JsonPrimitive && kind.isString &&
            kind.jsonPrimitive.content in setOf("table", "chart", "text", "model_result")
    }
}

@Serializable
data class ResultWarning(
    val code: String,
    @SerialName("message_id") val messageId: String,
    @SerialName("message_en") val messageEn: String,
    @SerialName("split_group") val splitGroup: JsonElement? = null,
    @SerialName("command_index") val commandIndex: JsonElement? = null,
    @SerialName("source_line") val sourceLine: JsonElement? = null,
    @SerialName("method_id") val methodId: JsonElement? = null,
)

@Serializable
data class JournalReference(
    val id: String,
    @SerialName("citation_text") val citationText: String,
    val doi: String? = null, val url: String? = null,
    @SerialName("why_id") val whyId: String,
    @SerialName("why_en") val whyEn: String,
    val verified: Boolean,
    @SerialName("command_index") val commandIndex: JsonElement? = null,
    @SerialName("source_line") val sourceLine: JsonElement? = null,
    @SerialName("method_id") val methodId: JsonElement? = null,
)
