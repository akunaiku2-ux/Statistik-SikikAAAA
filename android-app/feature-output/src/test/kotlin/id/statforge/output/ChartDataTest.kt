package id.statforge.output

import kotlinx.serialization.json.Json
import kotlinx.serialization.json.jsonObject
import org.junit.Assert.*
import org.junit.Test

class ChartDataTest {
    @Test fun preservesGapsAndConfidenceBounds() {
        val data = parseChart(Json.parseToJsonElement("""{"x_axis":{"label":"Time"},"series":[{"name":"Effect","kind":"line","x":[1,2,3],"y":[1,null,3],"lo":[0,1,2],"hi":[2,3,4]}],"future":true}""").jsonObject)
        assertEquals("Time", data.xLabel)
        assertNull(data.series.single().points[1]?.y)
        assertEquals(0.0, data.bounds!!.minY, 0.0)
        assertEquals(4.0, data.bounds!!.maxY, 0.0)
    }
    @Test fun ignoresMalformedCoordinatesAndRejectsUnscalableRange() {
        val empty = parseChart(Json.parseToJsonElement("""{"series":[{"x":["1",null],"y":[1,2]}]}""").jsonObject)
        assertNull(empty.bounds)
        val huge = parseChart(Json.parseToJsonElement("""{"series":[{"x":[-1e308,1e308],"y":[0,1]}]}""").jsonObject)
        assertNull(huge.bounds)
    }
    @Test fun barsIncludeZeroAndSinglePointsRemainDisplayable() {
        val bars = parseChart(Json.parseToJsonElement("""{"series":[{"kind":"bars","x":[1,2],"y":[5,6]}]}""").jsonObject)
        assertEquals(0.0, bars.bounds!!.minY, 0.0)
        val single = parseChart(Json.parseToJsonElement("""{"series":[{"kind":"future","x":[2],"y":[3]}]}""").jsonObject)
        assertNotNull(single.bounds)
        assertEquals("future", single.series.single().kind)
        assertTrue(single.hasUnsupportedSeries)
    }

    @Test fun detectsUnknownOrMalformedSeriesAndAnnotations() {
        fun parse(text: String) = parseChart(Json.parseToJsonElement(text).jsonObject)
        assertTrue(parse("""{"series":[{"x":[1],"y":[2]}]}""").hasUnsupportedSeries)
        assertTrue(parse("""{"series":[{"kind":"line","x":[1],"y":[2]},null]}""").hasUnsupportedSeries)
        assertFalse(parse("""{"series":[{"kind":"line","x":[1],"y":[2]}],"annotations":[]}""").hasAnnotations)
        assertTrue(parse("""{"series":[],"annotations":[{"label":"event"}]}""").hasAnnotations)
        assertTrue(parse("""{"series":[],"annotations":{}}""").hasAnnotations)
    }

    @Test fun boundsIgnoreUnpairedBandValuesAndIncludeZeroForBars() {
        val data = parseChart(Json.parseToJsonElement("""{"series":[{"kind":"band","x":[-100,2],"lo":[-999,3],"hi":[null,5]},{"kind":"bars","x":[4],"y":[7]}]}""").jsonObject)
        assertEquals(2.0, data.bounds!!.minX, 0.0)
        assertEquals(4.0, data.bounds!!.maxX, 0.0)
        assertEquals(0.0, data.bounds!!.minY, 0.0)
        assertEquals(7.0, data.bounds!!.maxY, 0.0)
    }

    @Test fun underflowDoesNotBecomeAFabricatedZeroPoint() {
        val data = parseChart(Json.parseToJsonElement("""{"series":[{"kind":"line","x":[1e-9999,1,2,3],"y":[4,1e-9999,0e-9999,5e-324]}]}""").jsonObject)
        assertTrue(data.hasInvalidCoordinates)
        assertNull(data.series.single().points[0])
        assertNull(data.series.single().points[1]?.y)
        assertEquals(0.0, data.series.single().points[2]?.y!!, 0.0)
        assertEquals(5e-324, data.series.single().points[3]?.y!!, 0.0)
        val invalidHiddenByMissingX = parseChart(Json.parseToJsonElement("""{"series":[{"kind":"line","x":[null,2],"y":[1e-9999,3]}]}""").jsonObject)
        assertTrue(invalidHiddenByMissingX.hasInvalidCoordinates)
    }

    @Test fun mismatchedCoordinateArraysAreExplicitlyFlagged() {
        val data = parseChart(Json.parseToJsonElement("""{"series":[{"kind":"line","x":[1,2],"y":[3,4,5]}]}""").jsonObject)
        assertTrue(data.hasInvalidCoordinates)
        val band = parseChart(Json.parseToJsonElement("""{"series":[{"kind":"band","x":[1,2],"lo":[0,1],"hi":[1]}]}""").jsonObject)
        assertTrue(band.hasInvalidCoordinates)
        val optionalEmpty = parseChart(Json.parseToJsonElement("""{"series":[{"kind":"line","x":[1,2],"y":[3,4],"lo":[],"hi":[]}]}""").jsonObject)
        assertFalse(optionalEmpty.hasInvalidCoordinates)
    }

    @Test fun malformedOptionalCoordinateFieldsCannotDisappearSilently() {
        fun chart(extra: String) = parseChart(Json.parseToJsonElement(
            """{"series":[{"kind":"line","x":[1,2],"y":[3,4],$extra}]}"""
        ).jsonObject)
        assertTrue(chart(""""lo":42,"hi":42""").hasInvalidCoordinates)
        assertTrue(chart(""""lo":{},"hi":[]""").hasInvalidCoordinates)
        assertFalse(chart(""""lo":null,"hi":null""").hasInvalidCoordinates)
        assertFalse(chart(""""lo":[],"hi":[]""").hasInvalidCoordinates)
    }

    @Test fun unpairedAndReversedConfidenceBoundsAreFlagged() {
        fun parse(json: String) = parseChart(Json.parseToJsonElement(json).jsonObject)
        assertTrue(parse("""{"series":[{"kind":"line","x":[1],"y":[3],"lo":[2],"hi":[null]}]}""").hasInvalidCoordinates)
        val reversed = parse("""{"series":[{"kind":"band","x":[1],"y":[3],"lo":[5],"hi":[2]}]}""")
        assertTrue(reversed.hasInvalidCoordinates)
        assertNull(reversed.series.single().points.single()?.low)
        assertNull(reversed.series.single().points.single()?.high)
        assertFalse(parse("""{"series":[{"kind":"line","x":[1],"y":[3],"lo":[null],"hi":[null]}]}""").hasInvalidCoordinates)
    }

    @Test fun preservesOriginalNumericTextAndBoundsDrawWork() {
        val json = """{"series":[{"kind":"line","x":[9007199254740993],"y":[1.234567890123456789],"lo":[1.2],"hi":[1.3]}]}"""
        val point = parseChart(Json.parseToJsonElement(json).jsonObject).series.single().points.single()!!
        assertEquals("9007199254740993", point.xText)
        assertEquals("1.234567890123456789", point.yText)
        assertEquals("1.2", point.lowText)
        assertEquals("1.3", point.highText)
        val atLimit = (1..5_000).joinToString(",")
        val supportedDense = parseChart(Json.parseToJsonElement("""{"series":[{"kind":"points","x":[$atLimit],"y":[$atLimit]}]}""").jsonObject)
        assertTrue(canDrawInteractiveChart(supportedDense))
        assertEquals("5000", supportedDense.series.single().points.last()?.xText)
        val nums = (1..5001).joinToString(",")
        val dense = parseChart(Json.parseToJsonElement("""{"series":[{"kind":"points","x":[$nums],"y":[$nums]}]}""").jsonObject)
        assertFalse(canDrawInteractiveChart(dense))
        assertEquals("5001", dense.series.single().points.last()?.xText)
    }

}
