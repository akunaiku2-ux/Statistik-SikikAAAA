package id.statforge.canvas

import org.junit.Assert.*
import org.junit.Test

class SketchTest {
    @Test fun validatesConstructsAndConnections() {
        val empty = Sketch()
        assertEquals(empty, empty.addConstruct(" "))
        val one = empty.addConstruct("  A  ")
        val two = one.addConstruct("B")
        assertEquals(listOf("A", "B"), two.nodes)
        assertEquals(two, two.connect(0, 0))
        assertEquals(two, two.connect(-1, 1))
        val connected = two.connect(0, 1)
        assertEquals(listOf(0 to 1), connected.paths)
        assertEquals(connected, connected.connect(0, 1))
        assertEquals(emptyList<String>(), empty.nodes)
    }
    @Test fun limitsConstructCount() {
        var sketch = Sketch()
        repeat(12) { sketch = sketch.addConstruct("N$it") }
        assertEquals(8, sketch.nodes.size)
    }
    @Test fun snapGridIsBoundedAndHasExpectedSteps() {
        assertEquals(255, sketchGridPoints.size)
        assertEquals(SketchPoint(0.10f, 0.15f), sketchGridPoints.first())
        assertEquals(SketchPoint(0.90f, 0.85f), sketchGridPoints.last())
        assertTrue(sketchGridPoints.all(::validSketchPosition))
        assertEquals(sketchGridPoints.size, sketchGridPoints.distinct().size)
    }

    @Test fun movingAndAutoLayoutPreservePathsAndRejectOverlap() {
        val model = Sketch().addConstruct("A").addConstruct("B").connect(0, 1)
        val moved = model.moveConstruct(0, SketchPoint(0.15f, 0.65f))
        assertEquals(SketchPoint(0.15f, 0.65f), moved.positions[0])
        assertEquals(model.paths, moved.paths)
        assertEquals(moved, moved.moveConstruct(0, moved.positions[1]))
        assertEquals(moved, moved.moveConstruct(0, SketchPoint(Float.NaN, 0.5f)))
        assertEquals(model, moved.autoLayout())
        val removed = moved.removeConstruct(0)
        assertEquals(listOf(moved.positions[1]), removed.positions)
        assertEquals(removed, SketchDraft.decode(SketchDraft.encode(removed)))
    }

    @Test fun autoLayoutMakesRoomWithoutRemovingConstructsOrPaths() {
        val model = Sketch().addConstruct("A").addConstruct("B").addConstruct("C").connect(0, 1)
        val changed = model.moveConstruct(0, SketchPoint(0.15f, 0.65f))
        val layout = changed.autoLayout()
        assertEquals(model, layout)
        assertEquals(model.paths, layout.paths)
        assertTrue(validSketchPositions(layout.positions))
    }

    @Test fun renamePreservesPathsAndRejectsInvalidNames() {
        val model = Sketch().addConstruct("A").addConstruct("B").connect(0, 1)
        val renamed = model.renameConstruct(0, "  Alpha  ")
        assertEquals(listOf("Alpha", "B"), renamed.nodes)
        assertEquals(listOf(0 to 1), renamed.paths)
        assertEquals(renamed, renamed.renameConstruct(0, " "))
        assertEquals(renamed, renamed.renameConstruct(0, "a".repeat(121)))
        assertEquals(renamed, renamed.renameConstruct(0, "\uD800"))
        assertEquals(renamed, renamed.renameConstruct(-1, "Other"))
        assertEquals(renamed, SketchDraft.decode(SketchDraft.encode(renamed)))
    }

}
