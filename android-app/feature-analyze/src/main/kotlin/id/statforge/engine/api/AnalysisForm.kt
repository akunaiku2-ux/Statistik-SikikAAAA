package id.statforge.engine.api

import kotlinx.serialization.json.JsonElement

/** Pure form logic; the engine remains the authority for statistical validation. */
data class AnalysisForm(
    val method: Method,
    val dataset: DatasetInfo,
    val profile: String,
    val roles: Map<String, List<String>> = emptyMap(),
    val options: Map<String, JsonElement> = emptyMap(),
    val seed: ULong = 0uL,
    val model: JsonElement? = null,
) {
    fun problems(): List<FormProblem> = buildList {
        if (method.status != "implemented") add(FormProblem("method_unavailable"))
        if (profile !in method.profilesSupported) add(FormProblem("profile_unsupported"))
        val slots = method.slots.associateBy { it.key }
        val columns = dataset.columns.associateBy { it.name }
        roles.keys.filterNot { it in slots }.forEach { add(FormProblem("unknown_slot", it)) }
        options.keys.filterNot { key -> method.options.any { it.key == key } }
            .forEach { add(FormProblem("unknown_option", it)) }
        method.slots.forEach { slot ->
            val assigned = roles[slot.key].orEmpty()
            val minimum = maxOf(slot.min, if (slot.required) 1 else 0)
            if (assigned.size < minimum) add(FormProblem("too_few", slot.key))
            if (assigned.size > slot.max) add(FormProblem("too_many", slot.key))
            if (assigned.size != assigned.distinct().size) add(FormProblem("duplicate_column", slot.key))
            assigned.forEach { name ->
                val column = columns[name]
                when {
                    column == null -> add(FormProblem("unknown_column", slot.key, name))
                    column.measure !in slot.accepts.measures || column.dtype !in slot.accepts.dtypes ->
                        add(FormProblem("incompatible_column", slot.key, name))
                }
            }
        }
    }

    /** Uses profile-specific defaults, falling back to the catalog default. */
    fun request(): MethodRequest {
        require(problems().isEmpty()) { "Form is not ready for engine validation" }
        return MethodRequest(
            methodId = method.id, datasetId = dataset.datasetId, profile = profile,
            roles = roles.toMap(),
            options = method.options.associate { it.key to (options[it.key] ?: it.defaultByProfile[profile] ?: it.defaultValue) },
            seed = seed, model = model,
        )
    }
}

data class FormProblem(val code: String, val field: String? = null, val column: String? = null)
