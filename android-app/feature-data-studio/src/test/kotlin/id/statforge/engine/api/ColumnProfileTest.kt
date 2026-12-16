package id.statforge.engine.api

import org.junit.Assert.*
import org.junit.Test

class ColumnProfileTest {
    @Test fun readsKnownValuesAndIgnoresNewFields() {
        val value = parseColumnProfile("""{"missing_count":2,"n_unique":4,"stats":{"mean":2.5,"ignored":{"x":1}},"sparkline_bins":[0,2,4],"future":true}""")
        assertEquals(2L, value.missingCount)
        assertEquals(4L, value.uniqueCount)
        assertEquals("2.5", value.stats["mean"])
        assertFalse(value.stats.containsKey("ignored"))
        assertEquals(listOf(0.0, 2.0, 4.0), value.sparkline)
    }
    @Test fun invalidOrUnknownShapesDoNotBecomeFakeNumbers() {
        val value = parseColumnProfile("""{"missing_count":"2","n_unique":-1,"stats":null,"sparkline_bins":["3",null,-1,{"count":2}]}""")
        assertNull(value.missingCount)
        assertNull(value.uniqueCount)
        assertTrue(value.stats.isEmpty())
        assertTrue(value.sparkline.isEmpty())
    }
    @Test fun rejectsNonObjects() {
        assertThrows(IllegalArgumentException::class.java) { parseColumnProfile("[]") }
    }
}
