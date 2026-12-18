package id.statforge.engine.api

import java.io.ByteArrayInputStream
import org.junit.Assert.*
import org.junit.Test

class ScriptDocumentTest {
    @Test fun rejectedEditPreservesTextAndRequiresAnActualCorrection() {
        val initial = ScriptEdit("describe", false)
        val rejected = applyScriptEdit(initial, "x".repeat(MAX_SCRIPT_CHARS + 1))
        assertEquals(ScriptEdit("describe", true), rejected)
        assertEquals(rejected, applyScriptEdit(rejected, "describe"))
        assertEquals(ScriptEdit("summarize", false), applyScriptEdit(rejected, "summarize"))
        assertEquals(ScriptEdit("x".repeat(MAX_SCRIPT_CHARS), false), applyScriptEdit(rejected, "x".repeat(MAX_SCRIPT_CHARS)))
    }

    @Test fun snapshotRejectsChangedOrMissingDraftIncludingUnpairedSurrogates() {
        val text = "describe α 家庭"
        val digest = scriptTextDigest(text)
        assertTrue(scriptSnapshotMatches(digest, text))
        assertFalse(scriptSnapshotMatches(digest, "$text "))
        assertFalse(scriptSnapshotMatches(null, text))
        assertNotEquals(scriptTextDigest("\uD800"), scriptTextDigest("\uD801"))
        assertNotEquals(scriptTextDigest("?"), scriptTextDigest("\uD800"))
    }

    @Test fun snippetInsertionHonorsTheEditorLimit() {
        assertEquals("describe", appendScriptSnippet("", "describe"))
        assertEquals("first\ndescribe", appendScriptSnippet("first", "describe"))
        assertEquals(MAX_SCRIPT_CHARS, appendScriptSnippet("x".repeat(MAX_SCRIPT_CHARS - 2), "z")!!.length)
        assertNull(appendScriptSnippet("x".repeat(MAX_SCRIPT_CHARS - 1), "z"))
    }

    @Test fun unicodeValidationRejectsUnpairedSurrogates() {
        assertTrue(isValidScriptUnicode("describe α 家庭 😀"))
        assertFalse(isValidScriptUnicode("bad\uD800"))
        assertFalse(isValidScriptUnicode("bad\uDC00"))
        assertTrue(isValidScriptUnicode("\uD83D\uDE00"))
    }

    @Test fun readsUtf8AndStripsOptionalBom() {
        val bytes = "\uFEFF* komentar: α 家庭\n".toByteArray(Charsets.UTF_8)
        assertEquals("* komentar: α 家庭\n", readScriptDocument(ByteArrayInputStream(bytes)))
    }
    @Test fun rejectsInvalidUtf8AndOversizeSources() {
        assertThrows(java.nio.charset.CharacterCodingException::class.java) { readScriptDocument(ByteArrayInputStream(byteArrayOf(0xc3.toByte(), 0x28))) }
        assertThrows(IllegalArgumentException::class.java) { readScriptDocument(ByteArrayInputStream("x".repeat(MAX_SCRIPT_CHARS + 1).toByteArray())) }
        assertThrows(IllegalArgumentException::class.java) { readScriptDocument(ByteArrayInputStream(ByteArray(MAX_SCRIPT_CHARS * 4 + 1))) }
        assertEquals(MAX_SCRIPT_CHARS, readScriptDocument(ByteArrayInputStream("x".repeat(MAX_SCRIPT_CHARS).toByteArray())).length)
    }
}
