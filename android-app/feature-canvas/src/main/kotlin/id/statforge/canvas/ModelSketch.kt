package id.statforge.canvas

import android.graphics.Paint
import androidx.compose.foundation.Canvas
import androidx.compose.foundation.horizontalScroll
import androidx.compose.foundation.layout.*
import androidx.compose.foundation.rememberScrollState
import androidx.compose.foundation.verticalScroll
import androidx.compose.material3.*
import androidx.compose.runtime.*
import androidx.compose.runtime.saveable.rememberSaveable
import androidx.compose.runtime.saveable.listSaver
import androidx.compose.ui.Modifier
import androidx.compose.ui.geometry.Offset
import androidx.compose.ui.graphics.nativeCanvas
import androidx.compose.ui.graphics.toArgb
import androidx.compose.ui.res.stringResource
import androidx.compose.ui.semantics.contentDescription
import androidx.compose.ui.semantics.semantics
import androidx.compose.ui.unit.dp
import kotlin.math.atan2
import kotlin.math.cos
import kotlin.math.sin

private val SketchSaver = listSaver<Sketch, String>(
    save = { sketch -> sketch.nodes.map { "N:" + it } + sketch.paths.map { "P:${it.first}:${it.second}" } },
    restore = { entries ->
        val nodes = entries.filter { it.startsWith("N:") }.map { it.substring(2) }
        val paths = entries.filter { it.startsWith("P:") }.mapNotNull { entry ->
            val parts = entry.split(":")
            val from = parts.getOrNull(1)?.toIntOrNull()
            val to = parts.getOrNull(2)?.toIntOrNull()
            if (from != null && to != null && from in nodes.indices && to in nodes.indices && from != to) from to to else null
        }
        Sketch(nodes, paths)
    },
)

/** A local, explicitly unsaved sketch; it does not fabricate statistical output. */
@Composable
fun ModelSketch() {
    var model by rememberSaveable(stateSaver = SketchSaver) { mutableStateOf(Sketch()) }
    val undo = remember { mutableStateListOf<Sketch>() }
    val redo = remember { mutableStateListOf<Sketch>() }
    var name by rememberSaveable { mutableStateOf("") }
    var selected by remember { mutableStateOf<Int?>(null) }
    fun apply(next: Sketch) { undo.add(model); model = next; redo.clear(); selected = null }
    val primary = MaterialTheme.colorScheme.primary
    val onPrimary = MaterialTheme.colorScheme.onPrimary
    val description = stringResource(R.string.diagram_description)
    Column(Modifier.fillMaxSize().verticalScroll(rememberScrollState()).padding(vertical = 16.dp), verticalArrangement = Arrangement.spacedBy(8.dp)) {
        Text(stringResource(R.string.canvas_title), style = MaterialTheme.typography.headlineSmall)
        Text(stringResource(R.string.canvas_notice), style = MaterialTheme.typography.bodySmall)
        OutlinedTextField(value = name, onValueChange = { name = it }, label = { Text(stringResource(R.string.construct_name)) }, singleLine = true)
        Button(onClick = { apply(model.addConstruct(name)); name = "" }, enabled = name.isNotBlank() && model.nodes.size < 8) { Text(stringResource(R.string.add_construct)) }
        Row(horizontalArrangement = Arrangement.spacedBy(8.dp)) {
            OutlinedButton(onClick = { redo.add(model); model = undo.removeAt(undo.lastIndex); selected = null }, enabled = undo.isNotEmpty()) { Text(stringResource(R.string.undo)) }
            OutlinedButton(onClick = { undo.add(model); model = redo.removeAt(redo.lastIndex); selected = null }, enabled = redo.isNotEmpty()) { Text(stringResource(R.string.redo)) }
        }
        if (model.nodes.isNotEmpty()) {
            Text(stringResource(R.string.connect_help))
            Row(Modifier.horizontalScroll(rememberScrollState()), horizontalArrangement = Arrangement.spacedBy(8.dp)) {
                model.nodes.forEachIndexed { index, label ->
                    FilterChip(selected = selected == index, onClick = {
                        val from = selected
                        if (from == null) selected = index
                        else if (from == index) selected = null
                        else if ((from to index) !in model.paths) apply(model.connect(from, index))
                        else selected = null
                    }, label = { Text(label) })
                }
            }
            if (selected != null) TextButton(onClick = { selected = null }) { Text(stringResource(R.string.clear_selection)) }
        }
        Canvas(Modifier.fillMaxWidth().height(240.dp).semantics { contentDescription = description }) {
            fun position(index: Int): Offset = Offset(size.width * ((index % 4 + 0.5f) / 4f), size.height * ((index / 4 + 0.5f) / 2f))
            val radius = minOf(size.width / 14f, size.height / 7f)
            model.paths.forEach { (from, to) ->
                val start = position(from); val end = position(to)
                val angle = atan2(end.y - start.y, end.x - start.x)
                val tip = Offset(end.x - cos(angle) * radius, end.y - sin(angle) * radius)
                drawLine(primary, start, tip, strokeWidth = 3.dp.toPx())
                val length = 10.dp.toPx()
                drawLine(primary, tip, Offset(tip.x - cos(angle - 0.5f) * length, tip.y - sin(angle - 0.5f) * length), strokeWidth = 3.dp.toPx())
                drawLine(primary, tip, Offset(tip.x - cos(angle + 0.5f) * length, tip.y - sin(angle + 0.5f) * length), strokeWidth = 3.dp.toPx())
            }
            model.nodes.forEachIndexed { index, _ ->
                val center = position(index)
                drawCircle(primary, radius, center)
                drawContext.canvas.nativeCanvas.drawText((index + 1).toString(), center.x, center.y + 5.dp.toPx(), Paint().apply {
                    color = onPrimary.toArgb(); textAlign = Paint.Align.CENTER; textSize = 16.dp.toPx(); isAntiAlias = true
                })
            }
        }
        model.nodes.forEachIndexed { index, label -> Text("${index + 1}. $label") }
        model.paths.forEach { (from, to) -> Text("${model.nodes[from]} → ${model.nodes[to]}") }
    }
}
