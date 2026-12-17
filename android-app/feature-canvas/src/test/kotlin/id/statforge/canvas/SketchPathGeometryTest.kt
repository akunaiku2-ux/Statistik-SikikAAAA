package id.statforge.canvas

import org.junit.Assert.*
import org.junit.Test
import kotlin.math.hypot

class SketchPathGeometryTest {
    @Test fun reciprocalPathsCurveToOppositeSidesAndEndAtNodeEdges() {
        val a = SketchPoint(0f, 0f)
        val b = SketchPoint(100f, 0f)
        val forward = sketchPathGeometry(a, b, 10f, true)!!
        val reverse = sketchPathGeometry(b, a, 10f, true)!!
        assertTrue(forward.control.y > 0f)
        assertTrue(reverse.control.y < 0f)
        assertEquals(10f, hypot(forward.start.x - a.x, forward.start.y - a.y), 0.0001f)
        assertEquals(10f, hypot(forward.end.x - b.x, forward.end.y - b.y), 0.0001f)
    }

    @Test fun singlePathIsStraightAndDegenerateInputsAreRejected() {
        val a = SketchPoint(0f, 0f)
        val b = SketchPoint(0f, 100f)
        val path = sketchPathGeometry(a, b, 10f, false)!!
        assertEquals(0f, path.control.x, 0f)
        assertEquals(10f, path.start.y, 0.0001f)
        assertEquals(90f, path.end.y, 0.0001f)
        assertNull(sketchPathGeometry(a, a, 1f, true))
        assertNull(sketchPathGeometry(a, SketchPoint(0f, 10f), 5f, false))
        assertNull(sketchPathGeometry(a, b, Float.NaN, false))
        assertNull(sketchPathGeometry(a, SketchPoint(Float.POSITIVE_INFINITY, 0f), 1f, false))
    }
}
