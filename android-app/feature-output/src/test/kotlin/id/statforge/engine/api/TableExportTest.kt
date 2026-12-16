package id.statforge.engine.api

import org.junit.Assert.*
import org.junit.Test

class TableExportTest {
    @Test fun decodesContentAndPreservesUnicodeAndNewlines() {
        assertEquals("A,β\n1,2\n", decodeTableExport("""{"format":"csv","content":"A,β\n1,2\n","future":true}""", "csv"))
        assertEquals("", decodeTableExport("""{"format":"html","content":""}""", "html"))
        assertEquals("\\begin{tabular}", decodeTableExport("""{"format":"latex_booktabs","content":"\\begin{tabular}"}""", "latex_booktabs"))
    }
    @Test fun rejectsInvalidMismatchedOrNonStringEnvelopes() {
        listOf("raw csv", "[]", "{}", """{"format":"html","content":"x"}""", """{"format":"csv","content":null}""", """{"format":"csv","content":1}""").forEach {
            assertThrows(Exception::class.java) { decodeTableExport(it, "csv") }
        }
        assertThrows(IllegalArgumentException::class.java) { decodeTableExport("{}", "unknown") }
    }
}
