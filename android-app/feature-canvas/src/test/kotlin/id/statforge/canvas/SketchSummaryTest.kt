package id.statforge.canvas

import org.junit.Assert.*
import org.junit.Test

class SketchSummaryTest {
    @Test fun incomingPathClassificationReflectsOnlyTheDrawing() {
        val sketch = Sketch().addConstruct("A").addConstruct("B").addConstruct("C").connect(0, 1).connect(2, 1)
        assertEquals(setOf(1), nodesWithIncomingPaths(sketch))
        assertEquals(setOf(1, 2), nodesWithIncomingPaths(sketch.connect(1, 2)))
        assertEquals(emptySet<Int>(), nodesWithIncomingPaths(sketch.removePath(0, 1).removePath(2, 1)))
    }

    @Test fun reportsIsolatedAndDuplicateNamesWithoutMutatingSketch() {
        val sketch = Sketch().addConstruct("Income").addConstruct("income").addConstruct("Other").connect(0, 2)
        val summary = summarizeSketch(sketch)
        assertEquals(listOf(1), summary.isolated)
        assertEquals(listOf(0, 1), summary.duplicateNames)
        assertFalse(summary.hasDirectedCycle)
        assertEquals(listOf(0 to 2), sketch.paths)
    }
    @Test fun distinguishesDirectedCyclesFromConvergingPaths() {
        val acyclic = Sketch().addConstruct("A").addConstruct("B").addConstruct("C")
            .connect(0, 1).connect(0, 2).connect(1, 2)
        assertFalse(summarizeSketch(acyclic).hasDirectedCycle)
        assertTrue(summarizeSketch(acyclic.connect(2, 0)).hasDirectedCycle)
        assertFalse(summarizeSketch(Sketch()).hasDirectedCycle)
        assertTrue(summarizeSketch(Sketch().addConstruct("A").addConstruct("B").connect(0, 1).connect(1, 0)).hasDirectedCycle)
    }
}
