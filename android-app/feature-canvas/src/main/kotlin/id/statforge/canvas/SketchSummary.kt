package id.statforge.canvas

/** Structural observations only: these do not validate or estimate a statistical model. */
internal data class SketchSummary(
    val isolated: List<Int>,
    val duplicateNames: List<Int>,
    val hasDirectedCycle: Boolean,
)

internal fun summarizeSketch(sketch: Sketch): SketchSummary {
    val touched = BooleanArray(sketch.nodes.size)
    val neighbors = List(sketch.nodes.size) { mutableListOf<Int>() }
    sketch.paths.forEach { (from, to) ->
        if (from in sketch.nodes.indices && to in sketch.nodes.indices) {
            touched[from] = true
            touched[to] = true
            neighbors[from].add(to)
        }
    }
    // Include all members of duplicate groups, not just the second occurrence.
    val counts = sketch.nodes.groupingBy { it.trim().lowercase(java.util.Locale.ROOT) }.eachCount()
    val duplicates = sketch.nodes.indices.filter { counts[sketch.nodes[it].trim().lowercase(java.util.Locale.ROOT)]!! > 1 }
    val state = IntArray(sketch.nodes.size)
    fun visit(index: Int): Boolean {
        if (state[index] == 1) return true
        if (state[index] == 2) return false
        state[index] = 1
        for (neighbor in neighbors[index]) if (visit(neighbor)) return true
        state[index] = 2
        return false
    }
    val cycle = sketch.nodes.indices.any { visit(it) }
    return SketchSummary(touched.indices.filterNot { touched[it] }, duplicates, cycle)
}

/** A visual graph property only; it is not a claim of SEM validation. */
internal fun nodesWithIncomingPaths(sketch: Sketch): Set<Int> = sketch.paths.asSequence()
    .filter { (from, to) -> from in sketch.nodes.indices && to in sketch.nodes.indices }
    .map { it.second }.toSet()
