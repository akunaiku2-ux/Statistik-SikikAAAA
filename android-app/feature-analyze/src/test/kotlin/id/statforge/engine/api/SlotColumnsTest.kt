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
        assertThrows(IllegalArgumentException::class.java) { slotColumnRange(1, 0, 0) }
    }
}
