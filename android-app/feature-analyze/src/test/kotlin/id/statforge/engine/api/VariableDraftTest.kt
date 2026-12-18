package id.statforge.engine.api

import kotlinx.serialization.json.JsonPrimitive
import org.junit.Assert.*
import org.junit.Test

class VariableDraftTest {
    private val slot = MethodSlot("x", "X", "X", SlotAcceptance(listOf("scale"), listOf("f64")), 1, 2, true)
    private val method = Method("m", "general", "test", "M", "M", "", "", "implemented", listOf("neutral"), listOf(slot), emptyList())
    private val columns = listOf(DatasetColumn(0, "x", null, "f64", "scale", missingCount = 0), DatasetColumn(1, "y", null, "f64", "scale", missingCount = 0))
    private val dataset = DatasetInfo("id", "Data", 2, 2, 1, false, false, false, splitColumns = emptyList(), columns = columns)
    private val form = AnalysisForm(method, dataset, "neutral", mapOf("x" to listOf("y")))

    @Test fun roundTripOnlyRestoresRolesAndAllowsIncompleteForms() {
        val draft = requireNotNull(decodeVariableDraft(requireNotNull(encodeVariableDraft(form))))
        val current = form.copy(dataset = dataset.copy(datasetId = "reopened"), roles = emptyMap(), seed = 99u)
        val restored = requireNotNull(restoreVariableDraft(draft, current))
        assertEquals(listOf("y"), restored.roles["x"])
        assertEquals(99uL, restored.seed)
        val incomplete = form.copy(roles = emptyMap())
        assertNotNull(restoreVariableDraft(requireNotNull(decodeVariableDraft(requireNotNull(encodeVariableDraft(incomplete)))), incomplete))
    }

    @Test fun refusesDifferentSchemaAndUnsupportedSelections() {
        val draft = requireNotNull(decodeVariableDraft(requireNotNull(encodeVariableDraft(form))))
        assertNull(restoreVariableDraft(draft, form.copy(dataset = dataset.copy(rowCount = 3))))
        assertNull(restoreVariableDraft(draft, form.copy(dataset = dataset.copy(revision = 2))))
        assertNull(restoreVariableDraft(draft, form.copy(dataset = dataset.copy(columns = columns.map { it.copy(measure = "nominal") }))))
        assertNull(restoreVariableDraft(draft, form.copy(method = method.copy(id = "other"))))
        assertNull(restoreVariableDraft(draft.copy(roles = mapOf("x" to listOf("missing"))), form))
        assertNull(restoreVariableDraft(draft.copy(roles = mapOf("x" to listOf("x", "x"))), form))
        assertNull(restoreVariableDraft(draft.copy(roles = mapOf("unknown" to listOf("x"))), form))
        assertNull(encodeVariableDraft(form.copy(dataset = dataset.copy(filterActive = true))))
        assertNull(encodeVariableDraft(form.copy(dataset = dataset.copy(weightColumn = JsonPrimitive("x")))))
        assertNull(variableDraftSchema(dataset.copy(name = "x".repeat(250_001))))
    }

    @Test fun malformedFutureAndOversizedDraftsAreNotPartiallyRead() {
        val cases = listOf("", "{}", "{\"version\":2}", "x".repeat(65_537),
            """{"version":1,"method":"m","schema":"${"a".repeat(64)}","roles":{"x":[null]}}""",
            """{"version":1,"method":"m","schema":"${"a".repeat(64)}","roles":{"x":"x"}}""")
        cases.forEach { assertNull(decodeVariableDraft(it)) }
    }

    @Test fun schemaHashDistinguishesUnpairedSurrogatesAndFieldBoundaries() {
        assertNotEquals(variableDraftSchema(dataset.copy(name = "\uD800")), variableDraftSchema(dataset.copy(name = "\uD801")))
        assertNotEquals(variableDraftSchema(dataset.copy(name = "A")), variableDraftSchema(dataset.copy(name = "A0")))
    }
}
