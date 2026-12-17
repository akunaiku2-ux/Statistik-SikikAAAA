package id.statforge.canvas

import org.junit.Assert.*
import org.junit.Test

class SketchDraftTest {
    @Test fun roundTripsUnicodeAndPaths() {
        val sketch = Sketch().addConstruct("Penghasilan: α\n家庭").addConstruct("B").connect(0, 1)
        assertEquals(sketch, SketchDraft.decode(SketchDraft.encode(sketch)))
        assertEquals(Sketch(), SketchDraft.decode(SketchDraft.encode(Sketch())))
    }

    @Test fun rejectsCorruptAndFutureDraftsRatherThanPartiallyRestoring() {
        listOf("statforge-sketch-3", "statforge-sketch-1\nN:***", "statforge-sketch-1\nP:0:1",
            "statforge-sketch-1\nN:QQ\nN:Qg\nP:0:1\nP:0:1", "statforge-sketch-1\nN:_w",
            "statforge-sketch-1\nN:QQ\nP:0:0\nN:Qg", "x".repeat(16385)).forEach {
            assertNull(SketchDraft.decode(it))
        }
    }

    @Test fun readsVersionOneAndRoundTripsPositionedVersionTwo() {
        val old = "statforge-sketch-1\nN:QQ\nN:Qg\nP:0:1"
        val decoded = requireNotNull(SketchDraft.decode(old))
        assertEquals(listOf(defaultSketchPosition(0), defaultSketchPosition(1)), decoded.positions)
        val moved = decoded.moveConstruct(0, SketchPoint(0.15f, 0.65f))
        assertNotEquals(decoded, moved)
        assertEquals(moved, SketchDraft.decode(SketchDraft.encode(moved)))
        assertEquals(decoded.paths, moved.paths)
    }

    @Test fun rejectsPartialDuplicateOverlappingOrInvalidPositions() {
        val prefix = "statforge-sketch-2\nN:QQ\nN:Qg"
        listOf("$prefix\nM:0:0.2:0.3", "$prefix\nM:0:0.2:0.3\nM:0:0.5:0.3",
            "$prefix\nM:0:NaN:0.3\nM:1:0.5:0.3", "$prefix\nM:0:0.2:0.3\nM:1:0.21:0.31",
            "$prefix\nM:0:0.2:0.3\nM:2:0.5:0.3", "$prefix\nM:0:0.2:0.3\nM:1:0.5:0.3\nP:0:1").forEach {
            assertNull(SketchDraft.decode(it))
        }
    }

    @Test fun removingConstructReindexesRemainingPaths() {
        val model = Sketch().addConstruct("A").addConstruct("B").addConstruct("C")
            .connect(0, 2).connect(1, 2).connect(2, 0)
        val next = model.removeConstruct(1)
        assertEquals(listOf("A", "C"), next.nodes)
        assertEquals(listOf(0 to 1, 1 to 0), next.paths)
        assertEquals(listOf(1 to 0), next.removePath(0, 1).paths)
        assertEquals(next, next.removeConstruct(8))
        assertEquals(Sketch(), Sketch().addConstruct("a".repeat(121)))
    }
}
