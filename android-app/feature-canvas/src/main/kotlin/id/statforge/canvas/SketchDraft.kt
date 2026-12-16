package id.statforge.canvas

import java.nio.charset.CodingErrorAction
import java.util.Base64

/** A versioned, local-only draft, deliberately separate from the engine project format. */
internal object SketchDraft {
    private const val VERSION = "statforge-sketch-1"
    private const val MAX_LENGTH = 16_384

    fun encode(sketch: Sketch): String = buildString {
        append(VERSION)
        sketch.nodes.forEach {
            append("\nN:")
            append(Base64.getUrlEncoder().withoutPadding().encodeToString(it.toByteArray(Charsets.UTF_8)))
        }
        sketch.paths.forEach { (from, to) -> append("\nP:$from:$to") }
    }

    /** Reject invalid or newer drafts as a whole; never silently overwrite a partial recovery. */
    fun decode(input: String): Sketch? {
        if (input.length > MAX_LENGTH) return null
        val lines = input.split('\n')
        if (lines.firstOrNull() != VERSION) return null
        var sketch = Sketch()
        var sawPath = false
        for (line in lines.drop(1)) {
            when {
                line.startsWith("N:") && !sawPath -> {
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
                line.startsWith("P:") -> {
                    sawPath = true
                    val parts = line.split(':')
                    if (parts.size != 3) return null
                    val from = parts[1].toIntOrNull() ?: return null
                    val to = parts[2].toIntOrNull() ?: return null
                    val next = sketch.connect(from, to)
                    if (next == sketch) return null
                    sketch = next
                }
                else -> return null
            }
        }
        return sketch
    }
}
