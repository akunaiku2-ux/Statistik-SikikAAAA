package id.statforge.engine.api

import org.junit.Assert.*
import org.junit.Test

class ColumnWindowTest {
    private fun columns(n: Int) = (0 until n).map { DatasetColumn(it * 2, "v$it", dtype = "f64", measure = "scale", missingCount = 0) }

    @Test fun boundsWindowsAndPreservesRealColumnIndices() {
        val columns = columns(23)
        assertEquals((0 until 10).map { it * 2 }, columnWindow(columns, 0).map { it.index })
        assertEquals((10 until 20).map { it * 2 }, columnWindow(columns, 10).map { it.index })
        assertEquals(listOf(40, 42, 44), columnWindow(columns, 20).map { it.index })
        assertTrue(columnWindow(emptyList(), 0).isEmpty())
    }

    @Test fun rejectsMisalignedOrOutOfRangeOffsets() {
        val columns = columns(23)
        listOf(-10, 1, 23, 30).forEach { bad ->
            assertThrows(IllegalArgumentException::class.java) { columnWindow(columns, bad) }
        }
    }
}
