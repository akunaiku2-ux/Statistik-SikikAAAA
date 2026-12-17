package id.statforge.output

import java.io.StringReader
import javax.xml.parsers.DocumentBuilderFactory
import kotlinx.serialization.json.Json
import kotlinx.serialization.json.jsonObject
import org.junit.Assert.*
import org.junit.Test
import org.xml.sax.InputSource

class ChartSvgTest {
    @Test fun escapesLabelsAndRendersSeriesWithoutJoiningGaps() {
        val chart = Json.parseToJsonElement("""{"title":"<unsafe>&\"","x_axis":{"label":"A & B"},"series":[{"kind":"line","x":[1,2,3],"y":[1,null,3]},{"kind":"step","x":[1,2],"y":[2,3]},{"kind":"band","x":[1],"lo":[0],"hi":[4]},{"kind":"bars","x":[2],"y":[2]},{"kind":"points","x":[3],"y":[1]}]}""").jsonObject
        val svg = requireNotNull(chartToSvg(chart))
        val document = DocumentBuilderFactory.newInstance().newDocumentBuilder().parse(InputSource(StringReader(svg)))
        assertEquals("svg", document.documentElement.nodeName)
        assertEquals("<unsafe>&\"", document.getElementsByTagName("title").item(0).textContent)
        assertEquals(2, document.getElementsByTagName("path").length) // axes and step; no line across gap
        assertEquals(2, document.getElementsByTagName("line").length) // band and bar
        assertTrue(svg.contains("A &amp; B"))
    }
    @Test fun makesSuppliedTitleVisibleAndBoundsLongLabelsWithoutDroppingText() {
        val name = "Series " + "x".repeat(70)
        val title = "Title " + "y".repeat(70)
        val block = kotlinx.serialization.json.buildJsonObject {
            put("title", kotlinx.serialization.json.JsonPrimitive(title))
            put("series", kotlinx.serialization.json.buildJsonArray {
                add(kotlinx.serialization.json.buildJsonObject {
                    put("name", kotlinx.serialization.json.JsonPrimitive(name))
                    put("kind", kotlinx.serialization.json.JsonPrimitive("points"))
                    put("x", kotlinx.serialization.json.buildJsonArray { add(kotlinx.serialization.json.JsonPrimitive(1)) })
                    put("y", kotlinx.serialization.json.buildJsonArray { add(kotlinx.serialization.json.JsonPrimitive(2)) })
                })
            })
        }
        val document = DocumentBuilderFactory.newInstance().newDocumentBuilder().parse(InputSource(StringReader(requireNotNull(chartToSvg(block)))))
        assertEquals(title, document.getElementsByTagName("title").item(0).textContent)
        val texts = document.getElementsByTagName("text")
        val elements = (0 until texts.length).map { texts.item(it) as org.w3c.dom.Element }
        val visibleTitle = elements.single { it.textContent == title }
        val legend = elements.single { it.textContent == name }
        assertEquals("850", visibleTitle.getAttribute("textLength"))
        assertEquals("260", legend.getAttribute("textLength"))
        assertEquals("spacingAndGlyphs", legend.getAttribute("lengthAdjust"))
    }

    @Test fun rejectsUnscalableAndEmptyCharts() {
        assertNull(chartToSvg(Json.parseToJsonElement("""{"series":[]}""").jsonObject))
        assertNull(chartToSvg(Json.parseToJsonElement("""{"series":[{"x":[-1e308,1e308],"y":[0,1]}]}""").jsonObject))
    }
    @Test fun thousandsOfPointsRetainTheirDataAndSvgUsesLocaleIndependentNumbers() {
        val locale = java.util.Locale.getDefault()
        try {
            java.util.Locale.setDefault(java.util.Locale.GERMANY)
            val x = (0 until 5000).joinToString(",")
            val chart = Json.parseToJsonElement("""{"series":[{"name":"Sample","kind":"points","x":[$x],"y":[$x]}]}""").jsonObject
            val svg = requireNotNull(chartToSvg(chart))
            val document = DocumentBuilderFactory.newInstance().newDocumentBuilder().parse(InputSource(StringReader(svg)))
            assertEquals(5000, document.getElementsByTagName("circle").length)
            assertTrue(svg.contains("80.00"))
            assertFalse(svg.contains("80,00"))
        } finally { java.util.Locale.setDefault(locale) }
    }

    @Test fun refusesToMisrepresentUnknownSeriesOrOmitAnnotations() {
        fun svg(json: String) = chartToSvg(Json.parseToJsonElement(json).jsonObject)
        val unknown = Json.parseToJsonElement("""{"series":[{"kind":"future","x":[1,2],"y":[1,2]}]}""").jsonObject
        assertFalse(canExportChartSvg(unknown))
        assertNull(chartToSvg(unknown))
        assertNull(svg("""{"series":[{"x":[1,2],"y":[1,2]}]}"""))
        assertNull(svg("""{"series":[{"kind":"line","x":[1,2],"y":[1,2]}],"annotations":[{"label":"event"}]}"""))
        assertNotNull(svg("""{"series":[{"kind":"line","x":[1,2],"y":[1,2]}],"annotations":[]}"""))
        assertNull(svg("""{"series":[{"kind":"line","x":[1,2,3],"y":[1,1e-9999,3]}]}"""))
        assertNull(svg("""{"series":[{"kind":"line","x":[1,2],"y":[3,4,5]}]}"""))
        assertNull(svg("""{"series":[{"kind":"line","x":[1,2],"y":[3,4],"lo":42,"hi":42}]}"""))
        assertNotNull(svg("""{"series":[{"kind":"line","x":[1,2,3],"y":[1,null,3]}]}"""))
    }

    @Test fun svgExportBoundsWorkAndLabelsWithoutDroppingContent() {
        fun chart(json: String) = Json.parseToJsonElement(json).jsonObject
        fun points(count: Int): String {
            val values = (0 until count).joinToString(",")
            return """{"series":[{"kind":"points","x":[$values],"y":[$values]}]}"""
        }
        assertTrue(canExportChartSvg(chart(points(20_000))))
        assertFalse(canExportChartSvg(chart(points(20_001))))
        assertNull(chartToSvg(chart(points(20_001))))
        val series = """{"kind":"points","x":[1],"y":[2]}"""
        assertTrue(canExportChartSvg(chart("""{"series":[${List(6) { series }.joinToString(",")}]}""")))
        assertFalse(canExportChartSvg(chart("""{"series":[${List(7) { series }.joinToString(",")}]}""")))
        assertFalse(canExportChartSvg(chart("""{"title":"${"x".repeat(81)}","series":[$series]}""")))
        assertFalse(canExportChartSvg(chart("""{"series":[{"name":"bad\nlabel","kind":"points","x":[1],"y":[2]}]}""")))
        for (forbidden in listOf("\uFFFE", "\uFFFF", "\uD800")) {
            val block = kotlinx.serialization.json.buildJsonObject {
                put("title", kotlinx.serialization.json.JsonPrimitive("before${forbidden}after"))
                put("series", chart("""{"series":[$series]}""")["series"]!!)
            }
            assertFalse(canExportChartSvg(block))
            assertNull(chartToSvg(block))
        }
    }

    @Test fun preservesConfidenceIntervalsForLineSeriesAndRejectsIncompleteBounds() {
        fun chart(json: String) = Json.parseToJsonElement(json).jsonObject
        val valid = chart("""{"series":[{"kind":"line","x":[1,2],"y":[3,null],"lo":[2,4],"hi":[5,6]}]}""")
        val document = DocumentBuilderFactory.newInstance().newDocumentBuilder().parse(InputSource(StringReader(requireNotNull(chartToSvg(valid)))))
        assertEquals(2, document.getElementsByTagName("line").length)
        val band = chart("""{"series":[{"kind":"band","x":[1],"y":[3],"lo":[2],"hi":[4]}]}""")
        val bandXml = DocumentBuilderFactory.newInstance().newDocumentBuilder().parse(InputSource(StringReader(requireNotNull(chartToSvg(band)))))
        assertEquals(1, bandXml.getElementsByTagName("line").length)
        assertEquals(1, bandXml.getElementsByTagName("circle").length)
        assertNull(chartToSvg(chart("""{"series":[{"kind":"line","x":[1],"y":[3],"lo":[2],"hi":[null]}]}""")))
        assertNull(chartToSvg(chart("""{"series":[{"kind":"points","x":[1],"y":[3],"lo":[6],"hi":[2]}]}""")))
    }

}
