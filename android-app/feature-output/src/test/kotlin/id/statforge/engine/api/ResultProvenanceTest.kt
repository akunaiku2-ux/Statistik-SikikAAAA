package id.statforge.engine.api

import kotlinx.serialization.json.JsonNull
import kotlinx.serialization.json.JsonPrimitive
import org.junit.Assert.*
import org.junit.Test

class ResultProvenanceTest {
    @Test fun acceptsPositiveNumericPositionsAndNonemptyMethodOnly() {
        val p = resultProvenance(JsonPrimitive(2), JsonPrimitive(7), JsonPrimitive("general.descriptives.summary"))
        assertEquals(2, p.commandIndex)
        assertEquals(7, p.sourceLine)
        assertEquals("general.descriptives.summary", p.methodId)
    }
    @Test fun rejectsMalformedOrUnsafeFieldsWithoutInventingDefaults() {
        assertEquals(ResultProvenance(null, null, null), resultProvenance(JsonPrimitive("2"), JsonPrimitive(-1), JsonPrimitive("bad\nname")))
        assertEquals(ResultProvenance(null, null, null), resultProvenance(JsonNull, JsonPrimitive(true), JsonPrimitive("x".repeat(201))))
    }
}
