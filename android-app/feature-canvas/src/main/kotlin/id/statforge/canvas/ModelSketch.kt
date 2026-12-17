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
import androidx.compose.ui.platform.LocalContext
import androidx.compose.ui.platform.testTag
import androidx.compose.ui.geometry.Offset
import androidx.compose.ui.graphics.Path
import androidx.compose.ui.graphics.drawscope.Stroke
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

/** A local draft only; it is not an engine project and does not fabricate statistical output. */
@Composable
fun ModelSketch() {
    val context = LocalContext.current
    val preferences = remember(context) { context.getSharedPreferences("statforge_canvas_draft", android.content.Context.MODE_PRIVATE) }
    val stored = remember(preferences) { preferences.getString("draft", null) }
    val restored = remember(stored) { stored?.let(SketchDraft::decode) }
    var recoveryNeeded by rememberSaveable { mutableStateOf(stored != null && restored == null) }
    var model by rememberSaveable(stateSaver = SketchSaver) { mutableStateOf(restored ?: Sketch()) }
    val undo = remember { mutableStateListOf<Sketch>() }
    val redo = remember { mutableStateListOf<Sketch>() }
    var name by rememberSaveable { mutableStateOf("") }
    var selected by remember { mutableStateOf<Int?>(null) }
    var renameIndex by rememberSaveable { mutableStateOf<Int?>(null) }
    var renameInput by rememberSaveable { mutableStateOf("") }
    var replaceDraftRequested by rememberSaveable { mutableStateOf(false) }
    var removeIndex by rememberSaveable { mutableStateOf<Int?>(null) }
    fun save(next: Sketch) {
        model = next
        preferences.edit().putString("draft", SketchDraft.encode(next)).apply()
    }
    fun apply(next: Sketch) {
        if (next == model) return
        undo.add(model)
        if (undo.size > 50) undo.removeAt(0)
        save(next)
        redo.clear()
        selected = null
    }
    val primary = MaterialTheme.colorScheme.primary
    val onPrimary = MaterialTheme.colorScheme.onPrimary
    val description = stringResource(R.string.diagram_description)
    if (replaceDraftRequested && recoveryNeeded) {
        AlertDialog(
            onDismissRequest = { replaceDraftRequested = false },
            title = { Text(stringResource(R.string.replace_draft_confirm_title)) },
            text = { Text(stringResource(R.string.replace_draft_confirm_description)) },
            confirmButton = { TextButton(onClick = {
                save(Sketch()); undo.clear(); redo.clear(); selected = null; recoveryNeeded = false; replaceDraftRequested = false
            }, modifier = Modifier.testTag("confirm_replace_draft")) { Text(stringResource(R.string.replace_draft)) } },
            dismissButton = { TextButton(onClick = { replaceDraftRequested = false }) { Text(stringResource(R.string.cancel)) } },
        )
    }
    val removeTarget = removeIndex?.takeIf { it in model.nodes.indices && !recoveryNeeded }
    if (removeTarget != null) {
        val affected = model.paths.count { (from, to) -> from == removeTarget || to == removeTarget }
        AlertDialog(
            onDismissRequest = { removeIndex = null },
            title = { Text(stringResource(R.string.confirm_remove_construct_title)) },
            text = { Text(stringResource(R.string.confirm_remove_construct_description, model.nodes[removeTarget], affected)) },
            confirmButton = { TextButton(onClick = { apply(model.removeConstruct(removeTarget)); removeIndex = null },
                modifier = Modifier.testTag("confirm_remove_construct")) { Text(stringResource(R.string.remove)) } },
            dismissButton = { TextButton(onClick = { removeIndex = null }) { Text(stringResource(R.string.cancel)) } },
        )
    }
    val target = renameIndex?.takeIf { it in model.nodes.indices && !recoveryNeeded }
    if (target != null) {
        AlertDialog(
            onDismissRequest = { renameIndex = null },
            title = { Text(stringResource(R.string.rename_construct)) },
            text = { OutlinedTextField(value = renameInput, onValueChange = { if (it.length <= 120) renameInput = it },
                label = { Text(stringResource(R.string.construct_name)) }, singleLine = true,
                isError = renameInput.isNotEmpty() && !validConstructName(renameInput), modifier = Modifier.testTag("rename_construct_input")) },
            confirmButton = { TextButton(onClick = { apply(model.renameConstruct(target, renameInput)); renameIndex = null },
                enabled = validConstructName(renameInput), modifier = Modifier.testTag("rename_construct_save")) { Text(stringResource(R.string.save_name)) } },
            dismissButton = { TextButton(onClick = { renameIndex = null }) { Text(stringResource(R.string.cancel)) } },
        )
    }
    Column(Modifier.fillMaxSize().verticalScroll(rememberScrollState()).padding(vertical = 16.dp), verticalArrangement = Arrangement.spacedBy(8.dp)) {
        Text(stringResource(R.string.canvas_title), style = MaterialTheme.typography.headlineSmall)
        Text(stringResource(R.string.canvas_notice), style = MaterialTheme.typography.bodySmall)
        if (recoveryNeeded) {
            Text(stringResource(R.string.draft_unreadable), color = MaterialTheme.colorScheme.error)
            OutlinedButton(onClick = { replaceDraftRequested = true }, modifier = Modifier.testTag("replace_unreadable_draft")) {
                Text(stringResource(R.string.replace_draft))
            }
        }
        OutlinedTextField(value = name, onValueChange = { if (it.length <= 120) name = it }, label = { Text(stringResource(R.string.construct_name)) }, singleLine = true, modifier = Modifier.testTag("construct_name_input"))
        Button(onClick = { apply(model.addConstruct(name)); name = "" }, enabled = !recoveryNeeded && validConstructName(name) && model.nodes.size < 8, modifier = Modifier.testTag("add_construct")) { Text(stringResource(R.string.add_construct)) }
        Row(Modifier.horizontalScroll(rememberScrollState()), horizontalArrangement = Arrangement.spacedBy(8.dp)) {
            OutlinedButton(onClick = { redo.add(model); save(undo.removeAt(undo.lastIndex)); selected = null }, enabled = !recoveryNeeded && undo.isNotEmpty()) { Text(stringResource(R.string.undo)) }
            OutlinedButton(onClick = { undo.add(model); save(redo.removeAt(redo.lastIndex)); selected = null }, enabled = !recoveryNeeded && redo.isNotEmpty()) { Text(stringResource(R.string.redo)) }
        }
        if (model.nodes.isNotEmpty()) {
            val summary = remember(model) { summarizeSketch(model) }
            Text(stringResource(R.string.sketch_structure, model.nodes.size, model.paths.size), style = MaterialTheme.typography.titleSmall)
            Text(stringResource(R.string.sketch_summary_notice), style = MaterialTheme.typography.bodySmall)
            if (summary.duplicateNames.isNotEmpty()) Text(stringResource(R.string.sketch_duplicate_names,
                summary.duplicateNames.joinToString(", ") { "${it + 1}. ${model.nodes[it]}" }), modifier = Modifier.testTag("sketch_duplicate_names"))
            if (summary.isolated.isNotEmpty()) Text(stringResource(R.string.sketch_isolated,
                summary.isolated.joinToString(", ") { "${it + 1}. ${model.nodes[it]}" }), modifier = Modifier.testTag("sketch_isolated"))
            if (summary.hasDirectedCycle) Text(stringResource(R.string.sketch_cycle), modifier = Modifier.testTag("sketch_cycle"))
            Text(stringResource(R.string.connect_help))
            Row(Modifier.horizontalScroll(rememberScrollState()), horizontalArrangement = Arrangement.spacedBy(8.dp)) {
                model.nodes.forEachIndexed { index, label ->
                    FilterChip(selected = selected == index, enabled = !recoveryNeeded, onClick = {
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
                val fromCenter = position(from); val toCenter = position(to)
                val geometry = sketchPathGeometry(SketchPoint(fromCenter.x, fromCenter.y), SketchPoint(toCenter.x, toCenter.y),
                    radius, (to to from) in model.paths) ?: return@forEach
                val tip = Offset(geometry.end.x, geometry.end.y)
                val angle = atan2(geometry.end.y - geometry.control.y, geometry.end.x - geometry.control.x)
                val curve = Path().apply {
                    moveTo(geometry.start.x, geometry.start.y)
                    quadraticTo(geometry.control.x, geometry.control.y, geometry.end.x, geometry.end.y)
                }
                drawPath(curve, primary, style = Stroke(width = 3.dp.toPx()))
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
        model.nodes.forEachIndexed { index, label ->
            Column(Modifier.fillMaxWidth()) {
                Text("${index + 1}. $label")
                Row(Modifier.horizontalScroll(rememberScrollState())) {
                    TextButton(onClick = { renameIndex = index; renameInput = label }, enabled = !recoveryNeeded,
                        modifier = Modifier.testTag("rename_construct_$index")) { Text(stringResource(R.string.rename_construct)) }
                    TextButton(onClick = { removeIndex = index }, enabled = !recoveryNeeded, modifier = Modifier.testTag("remove_construct_$index")) {
                        Text(stringResource(R.string.remove_construct, "${index + 1}. $label"))
                    }
                }
            }
        }
        model.paths.forEach { (from, to) ->
            val source = "${from + 1}. ${model.nodes[from]}"
            val destination = "${to + 1}. ${model.nodes[to]}"
            Column(Modifier.fillMaxWidth()) {
                Text("$source → $destination")
                TextButton(onClick = { apply(model.removePath(from, to)) }, enabled = !recoveryNeeded) {
                    Text(stringResource(R.string.remove_path, source, destination))
                }
            }
        }
    }
}
