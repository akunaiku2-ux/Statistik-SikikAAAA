package id.statforge.engine.api

import org.junit.Assert.*
import org.junit.Test

class ComputeColumnTest {
    private val dataset = DatasetInfo("d", "D", 0, 1, 1, false, false, false, null, emptyList(),
        listOf(DatasetColumn(0, "x", dtype = "f64", measure = "scale", missingCount = 0)))

    @Test fun boundedAndExactRequests() {
        assertEquals("""{"op":"compute","new_column":"new","expression":"lag(x) + 1"}""",
            computeColumnOperation(dataset, "new", "lag(x) + 1").toString())
        listOf("", " ", " x", "x", "\uD800", "x".repeat(121)).forEach { assertNull(it, computeColumnOperation(dataset, it, "1")) }
        assertNull(computeColumnOperation(dataset, "new", ""))
        assertNull(computeColumnOperation(dataset, "new", "\uD800"))
        assertNotNull(computeColumnOperation(dataset, "new", "é".repeat(2048)))
        assertNull(computeColumnOperation(dataset, "new", "é".repeat(2049)))
        // Grammar validation deliberately belongs to CORE, not a partial client parser.
        assertNotNull(computeColumnOperation(dataset, "new", "future_function(x)"))
    }
}
