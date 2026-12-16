package id.statforge.engine.api

import kotlinx.serialization.json.JsonNull
import kotlinx.serialization.json.JsonPrimitive
import org.junit.Assert.assertEquals
import org.junit.Test

class CellMissingTest {
    @Test fun classifiesFlagsWithoutDiscardingStoredValues() {
        assertEquals(CellMissing.NONE, cellMissing(JsonPrimitive(0), false))
        assertEquals(CellMissing.NONE, cellMissing(JsonPrimitive(""), false))
        assertEquals(CellMissing.USER, cellMissing(JsonPrimitive(99), true))
        assertEquals(CellMissing.SYSTEM, cellMissing(JsonNull, false))
        assertEquals(CellMissing.SYSTEM_AND_USER, cellMissing(JsonNull, true))
    }
}
