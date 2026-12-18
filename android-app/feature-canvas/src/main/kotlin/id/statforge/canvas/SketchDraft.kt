package id.statforge.canvas

import java.nio.charset.CodingErrorAction
import java.util.Base64

/** A versioned, local-only draft, deliberately separate from the engine project format. */
internal object SketchDraft {
    private const val VERSION_1 = "statforge-sketch-1"
    private const val VERSION_2 = "statforge-sketch-2"
    private const val MAX_LENGTH = 16_384

    fun encode(sketch: Sketch): String = buildString {
        append(VERSION_2)
        sketch.nodes.forEach {
            append("\nN:")
            append(Base64.getUrlEncoder().withoutPadding().encodeToString(it.toByteArray(Charsets.UTF_8)))
        }
        sketch.paths.forEach { (from, to) -> append("\nP:$from:$to") }
        sketch.positions.forEachIndexed { index, point -> append("\nM:$index:${point.x}:${point.y}") }
    }

    /** Reject invalid or newer drafts as a whole; never silently overwrite a partial recovery. */
    fun decode(input: String): Sketch? {
        if (input.length > MAX_LENGTH) return null
        val lines = input.split('\n')
        val version = lines.firstOrNull()
        if (version != VERSION_1 && version != VERSION_2) return null
        var sketch = Sketch()
        var section = 0
        val positions = mutableMapOf<Int, SketchPoint>()
        for (line in lines.drop(1)) {
            when {
                line.startsWith("N:") && section == 0 -> {
                    val name = try {
                        val bytes = Base64.getUrlDecoder().decode(line.substring(2))
                        Charsets.UTF_8.newDecoder().onMalformedInput(CodingErrorAction.REPORT)
                            .onUnmappableCharacter(CodingErrorAction.REPORT).decode(java.nio.ByteBuffer.wrap(bytes)).toString()
                    } catch (_: IllegalArgumentException) { return null
                    } catch (_: java.nio.charset.CharacterCodingException) { return null }
                    val next = sketch.addConstruct(name)
                    if (next == sketch || next.nodes.last() != name) return null
                    sketch = next
                }
                line.startsWith("P:") && section <= 1 -> {
                    section = 1
                    val parts = line.split(':')
                    if (parts.size != 3) return null
                    val from = parts[1].toIntOrNull() ?: return null
                    val to = parts[2].toIntOrNull() ?: return null
                    val next = sketch.connect(from, to)
                    if (next == sketch) return null
                    sketch = next
                }
                line.startsWith("M:") && version == VERSION_2 -> {
                    section = 2
                    val parts = line.split(':')
                    if (parts.size != 4) return null
                    val index = parts[1].toIntOrNull() ?: return null
                    val x = parts[2].toFloatOrNull() ?: return null
                    val y = parts[3].toFloatOrNull() ?: return null
                    if (index !in sketch.nodes.indices || positions.put(index, SketchPoint(x, y)) != null) return null
                }
                else -> return null
            }
        }
        if (version == VERSION_1) return sketch
        if (positions.size != sketch.nodes.size) return null
        val ordered = sketch.nodes.indices.map { positions[it] ?: return null }
        if (!validSketchPositions(ordered)) return null
        return sketch.copy(positions = ordered)
    }
}
