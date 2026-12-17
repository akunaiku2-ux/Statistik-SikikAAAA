package id.statforge.output

import kotlinx.serialization.json.Json
import kotlinx.serialization.json.jsonObject
import org.junit.Assert.*
import org.junit.Test

class ChartPngEligibilityTest {
    private fun parse(source: String) = Json.parseToJsonElement(source).jsonObject

    @Test fun acceptsSupportedChartAndRejectsDataThatWouldBeOmitted() {
        assertTrue(canExportChartPng(parse("""{"series":[{"kind":"line","x":[1,2],"y":[2,3]}]}""")))
        assertFalse(canExportChartPng(parse("""{"series":[{"kind":"future","x":[1],"y":[2]}]}""")))
        assertFalse(canExportChartPng(parse("""{"series":[{"kind":"line","x":[1,2],"y":[2]}]}""")))
        assertFalse(canExportChartPng(parse("""{"series":[{"kind":"line","x":[1,2],"y":[2,3],"lo":42,"hi":42}]}""")))
        assertFalse(canExportChartPng(parse("""{"series":[{"kind":"line","x":[1],"y":[2]}],"annotations":[{}]}""")))
    }

    @Test fun limitsRasterWorkAndTextWithoutTruncatingSilently() {
        val values = (1..5001).joinToString(",")
        assertFalse(canExportChartPng(parse("""{"series":[{"kind":"points","x":[$values],"y":[$values]}]}""")))
        val many = List(7) { """{"kind":"points","x":[1],"y":[2]}""" }.joinToString(",")
        assertFalse(canExportChartPng(parse("""{"series":[$many]}""")))
        assertFalse(canExportChartPng(parse("""{"title":"${"x".repeat(81)}","series":[{"kind":"points","x":[1],"y":[2]}]}""")))
        assertFalse(canExportChartPng(parse("""{"title":"line\nbreak","series":[{"kind":"points","x":[1],"y":[2]}]}""")))
    }
}
