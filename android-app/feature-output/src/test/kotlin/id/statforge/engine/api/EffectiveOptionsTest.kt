package id.statforge.engine.api

import kotlinx.serialization.json.Json
import kotlinx.serialization.json.jsonObject
import org.junit.Assert.*
import org.junit.Test

class EffectiveOptionsTest {
    private fun parse(json: String) = Json.parseToJsonElement(json).jsonObject
    @Test fun flattensNestedOptionsInOrderWithUnambiguousPaths() {
        val rows = effectiveOptions(parse("""{"a/b":{"~x":[1,"1",null,{},[]]},"ok":true}"""))
        assertEquals(listOf("/a~1b/~0x/0", "/a~1b/~0x/1", "/a~1b/~0x/2", "/a~1b/~0x/3", "/a~1b/~0x/4", "/ok"), rows.map { it.path })
        assertEquals("1", rows[0].text)
        assertEquals("\"1\"", rows[1].text)
        assertEquals(EffectiveValueKind.NULL, rows[2].kind)
        assertEquals(EffectiveValueKind.EMPTY_OBJECT, rows[3].kind)
        assertEquals(EffectiveValueKind.EMPTY_ARRAY, rows[4].kind)
        assertEquals("true", rows.last().text)
    }
    @Test fun boundsAndReportsOmittedDataWithoutFalseTruncation() {
        val obj = parse("""{"a":1,"b":2,"c":3}""")
        assertEquals(2, effectiveOptions(obj, limit = 2).count { it.kind == EffectiveValueKind.SCALAR })
        assertEquals(EffectiveValueKind.LIMIT_REACHED, effectiveOptions(obj, limit = 2).last().kind)
        assertFalse(effectiveOptions(obj, limit = 3).any { it.kind == EffectiveValueKind.LIMIT_REACHED })
        assertEquals(EffectiveValueKind.TOO_DEEP, effectiveOptions(parse("""{"a":{"b":1}}"""), maxDepth = 1).single().kind)
        assertEquals(EffectiveValueKind.PATH_TOO_LONG, effectiveOptions(parse("""{"${"x".repeat(513)}":1}""")).single().kind)
        assertEquals(EffectiveValueKind.TOO_LONG, effectiveOptions(parse("""{"a":"${"x".repeat(4097)}"}""")).single().kind)
        assertTrue(effectiveOptions(parse("{}" )).isEmpty())
    }
}
