package id.statforge.engine.api

import kotlinx.serialization.json.JsonPrimitive
import org.junit.Assert.*
import org.junit.Test

class SplitSelectionTest {
    private val columns = (0..9).map { DatasetColumn(it, "v$it", dtype = "i64", measure = "scale", missingCount = 0) }
    private val dataset = DatasetInfo("d", "D", 0, 10, 1, false, false, false, null, emptyList(), columns)

    @Test fun orderedSelectionAndLimits() {
        assertEquals(listOf("v2", "v0"), currentSplitNames(dataset.copy(splitColumns = listOf(JsonPrimitive(2), JsonPrimitive(0)))))
        assertTrue(validSplitNames(dataset, listOf("v2", "v0")))
        assertTrue(validSplitNames(dataset, emptyList()))
        assertFalse(validSplitNames(dataset, listOf("v2", "v2")))
        assertFalse(validSplitNames(dataset, (0..8).map { "v$it" }))
        assertNull(currentSplitNames(dataset.copy(splitColumns = listOf(JsonPrimitive("2")))))
        assertNull(currentSplitNames(dataset.copy(splitColumns = listOf(JsonPrimitive(42)))))
        assertNull(currentSplitNames(dataset.copy(splitColumns = listOf(JsonPrimitive(0), JsonPrimitive(0)))))
        assertFalse(validSplitNames(dataset.copy(columns = columns + columns.first()), listOf("v0")))
        assertFalse(validSplitNames(dataset.copy(columns = columns.map { if (it.index == 0) it.copy(dtype = "future") else it }), listOf("v0")))
    }
}
