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
        assertEquals("1.0", json.getValue("contract").jsonPrimitive.content)
    }

    @Test fun `technical information is not included in decoded error`() {
        val error = ContractJson.error("""{"code":"E_INTERNAL","message_id":"Gagal","message_en":"Failed","suggested_actions":[],"technical":"sensitive diagnostics"}""")
        assertEquals("Gagal", error.messageId)
        assertFalse(error.toString().contains("sensitive diagnostics"))
    }

    @Test fun `missing optional bridge returns null`() {
        assertNull(EngineGatewayLoader.load())
    }
    @Test fun `row windows preserve missing cells and flags`() {
        val rows = ContractJson.rows("""{"dataset_id":"d1","revision":2,"offset":100000,"row_count":2,"columns":[{"index":0,"name":"age","values":[null,42],"user_missing_flags":[false,true]}],"future":1}""")
        assertEquals(100000L, rows.offset)
        assertEquals("null", rows.columns.single().values[0].toString())
        assertTrue(rows.columns.single().userMissingFlags[1])
    }

    @Test fun `unknown result block is preserved but excluded from known blocks`() {
        val result = ContractJson.result("""{"contract":"1.0","method_id":"test","profile":"neutral","seed":1,"engine_version":"0","options_effective":{},"warnings":[],"blocks":[{"type":"table","id":"a"},{"type":"future","id":"b"},{"id":"c"}],"references":[]}""")
        assertEquals(3, result.blocks.size)
        assertEquals(1, result.knownBlocks().size)
    }

    @Test fun `job errors drop technical diagnostics`() {
        val job = ContractJson.job("""{"state":"failed","progress":50,"stage":"calculating","error":{"code":"E_INTERNAL","message_id":"Gagal","message_en":"Failed","technical":"secret"}}""")
        assertEquals("failed", job.state)
        assertFalse(job.toString().contains("secret"))
    }

    @Test fun `script provenance survives warning and citation decoding`() {
        val result = ContractJson.result("""{"contract":"1.0","method_id":"script.run.stata","profile":"neutral","seed":0,"engine_version":"test","options_effective":{},"warnings":[{"code":"W","message_id":"Pesan","message_en":"Message","command_index":2,"source_line":4,"method_id":"method.test"}],"blocks":[],"references":[{"id":"r","citation_text":"Citation","why_id":"Alasan","why_en":"Reason","verified":false,"command_index":2,"source_line":4,"method_id":"method.test"}]}""")
        assertEquals("2", result.warnings.single().commandIndex?.jsonPrimitive?.content)
        assertEquals("4", result.references.single().sourceLine?.jsonPrimitive?.content)
        assertEquals("method.test", result.references.single().methodId?.jsonPrimitive?.content)
        val withoutMetadata = ContractJson.result("""{"contract":"1.0","method_id":"test","profile":"neutral","seed":0,"engine_version":"test","options_effective":{},"warnings":[{"code":"W","message_id":"Pesan","message_en":"Message"}],"blocks":[],"references":[]}""")
        assertNull(withoutMetadata.warnings.single().commandIndex)
    }

    @Test fun `rejects inconsistent dataset metadata before it reaches the UI`() {
        val column = """{"index":0,"name":"x","dtype":"f64","measure":"scale","n_missing":0}"""
        fun dataset(id: String = "d", rows: Int = 1, count: Int = 1, revision: Int = 1, columns: String = column) =
            """{"dataset_id":"$id","name":"Data","n_rows":$rows,"n_cols":$count,"revision":$revision,"can_undo":false,"can_redo":false,"filter_active":false,"split_cols":[],"columns":[$columns]}"""
        assertEquals("d", ContractJson.dataset(dataset()).datasetId)
        listOf(dataset(id = ""), dataset(rows = -1), dataset(count = 2), dataset(revision = -1),
            dataset(columns = column.replace("\"index\":0", "\"index\":-1")),
            dataset(columns = column.replace("\"name\":\"x\"", "\"name\":\"\"")),
            dataset(columns = column.replace("\"n_missing\":0", "\"n_missing\":-1")),
            dataset(count = 2, columns = "$column,$column")).forEach { input ->
            assertThrows(IllegalArgumentException::class.java) { ContractJson.dataset(input) }
        }
    }

}
