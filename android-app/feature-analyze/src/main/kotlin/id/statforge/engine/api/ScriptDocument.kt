package id.statforge.engine.api

import java.io.ByteArrayOutputStream
import java.io.InputStream
import java.nio.ByteBuffer
import java.nio.charset.CodingErrorAction

const val MAX_SCRIPT_CHARS = 100_000

/** Read a bounded UTF-8 SAF document; callers own and close the input stream. */
fun readScriptDocument(input: InputStream): String {
    val maxBytes = MAX_SCRIPT_CHARS * 4
    val buffer = ByteArray(8192)
    val data = ByteArrayOutputStream()
    while (true) {
        val read = input.read(buffer)
        if (read < 0) break
        if (read == 0) {
            val single = input.read()
            if (single < 0) break
            require(data.size() < maxBytes) { "Script too large" }
            data.write(single)
        } else {
            require(read <= maxBytes - data.size()) { "Script too large" }
            data.write(buffer, 0, read)
        }
    }
    val text = Charsets.UTF_8.newDecoder().onMalformedInput(CodingErrorAction.REPORT)
        .onUnmappableCharacter(CodingErrorAction.REPORT).decode(ByteBuffer.wrap(data.toByteArray())).toString()
        .removePrefix("\uFEFF")
    require(text.length <= MAX_SCRIPT_CHARS) { "Script too large" }
    return text
}

/** Refuse an insertion that would exceed the editor limit instead of dropping it silently. */
fun appendScriptSnippet(source: String, snippet: String): String? {
    val separator = if (source.isBlank()) "" else "\n"
    if (source.length.toLong() + separator.length + snippet.length > MAX_SCRIPT_CHARS) return null
    return source + separator + snippet
}

/** Hash raw UTF-16 code units, preserving even unpaired surrogates in editor state. */
fun scriptTextDigest(text: String): String {
    val digest = java.security.MessageDigest.getInstance("SHA-256")
    text.forEach { ch -> digest.update((ch.code ushr 8).toByte()); digest.update(ch.code.toByte()) }
    return digest.digest().joinToString("") { "%02x".format(it.toInt() and 0xff) }
}

fun scriptSnapshotMatches(expectedDigest: String?, current: String): Boolean =
    expectedDigest != null && expectedDigest == scriptTextDigest(current)

/** Keep the last accepted text and require a real correction after rejecting an oversized edit. */
data class ScriptEdit(val text: String, val rejectedTooLong: Boolean)

fun applyScriptEdit(previous: ScriptEdit, proposed: String): ScriptEdit = when {
    proposed.length > MAX_SCRIPT_CHARS -> previous.copy(rejectedTooLong = true)
    proposed == previous.text -> previous
    else -> ScriptEdit(proposed, rejectedTooLong = false)
}

/** Reject malformed UTF-16 before handing a script to a UTF-8 native bridge. */
fun isValidScriptUnicode(text: String): Boolean = Charsets.UTF_8.newEncoder().canEncode(text)
