package id.statforge.engine.api

import kotlinx.serialization.json.JsonNull
import kotlinx.serialization.json.JsonPrimitive
import org.junit.Assert.*
import org.junit.Test

class CellEditTest {
    @Test fun preservesTypedValuesAndExplicitMissing() {
        assertEquals(JsonPrimitive(""), parseCellEdit("str", "", false))
        assertEquals(JsonPrimitive("  text  "), parseCellEdit("str", "  text  ", false))
        assertEquals(JsonPrimitive(Long.MIN_VALUE), parseCellEdit("i64", "-9223372036854775808", false))
        assertEquals("1.2345678901234567", parseCellEdit("f64", "1.2345678901234567", false).toString())
        assertEquals(JsonPrimitive(true), parseCellEdit("bool", "true", false))
        assertEquals(JsonNull, parseCellEdit("str", "ignored", true))
    }
    @Test fun refusesUnrepresentableOrAmbiguousInput() {
        listOf("NaN", "Infinity", "1e999", "1e-999", "01", "+1", "1.", "true", "").forEach { assertNull(it, parseCellEdit("f64", it, false)) }
        listOf("1.0", "9223372036854775808", "0x10").forEach { assertNull(it, parseCellEdit("i64", it, false)) }
        assertNull(parseCellEdit("bool", "yes", false)); assertNull(parseCellEdit("date", "1", false))
        assertNull(parseCellEdit("date", "", true)); assertNull(parseCellEdit("str", "\uD800", false))
        assertNull(parseCellEdit("str", "x".repeat(4097), false))
    }
}
