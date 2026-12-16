package id.statforge.engine.api

import kotlinx.serialization.json.Json
import kotlinx.serialization.json.jsonObject
import org.junit.Assert.*
import org.junit.Test

class TableShapeTest {
    private fun bad(json: String) = hasUnsupportedTableShape(Json.parseToJsonElement(json).jsonObject)
    @Test fun detectsMissingMalformedAndNonRectangularTables() {
        assertFalse(bad("""{"columns":[{},{}],"rows":[[1,null],[2,3]]}"""))
        assertFalse(bad("""{"columns":[],"rows":[]}"""))
        assertTrue(bad("{}"))
        assertTrue(bad("""{"columns":[{}],"rows":[[1,2]]}"""))
        assertTrue(bad("""{"columns":[{},{}],"rows":[[1]]}"""))
        assertTrue(bad("""{"columns":[{}],"rows":[null]}"""))
        assertTrue(bad("""{"columns":[null],"rows":[[1]]}"""))
    }
}
