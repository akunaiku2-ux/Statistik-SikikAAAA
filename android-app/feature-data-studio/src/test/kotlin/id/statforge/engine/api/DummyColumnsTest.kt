package id.statforge.engine.api

import org.junit.Assert.*
import org.junit.Test

class DummyColumnsTest {
    private val column = DatasetColumn(0, "group", dtype = "str", measure = "nominal", missingCount = 0)
    private val data = DatasetInfo("d", "D", 0, 1, 1, false, false, false, null, emptyList(), listOf(column))
    @Test fun validatesInputButDoesNotGuessLevels() {
        assertEquals("""{"op":"make_dummies","column":"group","prefix":"g","drop_first":true,"include_missing":false}""",
            dummyColumnsOperation(data, "group", "g", true, false).toString())
        assertNotNull(dummyColumnsOperation(data, "group", "g", false, true))
        listOf("", " ", " a", "a ", "\uD800", "x".repeat(101)).forEach { assertNull(it, dummyColumnsOperation(data, "group", it, false, false)) }
        assertNull(dummyColumnsOperation(data, "absent", "g", false, false))
        assertNull(dummyColumnsOperation(data.copy(columns = listOf(column.copy(dtype = "future"))), "group", "g", false, false))
        assertNull(dummyColumnsOperation(data.copy(columns = listOf(column, column.copy(name = "other"))), "group", "g", false, false))
    }
}
