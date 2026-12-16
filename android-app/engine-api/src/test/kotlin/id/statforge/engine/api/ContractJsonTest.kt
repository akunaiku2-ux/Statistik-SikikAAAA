package id.statforge.engine.api

import org.junit.Assert.*
import org.junit.Test
import kotlinx.serialization.json.Json
import kotlinx.serialization.json.jsonObject
import kotlinx.serialization.json.jsonPrimitive

class ContractJsonTest {
    @Test fun `catalog tolerates future fields and preserves planned status`() {
        val catalog = ContractJson.methods("""{"contract":"1.0","future":true,"methods":[{"id":"general.example.test","tier":"general","family":"example","title_id":"Contoh","title_en":"Example","description_id":"Penjelasan","description_en":"Description","status":"planned","profiles_supported":["neutral"],"slots":[],"options":[],"new_field":42}]}""")
        assertEquals("planned", catalog.methods.single().status)
        assertEquals("general.example.test", catalog.methods.single().id)
    }

    @Test fun `request supports full unsigned seed range`() {
        val request = MethodRequest(methodId = "general.example.test", datasetId = "d1", profile = "neutral", roles = emptyMap(), options = emptyMap(), seed = ULong.MAX_VALUE)
        val json = Json.parseToJsonElement(ContractJson.request(request)).jsonObject
        assertEquals("18446744073709551615", json.getValue("seed").jsonPrimitive.content)
        assertEquals("general.example.test", json.getValue("method_id").jsonPrimitive.content)
    }

    @Test fun `technical information is not included in decoded error`() {
        val error = ContractJson.error("""{"code":"E_INTERNAL","message_id":"Gagal","message_en":"Failed","suggested_actions":[],"technical":"sensitive diagnostics"}""")
        assertEquals("Gagal", error.messageId)
        assertFalse(error.toString().contains("sensitive diagnostics"))
    }

    @Test fun `missing optional bridge returns null`() {
        assertNull(EngineGatewayLoader.load())
    }
}
