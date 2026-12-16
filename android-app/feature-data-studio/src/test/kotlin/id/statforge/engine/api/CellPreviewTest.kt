package id.statforge.engine.api

import org.junit.Assert.*
import org.junit.Test

class CellPreviewTest {
    @Test fun distinguishesCompleteAndTruncatedValues() {
        assertEquals(CellPreview("abc", false), cellPreview("abc", 3))
        assertEquals(CellPreview("abc", true), cellPreview("abcd", 3))
        assertThrows(IllegalArgumentException::class.java) { cellPreview("value", 0) }
    }
    @Test fun neverSplitsSurrogatePairAtTheLimit() {
        val musicalSymbol = "\uD834\uDD1E"
        assertEquals(CellPreview("a", true), cellPreview("a${musicalSymbol}b", 2))
        assertEquals(CellPreview("a$musicalSymbol", true), cellPreview("a${musicalSymbol}b", 3))
    }
}
