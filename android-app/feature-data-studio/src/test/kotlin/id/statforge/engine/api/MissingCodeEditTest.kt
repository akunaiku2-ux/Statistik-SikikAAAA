package id.statforge.engine.api

import kotlinx.serialization.json.*
import org.junit.Assert.*
import org.junit.Test

class MissingCodeEditTest {
    @Test fun preservesExistingCodesAndAddsTypedValue() {
        val old = listOf(JsonPrimitive(99), JsonPrimitive(-1))
        assertEquals(old + JsonPrimitive(7), appendMissingCode("i64", old, "7"))
        assertEquals(listOf(JsonPrimitive("A"), JsonPrimitive("")), appendMissingCode("str", listOf(JsonPrimitive("A")), ""))
        assertEquals(listOf(JsonPrimitive(false), JsonPrimitive(true)), appendMissingCode("bool", listOf(JsonPrimitive(false)), "true"))
    }
    @Test fun comparesEngineNormalizedNumbersWithoutHidingInvalidTypes() {
        assertTrue(missingCodesMatch("f64", listOf(Json.parseToJsonElement("1.0")), listOf(Json.parseToJsonElement("1"))))
        assertFalse(missingCodesMatch("f64", listOf(JsonPrimitive(1)), listOf(JsonPrimitive("1"))))
        assertFalse(missingCodesMatch("i64", listOf(JsonPrimitive(1)), emptyList()))
    }
    @Test fun removesOnlyTheSelectedSupportedCode() {
        val original = listOf(JsonPrimitive(1), JsonPrimitive(2), JsonPrimitive(3))
        assertEquals(listOf(JsonPrimitive(1), JsonPrimitive(3)), removeMissingCode("i64", original, 1))
        assertNull(removeMissingCode("i64", original, -1))
        assertNull(removeMissingCode("i64", original, 3))
        assertNull(removeMissingCode("i64", listOf(JsonPrimitive(1), buildJsonObject { put("range", 2) }), 0))
        assertNull(removeMissingCode("date", original, 0))
        assertNull(removeMissingCode("i64", List(1025) { JsonPrimitive(it) }, 0))
    }
    @Test fun rejectsDuplicateUnknownAndMismatchedCodes() {
        assertNull(appendMissingCode("f64", listOf(Json.parseToJsonElement("1.0")), "1"))
        assertNull(appendMissingCode("i64", listOf(JsonPrimitive("1")), "2"))
        assertNull(appendMissingCode("str", listOf(JsonNull), "x"))
        assertNull(appendMissingCode("i64", listOf(buildJsonObject { put("range", 1) }), "2"))
        assertNull(appendMissingCode("date", emptyList(), "2"))
        assertNull(appendMissingCode("f64", emptyList(), "1e-999"))
        assertNull(appendMissingCode("bool", emptyList(), "yes"))
        assertNull(appendMissingCode("i64", List(1024) { JsonPrimitive(it) }, "2000"))
    }
}
