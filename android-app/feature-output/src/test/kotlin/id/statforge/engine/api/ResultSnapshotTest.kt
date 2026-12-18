package id.statforge.engine.api

import kotlinx.serialization.json.JsonPrimitive
import kotlinx.serialization.json.buildJsonObject
import kotlinx.serialization.json.put
import org.junit.Assert.*
import org.junit.Test

class ResultSnapshotTest {
    private fun block(text: String) = buildJsonObject { put("type", "table"); put("title", JsonPrimitive(text)) }

    @Test fun matchesOnlyTheSelectedExactBlock() {
        val original = block("score α 家庭 😀")
        val digest = resultBlockDigest(original)
        assertTrue(resultBlockSnapshotMatches(digest, original))
        assertFalse(resultBlockSnapshotMatches(digest, block("score α 家庭 😀!")))
        assertFalse(resultBlockSnapshotMatches(null, original))
        assertFalse(resultBlockSnapshotMatches(digest, null))
    }

    @Test fun distinctInvalidSurrogatesCannotAliasViaUtf8Replacement() {
        val first = block("\uD800")
        assertNotEquals(resultBlockDigest(first), resultBlockDigest(block("\uD801")))
        assertNotEquals(resultBlockDigest(first), resultBlockDigest(block("?")))
        assertFalse(resultBlockSnapshotMatches(resultBlockDigest(first), block("\uD801")))
    }
}
