package id.statforge.engine.api

import org.junit.Assert.*
import org.junit.Test

class ColumnRenameTest {
    @Test fun acceptsDistinctUnicodeNameWithoutChangingIt() {
        assertTrue(isValidColumnRename("age", "Usia peserta", listOf("age", "group")))
        assertTrue(isValidColumnRename("age", "年齢", listOf("age")))
    }
    @Test fun rejectsAmbiguousInvalidOrDuplicateNames() {
        val existing = listOf("age", "group")
        listOf("", "   ", " age", "age ", "age", "group", "x".repeat(121), "\uD800")
            .forEach { assertFalse(it, isValidColumnRename("age", it, existing)) }
    }
}
