package id.statforge.engine.api

import java.security.MessageDigest
import kotlinx.serialization.json.JsonObject

/** Hash exact UTF-16 code units so malformed surrogate text cannot alias after UTF-8 replacement. */
fun resultBlockDigest(block: JsonObject): String {
    val digest = MessageDigest.getInstance("SHA-256")
    block.toString().forEach { ch ->
        digest.update((ch.code ushr 8).toByte())
        digest.update(ch.code.toByte())
    }
    return digest.digest().joinToString("") { "%02x".format(it.toInt() and 0xff) }
}

fun resultBlockSnapshotMatches(expected: String?, current: JsonObject?): Boolean =
    expected != null && current != null && expected == resultBlockDigest(current)
