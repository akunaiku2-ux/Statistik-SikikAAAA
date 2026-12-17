package id.statforge.engine.api

import kotlinx.serialization.json.JsonPrimitive
import org.junit.Assert.*
import org.junit.Test

class OptionInputTest {
    private val numeric = MethodOption("n", "int", JsonPrimitive(1), advanced = false, min = JsonPrimitive(0), max = JsonPrimitive(100), labelId = "N", labelEn = "N")
    @Test fun validatesIntegersAndBounds() {
        assertEquals(JsonPrimitive(42L), parseOptionInput(numeric, "42"))
        assertNull(parseOptionInput(numeric, "1.2"))
        assertNull(parseOptionInput(numeric, "101"))
        assertNull(parseOptionInput(numeric, "99999999999999999999999999"))
    }
    @Test fun rejectsNonFiniteAndInvalidFloats() {
        val option = numeric.copy(type = "float", min = null, max = null)
        assertEquals(JsonPrimitive(0.5), parseOptionInput(option, "0.5"))
        assertNull(parseOptionInput(option, "NaN"))
        assertNull(parseOptionInput(option, "1e9999"))
        assertNull(parseOptionInput(option, "1e-9999"))
        assertNull(parseOptionInput(option, "1".repeat(129)))
        assertEquals(JsonPrimitive(0.0), parseOptionInput(option, "0e-9999"))
    }
    @Test fun boundsStringsAndRejectsInvalidUnicode() {
        val option = numeric.copy(type = "string")
        assertNotNull(parseOptionInput(option, "x".repeat(MAX_OPTION_INPUT_CHARS)))
        assertNull(parseOptionInput(option, "x".repeat(MAX_OPTION_INPUT_CHARS + 1)))
        assertNull(parseOptionInput(option, "\uD800"))
        assertEquals(JsonPrimitive("家庭 😀"), parseOptionInput(option, "家庭 😀"))
    }
    @Test fun keepsStringsIncludingEmptyStrings() {
        assertEquals(JsonPrimitive(""), parseOptionInput(numeric.copy(type = "string"), ""))
        assertNull(parseOptionInput(numeric.copy(type = "enum"), "unknown"))
    }
}
