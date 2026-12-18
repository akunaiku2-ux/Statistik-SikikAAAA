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
    @Test fun compoundGroupsAreFlatTypedAndBounded() {
        val dataset = DatasetInfo("d", "D", 0, 2, 1, false, false, false, null, emptyList(),
            listOf(col("i64"), DatasetColumn(1, "group", dtype = "str", measure = "nominal", missingCount = 0)))
        val predicates = listOf(CaseFilterCondition("x", "gte", "2"), CaseFilterCondition("group", "is_missing", "ignored"))
        assertEquals("""{"op":"filter_group","logic":"and","conditions":[{"column":"x","comparison":"gte","value":2},{"column":"group","comparison":"is_missing"}]}""",
            caseFilterGroupOperation(dataset, "and", predicates).toString())
        assertNotNull(caseFilterGroupOperation(dataset, "or", List(16) { predicates[it % 2] }))
        assertEquals("""{"op":"filter_group","logic":"or","conditions":[{"column":"group","comparison":"eq","value":""},{"column":"x","comparison":"is_not_missing"}]}""",
            caseFilterGroupOperation(dataset, "or", listOf(CaseFilterCondition("group", "eq", ""), CaseFilterCondition("x", "is_not_missing", "ignored"))).toString())
        assertNull(caseFilterGroupOperation(dataset, "and", emptyList()))
        assertNull(caseFilterGroupOperation(dataset, "and", listOf(predicates[0])))
        assertNull(caseFilterGroupOperation(dataset, "and", List(17) { predicates[0] }))
        assertNull(caseFilterGroupOperation(dataset, "xor", predicates))
        assertNull(caseFilterGroupOperation(dataset, "and", listOf(predicates[0], CaseFilterCondition("x", "eq", "1.5"))))
        assertNull(caseFilterGroupOperation(dataset, "and", listOf(predicates[0], CaseFilterCondition("missing", "eq", ""))))
        val ambiguous = dataset.copy(columns = dataset.columns + col("i64"))
        assertNull(caseFilterGroupOperation(ambiguous, "and", predicates))
    }

}
