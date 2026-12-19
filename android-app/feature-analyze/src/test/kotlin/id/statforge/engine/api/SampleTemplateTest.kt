package id.statforge.engine.api

import kotlinx.serialization.json.Json
import kotlinx.serialization.json.JsonPrimitive
import org.junit.Assert.*
import org.junit.Test

class SampleTemplateTest {
    private val method = ContractJson.methods("""{"contract":"1.0","methods":[{"id":"m","tier":"general","family":"x","title_id":"M","title_en":"M","description_id":"","description_en":"","status":"implemented","profiles_supported":["neutral"],"slots":[{"key":"variables","label_id":"V","label_en":"V","accepts":{"measures":["scale"],"dtypes":["f64"]},"min":1,"max":2,"required":true}],"options":[{"key":"flag","type":"bool","default":false,"advanced":false,"label_id":"F","label_en":"F"}]}]}""").methods.single()
    private val dataset = ContractJson.dataset("""{"dataset_id":"d","name":"D","n_rows":2,"n_cols":1,"revision":1,"can_undo":false,"can_redo":false,"filter_active":false,"split_cols":[],"columns":[{"index":0,"name":"x","dtype":"f64","measure":"scale","n_missing":0}]}""")
    private val template = """{"sample_id":"s","template_id":"s.m.v1","template_version":1,"method_id":"m","profile":"neutral","roles":{"variables":["x"]},"options":{"flag":true}}"""
    private fun sample(raw: String) = SampleDataset("s", "S", "S", "", "", listOf("m"), Json.parseToJsonElement(raw))

    @Test fun validTemplateBindsCurrentDatasetAndRemainsEditable() {
        val form = requireNotNull(sampleTemplateForm(sample("[$template]"), method, dataset))
        assertEquals("d", form.request().datasetId)
        assertEquals(listOf("x"), form.roles["variables"])
        assertEquals(JsonPrimitive(true), form.options["flag"])
        assertTrue(form.copy(roles = emptyMap()).problems().isNotEmpty())
    }

    @Test fun malformedFutureAmbiguousAndIncompatibleTemplatesFallBack() {
        val cases = listOf("{}", "[null]", "[$template,$template]",
            "[${template.replace("\"template_version\":1", "\"template_version\":2")}]",
            "[${template.replace("\"sample_id\":\"s\"", "\"sample_id\":\"other\"")}]",
            "[${template.replace("\"variables\":[\"x\"]", "\"variables\":[\"missing\"]")}]",
            "[${template.replace("\"flag\":true", "\"flag\":\"true\"")}]",
            "[${template.replace("\"flag\":true", "\"unknown\":true")}]",
            "[${template.replace("\"profile\":\"neutral\"", "\"profile\":\"other\"")}]")
        cases.forEach { assertNull(it, sampleTemplateForm(sample(it), method, dataset)) }
        assertNull(sampleTemplateForm(sample("[$template]"), method.copy(status = "planned"), dataset))
        assertNull(sampleTemplateForm(sample("[$template]"), method, dataset.copy(columns = dataset.columns.map { it.copy(measure = "nominal") })))
    }

    @Test fun stringTemplateOptionsObeyTheSameLimitsAsManualInput() {
        val stringMethod = method.copy(options = listOf(method.options.single().copy(type = "string")))
        fun withOption(value: String) = sample("[$template]").let { input ->
            val array = input.quickTemplates as kotlinx.serialization.json.JsonArray
            val entry = array.single() as kotlinx.serialization.json.JsonObject
            input.copy(quickTemplates = kotlinx.serialization.json.JsonArray(listOf(
                kotlinx.serialization.json.JsonObject(entry + ("options" to kotlinx.serialization.json.JsonObject(mapOf("flag" to JsonPrimitive(value)))))
            )))
        }
        assertNotNull(sampleTemplateForm(withOption("valid"), stringMethod, dataset))
        assertNull(sampleTemplateForm(withOption("x".repeat(MAX_OPTION_INPUT_CHARS + 1)), stringMethod, dataset))
        assertNull(sampleTemplateForm(withOption("\uD800"), stringMethod, dataset))
    }

    @Test fun malformedOptionalExtensionDoesNotBreakCatalog() {
        val input = """[{"id":"s","title_id":"S","title_en":"S","description_id":"","description_en":"","suitable_for":["m"],"quick_templates":{"future":true}}]"""
        val samples = ContractJson.samples(input)
        assertEquals(1, samples.size)
        assertNull(sampleTemplateForm(samples.single(), method, dataset))
    }
}
