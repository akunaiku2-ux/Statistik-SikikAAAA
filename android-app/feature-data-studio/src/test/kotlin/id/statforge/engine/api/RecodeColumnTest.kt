package id.statforge.engine.api

import org.junit.Assert.*
import org.junit.Test

class RecodeColumnTest {
    private fun data(type: String) = DatasetInfo("d", "D", 0, 1, 1, false, false, false, null, emptyList(),
        listOf(DatasetColumn(0, "x", dtype = type, measure = "scale", missingCount = 0)))

    @Test fun typedRulesPreserveNullStringsAndFallback() {
        val rules = listOf(RecodeRuleInput("", "", false), RecodeRuleInput("missing code", "", true))
        assertEquals("""{"op":"recode","column":"x","new_column":"new","target_type":"str","rules":[{"from":"","to":""},{"from":"missing code","to":null}],"otherwise":"keep"}""",
            recodeColumnOperation(data("str"), "x", "new", "str", rules, "keep").toString())
        assertNull(recodeColumnOperation(data("str"), "x", "new", "i64", rules, "keep"))
        assertNull(recodeColumnOperation(data("str"), "x", "new", "str", emptyList(), "missing"))
        assertNull(recodeColumnOperation(data("str"), "x", "x", "str", rules, "missing"))
        assertNull(recodeColumnOperation(data("str"), "x", "new", "str", List(17) { RecodeRuleInput("$it", "", false) }, "missing"))
    }

    @Test fun rejectsDuplicateTypedKeysAndMalformedValues() {
        fun recode(vararg rules: RecodeRuleInput) = recodeColumnOperation(data("f64"), "x", "new", "i64", rules.toList(), "missing")
        assertNull(recode(RecodeRuleInput("0", "1", false), RecodeRuleInput("-0.0", "2", false)))
        assertNull(recode(RecodeRuleInput("1", "1", false), RecodeRuleInput("1.0", "2", false)))
        assertNull(recode(RecodeRuleInput("1e-999", "1", false)))
        assertNull(recode(RecodeRuleInput("1", "1.5", false)))
        assertNotNull(recode(RecodeRuleInput("1", "", true)))
        assertNull(parseRecodeValue("date", "2147483648"))
        assertNull(parseRecodeValue("datetime", "9223372036854775808"))
        assertNull(parseRecodeValue("str", "\uD800"))
    }
}
