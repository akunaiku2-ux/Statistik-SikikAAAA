package id.statforge.engine.api

import org.junit.Assert.*
import org.junit.Test

class HumanErrorTest {
    @Test fun localizesStructuredErrorsWithoutTechnicalDetails() {
        val exception = EngineException("""{"code":"E_INTERNAL","message_id":"Tidak berhasil","message_en":"Failed","technical":"secret","suggested_actions":[]}""")
        assertEquals("Tidak berhasil", humanizeEngineError(exception, true).message)
        assertEquals("Failed", humanizeEngineError(exception, false).message)
        assertFalse(humanizeEngineError(exception, true).toString().contains("secret"))
    }
    @Test fun unsafeEngineMessageIsReplacedWithFallback() {
        val error = EngineException("""{"code":"E_INTERNAL","message_id":"panicked at native","message_en":"SingularMatrixError","suggested_actions":[]}""")
        assertFalse(humanizeEngineError(error, true).message.contains("panicked", ignoreCase = true))
        assertFalse(humanizeEngineError(error, false).message.contains("SingularMatrixError"))
    }
    @Test fun malformedErrorDoesNotLeakRawContent() {
        assertFalse(humanizeEngineError(EngineException("secret"), true).message.contains("secret"))
        assertFalse(humanizeEngineError(IllegalStateException("secret"), false).message.contains("secret"))
    }
}
