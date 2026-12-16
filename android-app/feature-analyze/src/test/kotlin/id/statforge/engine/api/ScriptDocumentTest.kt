package id.statforge.engine.api

import java.io.ByteArrayInputStream
import org.junit.Assert.*
import org.junit.Test

class ScriptDocumentTest {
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
