package id.statforge.canvas

/** Local model sketch; indices refer only to nodes within this value. */
internal data class Sketch(val nodes: List<String> = emptyList(), val paths: List<Pair<Int, Int>> = emptyList()) {
    fun addConstruct(input: String): Sketch {
        val name = input.trim()
        if (name.isEmpty() || nodes.size >= 8) return this
        return copy(nodes = nodes + name)
    }

    fun connect(from: Int, to: Int): Sketch {
        if (from !in nodes.indices || to !in nodes.indices || from == to || (from to to) in paths) return this
        return copy(paths = paths + (from to to))
    }
}
