package id.statforge.engine.api

import org.junit.Assert.*
import org.junit.Test

class ResultRowWindowTest {
    @Test fun coversRowsWithoutOverlapOrTruncation() {
        assertNull(resultRowWindow(0, 0))
        assertEquals(0..49, resultRowWindow(101, 0))
        assertEquals(50..99, resultRowWindow(101, 1))
        assertEquals(100..100, resultRowWindow(101, 2))
        assertEquals(2_147_483_600..2_147_483_646, resultRowWindow(Int.MAX_VALUE, 42_949_672))
    }
    @Test fun rejectsOutOfBoundsAndInvalidParameters() {
        assertThrows(IllegalArgumentException::class.java) { resultRowWindow(0, 1) }
        assertThrows(IllegalArgumentException::class.java) { resultRowWindow(100, 2) }
        assertThrows(IllegalArgumentException::class.java) { resultRowWindow(-1, 0) }
        assertThrows(IllegalArgumentException::class.java) { resultRowWindow(10, Int.MAX_VALUE, Int.MAX_VALUE) }
    }
}
