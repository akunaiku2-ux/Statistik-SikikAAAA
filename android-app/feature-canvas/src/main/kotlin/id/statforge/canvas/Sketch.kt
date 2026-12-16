package id.statforge.canvas

internal fun validConstructName(input: String): Boolean {
    val name = input.trim()
    return name.isNotEmpty() && name.length <= 120 && Charsets.UTF_8.newEncoder().canEncode(name)
}

/** Local model sketch; indices refer only to nodes within this value. */
internal data class Sketch(val nodes: List<String> = emptyList(), val paths: List<Pair<Int, Int>> = emptyList()) {
    fun addConstruct(input: String): Sketch {
        val name = input.trim()
        if (!validConstructName(input) || nodes.size >= 8) return this
        return copy(nodes = nodes + name)
    }

    fun renameConstruct(index: Int, input: String): Sketch {
        if (index !in nodes.indices || !validConstructName(input)) return this
        val name = input.trim()
        if (nodes[index] == name) return this
        return copy(nodes = nodes.mapIndexed { i, previous -> if (i == index) name else previous })
    }

    fun removeConstruct(index: Int): Sketch {
        if (index !in nodes.indices) return this
        fun shift(value: Int) = if (value > index) value - 1 else value
        return copy(
            nodes = nodes.filterIndexed { i, _ -> i != index },
            paths = paths.filter { (from, to) -> from != index && to != index }
                .map { (from, to) -> shift(from) to shift(to) },
        )
    }

    fun removePath(from: Int, to: Int): Sketch =
        if ((from to to) in paths) copy(paths = paths - (from to to)) else this

    fun connect(from: Int, to: Int): Sketch {
        if (from !in nodes.indices || to !in nodes.indices || from == to || (from to to) in paths) return this
        return copy(paths = paths + (from to to))
    }
}
