package id.statforge.bridge

import id.statforge.engine.api.EngineException
import org.junit.Assert.assertEquals
import org.junit.Assert.assertThrows
import org.junit.Test

class NumbersTest {
    @Test fun nativeErrorPayloadIsForwardedWithoutModification() {
        val payload = "{\"code\":\"E_INVALID_REQUEST\",\"detail\":\"é\"}"
        val error = assertThrows(EngineException::class.java) { nativeCall<Unit> { throw BridgeException.Json(payload) } }
        assertEquals(payload, error.errorJson)
    }
    @Test fun unsignedConversionsAreChecked() {
        assertEquals(0u, checkedIndex(0))
        assertEquals(Int.MAX_VALUE.toUInt(), checkedIndex(Int.MAX_VALUE))
        assertEquals(Long.MAX_VALUE.toULong(), checkedOffset(Long.MAX_VALUE))
        assertThrows(EngineException::class.java) { checkedIndex(-1) }
        assertThrows(EngineException::class.java) { checkedOffset(-1) }
    }
}
