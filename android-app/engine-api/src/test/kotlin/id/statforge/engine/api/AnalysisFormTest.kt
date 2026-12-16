package id.statforge.engine.api

import kotlinx.serialization.json.JsonPrimitive
import org.junit.Assert.*
import org.junit.Test

class AnalysisFormTest {
    private val column = DatasetColumn(0, "score", null, "f64", "scale", missingCount = 0)
    private val dataset = DatasetInfo("data", "Data", 10, 1, 1, false, false, false, splitColumns = emptyList(), columns = listOf(column))
    private val slot = MethodSlot("variables", "Variabel", "Variables", SlotAcceptance(listOf("scale"), listOf("f64")), 1, 2, true)
    private val option = MethodOption("level", "int", JsonPrimitive(1), mapOf("spss" to JsonPrimitive(2)), false, labelId = "Tingkat", labelEn = "Level")
    private val method = Method("general.example.test", "general", "example", "Contoh", "Example", "Deskripsi", "Description", "implemented", listOf("neutral", "spss"), listOf(slot), listOf(option))
    private val valid = AnalysisForm(method, dataset, "spss", mapOf("variables" to listOf("score")))

    @Test fun usesProfileDefaultAndExplicitOverride() {
        assertEquals(JsonPrimitive(2), valid.request().options["level"])
        assertEquals(JsonPrimitive(3), valid.copy(options = mapOf("level" to JsonPrimitive(3))).request().options["level"])
        assertEquals(JsonPrimitive(1), valid.copy(profile = "neutral").request().options["level"])
    }
    @Test fun blocksPlannedAndUnknownProfile() {
        val errors = valid.copy(method = method.copy(status = "planned"), profile = "new").problems().map { it.code }
        assertTrue("method_unavailable" in errors)
        assertTrue("profile_unsupported" in errors)
    }
    @Test fun checksRequiredCountAndUnknownFields() {
        val errors = valid.copy(roles = mapOf("other" to listOf("score")), options = mapOf("other" to JsonPrimitive(true))).problems().map { it.code }
        assertTrue("too_few" in errors)
        assertTrue("unknown_slot" in errors)
        assertTrue("unknown_option" in errors)
    }
    @Test fun checksColumnTypesAndDuplicates() {
        val wrong = dataset.copy(columns = listOf(column.copy(dtype = "str")))
        val errors = valid.copy(dataset = wrong, roles = mapOf("variables" to listOf("score", "score"))).problems().map { it.code }
        assertTrue("duplicate_column" in errors)
        assertTrue("incompatible_column" in errors)
    }
    @Test fun refusesInvalidRequest() {
        assertThrows(IllegalArgumentException::class.java) { valid.copy(roles = emptyMap()).request() }
    }
}
