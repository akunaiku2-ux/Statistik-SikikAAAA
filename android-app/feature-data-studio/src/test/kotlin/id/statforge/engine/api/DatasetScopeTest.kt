package id.statforge.engine.api

import kotlinx.serialization.json.JsonNull
import kotlinx.serialization.json.JsonPrimitive
import org.junit.Assert.*
import org.junit.Test

class DatasetScopeTest {
    private val dataset = DatasetInfo("d", "D", 2, 2, 1, false, false, false, JsonNull, emptyList(),
        listOf(DatasetColumn(0, "group", dtype = "str", measure = "nominal", missingCount = 0),
            DatasetColumn(1, "freq", dtype = "i64", measure = "scale", missingCount = 0)))

    @Test fun resolvesOnlyUnambiguousIntegerIndices() {
        val scope = datasetScope(dataset.copy(filterActive = true, weightColumn = JsonPrimitive(1),
            splitColumns = listOf(JsonPrimitive(0), JsonPrimitive("1"), JsonPrimitive(99))))
        assertTrue(scope.filterActive)
        assertEquals("\"freq\"", scope.weightName)
        assertEquals(listOf("\"group\""), scope.splitNames)
        assertTrue(scope.splitIncomplete)
        assertTrue(datasetScope(dataset.copy(weightColumn = JsonPrimitive("1"))).weightActive)
        assertNull(datasetScope(dataset.copy(weightColumn = JsonPrimitive("1"))).weightName)
        assertFalse(datasetScope(dataset).splitActive)
        assertFalse(datasetScope(dataset).weightActive)
    }
}
