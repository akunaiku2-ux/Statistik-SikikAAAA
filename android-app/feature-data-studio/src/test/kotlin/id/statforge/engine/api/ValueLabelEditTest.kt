package id.statforge.engine.api

import org.junit.Assert.*
import org.junit.Test

class ValueLabelEditTest {
    @Test fun preservesExistingLabelsAndExactCodeText() {
        assertEquals(mapOf("1" to "One", "01" to "Zero one"), appendValueLabel(mapOf("1" to "One"), "01", "Zero one"))
        assertEquals(mapOf("A" to "  label  "), appendValueLabel(emptyMap(), "A", "  label  "))
    }
    @Test fun editAndRemoveOnlyTheSelectedLabel() {
        val original = mapOf("1" to "One", "2" to "Two")
        assertEquals(mapOf("1" to "First", "2" to "Two"), updateValueLabel(original, "1", "First"))
        assertEquals(mapOf("2" to "Two"), updateValueLabel(original, "1", null))
        assertNull(updateValueLabel(original, "3", "Three"))
        assertNull(updateValueLabel(original, "1", "One"))
        assertNull(updateValueLabel(original, "1", "  "))
        assertNull(updateValueLabel(original, "1", "\uD800"))
        assertNull(updateValueLabel((0..1024).associate { "$it" to "value" }, "1", null))
    }
    @Test fun rejectsDuplicatesInvalidUnicodeAndOversizedValues() {
        assertNull(appendValueLabel(mapOf("1" to "One"), "1", "Other"))
        assertNull(appendValueLabel(emptyMap(), "", "Label"))
        assertNull(appendValueLabel(emptyMap(), "A", "   "))
        assertNull(appendValueLabel(emptyMap(), "x".repeat(121), "Label"))
        assertNull(appendValueLabel(emptyMap(), "A", "x".repeat(1025)))
        assertNull(appendValueLabel(emptyMap(), "\uD800", "Label"))
        assertNull(appendValueLabel((0..1023).associate { "$it" to "value" }, "1024", "value"))
    }
}
