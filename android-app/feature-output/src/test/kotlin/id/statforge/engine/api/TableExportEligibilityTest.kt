package id.statforge.engine.api

import kotlinx.serialization.json.Json
import kotlinx.serialization.json.jsonObject
import org.junit.Assert.*
import org.junit.Test

class TableExportEligibilityTest {
    private fun allowed(source: String) = canExportResultTable(Json.parseToJsonElement(source).jsonObject)

    @Test fun acceptsRectangularScalarsAndCoreHeaderFallback() {
        assertTrue(allowed("""{"columns":[{"label":"A"},{"key":"b"}],"rows":[[1,"x"],[null,true]]}"""))
        assertTrue(allowed("""{"columns":[],"rows":[]}"""))
    }

    @Test fun rejectsMissingHeadersMalformedRowsAndNestedCells() {
        assertFalse(allowed("{}"))
        assertFalse(allowed("""{"columns":[{}],"rows":[[1]]}"""))
        assertFalse(allowed("""{"columns":[{"label":5}],"rows":[[1]]}"""))
        assertFalse(allowed("""{"columns":[{"label":"A"}],"rows":[[1,2]]}"""))
        assertFalse(allowed("""{"columns":[{"label":"A"}],"rows":[[{"value":1}]]}"""))
        assertFalse(allowed("""{"columns":[{"label":"A"}],"rows":[[[1,2]]]}"""))
    }

    @Test fun limitsRowsColumnsCellsAndText() {
        val column = """{"label":"A"}"""
        assertFalse(allowed("""{"columns":[${List(201) { column }.joinToString(",")}],"rows":[]}"""))
        assertFalse(allowed("""{"columns":[$column],"rows":[${List(20_001) { "[1]" }.joinToString(",")}]}"""))
        val cols = List(100) { column }.joinToString(",")
        val row = "[" + List(100) { "1" }.joinToString(",") + "]"
        assertTrue(allowed("""{"columns":[$cols],"rows":[${List(1_000) { row }.joinToString(",")}]}"""))
        assertFalse(allowed("""{"columns":[$cols],"rows":[${List(1_001) { row }.joinToString(",")}]}"""))
        assertFalse(allowed("""{"columns":[$column],"rows":[["${"x".repeat(32_769)}"]]}"""))
    }
}
