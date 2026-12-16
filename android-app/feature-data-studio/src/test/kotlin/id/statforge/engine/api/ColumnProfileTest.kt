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
        assertTrue(value.unsupportedStats)
        assertEquals(listOf(0.0, 2.0, 4.0), value.sparkline)
        assertEquals(listOf("0", "2", "4"), value.sparklineValues)
    }
    @Test fun invalidOrUnknownShapesDoNotBecomeFakeNumbers() {
        val value = parseColumnProfile("""{"missing_count":"2","n_unique":-1,"stats":null,"sparkline_bins":["3",null,-1,{"count":2}]}""")
        assertNull(value.missingCount)
        assertNull(value.uniqueCount)
        assertTrue(value.stats.isEmpty())
        assertTrue(value.sparkline.isEmpty())
        assertTrue(value.unsupportedSparkline)
    }
    @Test fun mixedInvalidBinsNeverShiftTheDistribution() {
        for (bins in listOf("[1,null,2]", "[1,1e-400,2]", "[1,-1,2]", "{}")) {
            val profile = parseColumnProfile("""{"sparkline_bins":$bins}""")
            assertTrue(profile.unsupportedSparkline)
            assertTrue(profile.sparkline.isEmpty())
        }
        assertFalse(parseColumnProfile("""{"sparkline_bins":null}""").unsupportedSparkline)
        assertFalse(parseColumnProfile("{}").unsupportedSparkline)
    }
    @Test fun textPreservesExactEngineNumbers() {
        val profile = parseColumnProfile("""{"sparkline_bins":[9007199254740993,1.234567890123456789]}""")
        assertEquals(listOf("9007199254740993", "1.234567890123456789"), profile.sparklineValues)
    }
    @Test fun rejectsNonObjects() {
        assertThrows(IllegalArgumentException::class.java) { parseColumnProfile("[]") }
    }
    @Test fun denseDistributionsRemainAvailableAsTextWithoutDrawing() {
        val bins = (1..501).joinToString(",")
        val profile = parseColumnProfile("""{"sparkline_bins":[$bins]}""")
        assertFalse(canDrawProfileDistribution(profile))
        assertEquals("501", profile.sparklineValues.last())
        assertTrue(canDrawProfileDistribution(parseColumnProfile("""{"sparkline_bins":[1,2]}""")))
        assertFalse(canDrawProfileDistribution(parseColumnProfile("{}")))
    }

    @Test fun unknownStatisticsAreNotSilentlyTreatedAsComplete() {
        assertTrue(parseColumnProfile("""{"stats":{"count":2,"nested":[1,2]}}""").unsupportedStats)
        assertTrue(parseColumnProfile("""{"stats":{"value":null}}""").unsupportedStats)
        assertTrue(parseColumnProfile("""{"stats":[]}""").unsupportedStats)
        assertFalse(parseColumnProfile("""{"stats":{"count":2}}""").unsupportedStats)
        assertFalse(parseColumnProfile("""{"stats":null}""").unsupportedStats)
    }

}
