package id.statforge.canvas

import kotlin.math.abs

internal fun validConstructName(input: String): Boolean {
    val name = input.trim()
    return name.isNotEmpty() && name.length <= 120 && Charsets.UTF_8.newEncoder().canEncode(name)
}

/** Coordinates are normalized to the diagram; they are not statistical model data. */
internal fun defaultSketchPosition(index: Int) = SketchPoint((index % 4 + 0.5f) / 4f, (index / 4 + 0.5f) / 2f)
/** Bounded 5% grid shared by visual rendering and snapping. */
internal val sketchGridPoints: List<SketchPoint> = (3..17).flatMap { y -> (2..18).map { x -> SketchPoint(x / 20f, y / 20f) } }
internal fun validSketchPosition(point: SketchPoint) = point.x.isFinite() && point.y.isFinite() && point.x in 0.1f..0.9f && point.y in 0.15f..0.85f
private fun separated(a: SketchPoint, b: SketchPoint) = abs(a.x - b.x) >= 0.15f || abs(a.y - b.y) >= 0.30f
internal fun validSketchPositions(positions: List<SketchPoint>): Boolean = positions.all(::validSketchPosition) &&
    positions.indices.all { i -> (0 until i).all { j -> separated(positions[i], positions[j]) } }

/** Local model sketch; indices refer only to nodes within this value. */
internal data class Sketch(
    val nodes: List<String> = emptyList(),
    val paths: List<Pair<Int, Int>> = emptyList(),
    val positions: List<SketchPoint> = nodes.indices.map(::defaultSketchPosition),
) {
    fun availablePosition(): SketchPoint? = (0 until 8).asSequence().map(::defaultSketchPosition)
        .firstOrNull { candidate -> positions.all { separated(candidate, it) } }

    fun addConstruct(input: String): Sketch {
        val name = input.trim()
        if (!validConstructName(input) || nodes.size >= 8) return this
        val position = availablePosition() ?: return this
        return copy(nodes = nodes + name, positions = positions + position)
    }

    fun moveConstruct(index: Int, position: SketchPoint): Sketch {
        if (index !in nodes.indices || !validSketchPosition(position) ||
            positions.indices.any { it != index && !separated(position, positions[it]) } || positions[index] == position) return this
        return copy(positions = positions.mapIndexed { i, old -> if (i == index) position else old })
    }

    fun autoLayout(): Sketch = copy(positions = nodes.indices.map(::defaultSketchPosition))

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
            positions = positions.filterIndexed { i, _ -> i != index },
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
