package id.statforge.engine.api

import org.junit.Assert.*
import org.junit.Test

class SlotColumnsTest {
    private val slot = MethodSlot("x", "Variabel", "Variables", SlotAcceptance(listOf("scale"), listOf("f64")), 1, 3, true)
    private fun column(i: Int, name: String, label: String? = null, dtype: String = "f64", measure: String = "scale") =
        DatasetColumn(i, name, label, dtype, measure, missingCount = 0)

    @Test fun searchesOnlyCompatibleNamesAndLabelsInDatasetOrder() {
        val columns = listOf(column(0, "score", "First Score"), column(1, "age", "Score age", "i64"), column(2, "SCORE2"), column(3, "score3", measure = "nominal"))
        assertEquals(listOf("score", "SCORE2"), matchingSlotColumns(columns, slot, " Score ").map { it.name })
        assertEquals(listOf("score"), matchingSlotColumns(columns, slot, "FIRST").map { it.name })
        assertTrue(matchingSlotColumns(columns, slot, "absent").isEmpty())
        assertEquals(listOf("score", "SCORE2"), matchingSlotColumns(columns, slot, "").map { it.name })
    }
    @Test fun clampsPageWithoutOverflowsOrSkippedColumns() {
        assertNull(slotColumnRange(0, 0))
        assertEquals(0..29, slotColumnRange(61, -10))
        assertEquals(30..59, slotColumnRange(61, 1))
        assertEquals(60..60, slotColumnRange(61, Int.MAX_VALUE))
        assertEquals((Int.MAX_VALUE - 1)..(Int.MAX_VALUE - 1), slotColumnRange(Int.MAX_VALUE, Int.MAX_VALUE, 1))
        assertEquals(0..19, slotColumnRange(41, 0, 20))
        assertEquals(20..39, slotColumnRange(41, 1, 20))
        assertEquals(40..40, slotColumnRange(41, 99, 20))
        assertThrows(IllegalArgumentException::class.java) { slotColumnRange(1, 0, 0) }
    }
    @Test fun selectedPreviewIsBoundedAndNeverSplitsSurrogatePairs() {
        assertEquals(SelectedSlotPreview(emptyList(), 0, false), selectedSlotPreview(emptyList()))
        assertEquals(SelectedSlotPreview(listOf("a", "b", "c"), 1, false), selectedSlotPreview(listOf("a", "b", "c", "d")))
        assertEquals(SelectedSlotPreview(listOf("ab…"), 0, true), selectedSlotPreview(listOf("ab😀c"), maxChars = 3))
        assertEquals(SelectedSlotPreview(listOf("ab😀"), 0, false), selectedSlotPreview(listOf("ab😀"), maxChars = 4))
        assertThrows(IllegalArgumentException::class.java) { selectedSlotPreview(listOf("a"), maxChars = 0) }
    }

    @Test fun toggleRejectsUnknownIncompatibleAndExcessButAllowsRemoval() {
        val columns = listOf(column(0, "a"), column(1, "b"), column(2, "bad", dtype = "str"))
        val data = DatasetInfo("d", "Dataset", 1, 3, 1, false, false, false, splitColumns = emptyList(), columns = columns)
        val single = slot.copy(max = 1)
        val method = Method("m", "general", "test", "Metode", "Method", "", "", "implemented", listOf("neutral"), listOf(single), emptyList())
        val initial = AnalysisForm(method, data, "neutral")
        assertEquals(initial, toggleSlotColumn(initial, "unknown", "a"))
        assertEquals(initial, toggleSlotColumn(initial, "x", "bad"))
        assertEquals(initial, toggleSlotColumn(initial, "x", "absent"))
        val selected = toggleSlotColumn(initial, "x", "a")
        assertEquals(listOf("a"), selected.roles["x"])
        assertEquals(selected, toggleSlotColumn(selected, "x", "b"))
        assertTrue(toggleSlotColumn(selected, "x", "a").roles["x"].orEmpty().isEmpty())
    }

}
