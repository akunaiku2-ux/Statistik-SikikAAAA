package id.statforge.engine.api

import org.junit.Assert.*
import org.junit.Test

class CaseFilterTest {
    private fun col(type: String) = DatasetColumn(0, "x", dtype = type, measure = "scale", missingCount = 0)
    @Test fun typedPredicatesAreStrictAndMissingOmitsValue() {
        assertEquals("""{"op":"filter","column":"x","comparison":"eq","value":""}""", caseFilterOperation(col("str"), "eq", "").toString())
        assertEquals("""{"op":"filter","column":"x","comparison":"is_missing"}""", caseFilterOperation(col("i64"), "is_missing", "ignored").toString())
        assertEquals("""{"op":"filter","clear":true}""", clearCaseFilterOperation().toString())
        assertNotNull(caseFilterOperation(col("bool"), "ne", "false"))
        assertNull(caseFilterOperation(col("bool"), "ne", "1"))
        assertNull(caseFilterOperation(col("f64"), "gt", "1e-999"))
        assertNull(caseFilterOperation(col("i64"), "eq", "1.2"))
        assertNotNull(caseFilterOperation(col("date"), "gte", "-2147483648"))
        assertNull(caseFilterOperation(col("date"), "gte", "2147483648"))
        assertNotNull(caseFilterOperation(col("datetime"), "lt", "9223372036854775807"))
        assertNull(caseFilterOperation(col("datetime"), "lt", "9223372036854775808"))
        assertNull(caseFilterOperation(col("str"), "eq", "\uD800"))
        assertNull(caseFilterOperation(col("unknown"), "is_missing", ""))
        assertNull(caseFilterOperation(col("i64"), "or", "1"))
    }
}
