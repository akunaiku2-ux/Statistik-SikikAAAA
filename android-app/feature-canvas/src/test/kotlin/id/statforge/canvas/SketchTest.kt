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
}
