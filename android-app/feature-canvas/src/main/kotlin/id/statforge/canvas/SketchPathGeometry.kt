package id.statforge.canvas

import kotlin.math.hypot

internal data class SketchPoint(val x: Float, val y: Float)
internal data class SketchPathGeometry(val start: SketchPoint, val control: SketchPoint, val end: SketchPoint)

/** Keep the arrows outside the nodes. Reciprocal paths bend to opposite sides. */
internal fun sketchPathGeometry(from: SketchPoint, to: SketchPoint, radius: Float, reciprocal: Boolean): SketchPathGeometry? {
    if (!from.x.isFinite() || !from.y.isFinite() || !to.x.isFinite() || !to.y.isFinite() || !radius.isFinite() || radius < 0f) return null
    val dx = to.x - from.x
    val dy = to.y - from.y
    val distance = hypot(dx, dy)
    if (!distance.isFinite() || distance <= radius * 2f || distance == 0f) return null
    val bend = if (reciprocal) distance * 0.18f else 0f
    val control = SketchPoint(from.x + dx / 2f - dy / distance * bend, from.y + dy / 2f + dx / distance * bend)
    fun edge(center: SketchPoint): SketchPoint {
        val vx = control.x - center.x
        val vy = control.y - center.y
        val length = hypot(vx, vy)
        return SketchPoint(center.x + vx / length * radius, center.y + vy / length * radius)
    }
    return SketchPathGeometry(edge(from), control, edge(to))
}
