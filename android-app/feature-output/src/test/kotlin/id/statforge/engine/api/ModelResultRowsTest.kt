package id.statforge.engine.api

import kotlinx.serialization.json.Json
import kotlinx.serialization.json.jsonObject
import org.junit.Assert.*
import org.junit.Test

class ModelResultRowsTest {
    private fun parse(json: String) = modelResultRows(Json.parseToJsonElement(json).jsonObject)

    @Test fun preservesEntitiesFieldsValuesAndOrderWithoutInferringMeaning() {
        val rows = parse("""{"node_stats":{"c1":{"r2":0.42,"q2":null}},"edge_stats":{"c1->c2":{"beta":-0.25,"p":0.004}},"flags":{"converged":true,"label":"ready"}}""")
        assertEquals(listOf("r2", "q2", "beta", "p", "converged", "label"), rows.map { it.field })
        assertEquals(listOf("0.42", null, "-0.25", "0.004", "true", "ready"), rows.map { it.text })
        assertEquals(ModelValueKind.MISSING, rows[1].kind)
        assertEquals("c1->c2", rows[2].entity)
        assertEquals(ModelResultSection.FLAG, rows.last().section)
    }
    @Test fun retainsUnsupportedOrInvalidShapesAsExplicitRows() {
        val rows = parse("""{"node_stats":{"n":{"complex":[1,2]},"empty":{},"bad":42},"edge_stats":[],"flags":{"nested":{"x":1}}}""")
        assertEquals(listOf(ModelValueKind.NESTED, ModelValueKind.EMPTY_RECORD, ModelValueKind.NESTED, ModelValueKind.INVALID_SECTION, ModelValueKind.NESTED), rows.map { it.kind })
        assertEquals("bad", rows[2].entity)
        assertEquals(ModelResultSection.EDGE, rows[3].section)
        assertTrue(parse("""{"node_stats":{},"edge_stats":{},"flags":{}}""").isEmpty())
    }
}
