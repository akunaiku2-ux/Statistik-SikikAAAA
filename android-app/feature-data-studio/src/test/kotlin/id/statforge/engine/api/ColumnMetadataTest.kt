package id.statforge.engine.api

import kotlinx.serialization.json.Json
import kotlinx.serialization.json.JsonNull
import kotlinx.serialization.json.JsonPrimitive
import org.junit.Assert.*
import org.junit.Test

class ColumnMetadataTest {
    @Test fun preservesPrimitiveDefinitionsAndRejectsUnknownShapes() {
        assertEquals("999", missingDefinitionText(JsonPrimitive(999)))
        assertEquals("\"unknown\"", missingDefinitionText(JsonPrimitive("unknown")))
        assertEquals("\"999\"", missingDefinitionText(JsonPrimitive("999")))
        assertEquals("true", missingDefinitionText(JsonPrimitive(true)))
        assertNull(missingDefinitionText(JsonNull))
        assertNull(missingDefinitionText(Json.parseToJsonElement("""{"from":1,"to":2}""")))
        assertNull(missingDefinitionText(Json.parseToJsonElement("[1,2]")))
    }
}
