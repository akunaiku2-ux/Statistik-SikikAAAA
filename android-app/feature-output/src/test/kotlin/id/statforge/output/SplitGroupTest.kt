package id.statforge.output

import id.statforge.engine.api.canExportResultTable
import kotlinx.serialization.json.Json
import kotlinx.serialization.json.jsonObject
import org.junit.Assert.*
import org.junit.Test

class SplitGroupTest {
    private fun json(text: String) = Json.parseToJsonElement(text)

    @Test fun preservesTypedKeysAndRejectsMalformedContext() {
        assertNull(splitGroupDisplay(null))
        val group = splitGroupDisplay(json("""{"index":2,"keys":{"region":"null","missing":null,"count":5}}"""))!!
        assertEquals(2, group.index)
        assertEquals(listOf("\"region\"" to "\"null\"", "\"missing\"" to "null", "\"count\"" to "5"), group.keys)
        assertFalse(group.incomplete)
        assertTrue(splitGroupDisplay(json("""{"index":"2","keys":{"region":{}}}"""))!!.incomplete)
        assertTrue(splitGroupDisplay(json("null"))!!.incomplete)
        val many = (1..13).joinToString(",") { "\"k$it\":$it" }
        val bounded = splitGroupDisplay(json("""{"index":1,"keys":{$many}}"""))!!
        assertEquals(12, bounded.keys.size)
        assertTrue(bounded.incomplete)
    }

    @Test fun groupedTableAndChartsCannotBeExportedWithoutIdentity() {
        val table = json("""{"columns":[{"label":"x"}],"rows":[[1]]}""").jsonObject
        assertTrue(canExportResultTable(table))
        assertFalse(canExportResultTable(json("""{"split_group":null,"columns":[{"label":"x"}],"rows":[[1]]}""").jsonObject))
        val chart = json("""{"split_group":{"index":1,"keys":{"g":"A"}},"series":[{"kind":"line","x":[1,2],"y":[2,3]}]}""").jsonObject
        assertFalse(canExportChartSvg(chart))
        assertNull(chartToSvg(chart))
        assertFalse(canExportChartPng(chart))
    }
}
