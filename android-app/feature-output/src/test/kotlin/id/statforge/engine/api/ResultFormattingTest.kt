package id.statforge.engine.api

import java.util.Locale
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
}
