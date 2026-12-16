package id.statforge.engine.api

import java.util.Locale
import kotlinx.serialization.json.Json
import kotlinx.serialization.json.JsonNull
import kotlinx.serialization.json.JsonPrimitive
import org.junit.Assert.*
import org.junit.Test

class ResultFormattingTest {
    @Test fun formatsNumbersAndMissingValues() {
        assertEquals("12.35", formatResultCell(JsonPrimitive(12.345), "num", 2, Locale.US))
        assertEquals("12", formatResultCell(JsonPrimitive(12.0), "int", 2, Locale.US))
        assertEquals("—", formatResultCell(JsonNull, "num", 2, Locale.US))
        assertEquals("12.3", formatResultCell(JsonPrimitive("12.3"), "num", 2, Locale.US))
    }
    @Test fun formatsPValuesAndLocaleWithoutInventingValues() {
        assertEquals("< .001", formatResultCell(JsonPrimitive(0.0005), "p", 3, Locale.US))
        assertEquals(".024", formatResultCell(JsonPrimitive(0.024), "p", 3, Locale.US))
        assertEquals("12,35", formatResultCell(JsonPrimitive(12.345), "num", 2, Locale("id", "ID")))
        assertEquals("2", formatResultCell(JsonPrimitive(2), "p", 3, Locale.US))
    }
    @Test fun unsupportedValuesCanBeDistinguishedFromMissing() {
        val label = "unsupported"
        assertEquals("—", formatResultCell(JsonNull, "num", 2, Locale.US, label))
        assertEquals(label, formatResultCell(Json.parseToJsonElement("{\"unexpected\":1}"), "num", 2, Locale.US, label))
        assertEquals(label, formatResultCell(Json.parseToJsonElement("1e-999999"), "num", 2, Locale.US, label))
        assertEquals("5", formatResultCell(JsonPrimitive(5), "int", 0, Locale.US, label))
    }
    @Test fun rejectsNumbersOutsideFiniteDoubleRangeWithoutFabricatingZero() {
        assertEquals("—", formatResultCell(Json.parseToJsonElement("1e999999"), "num", 2, Locale.US))
        assertEquals("—", formatResultCell(Json.parseToJsonElement("1".repeat(5000)), "num", 2, Locale.US))
        assertEquals("—", formatResultCell(Json.parseToJsonElement("1e-999999"), "p", 3, Locale.US))
        assertEquals("< .001", formatResultCell(Json.parseToJsonElement("5e-324"), "p", 3, Locale.US))
    }

}
