package id.statforge.canvas

import android.graphics.Paint
import androidx.compose.foundation.Canvas
import androidx.compose.foundation.horizontalScroll
import androidx.compose.foundation.gestures.detectDragGesturesAfterLongPress
import androidx.compose.foundation.layout.*
import androidx.compose.foundation.rememberScrollState
import androidx.compose.foundation.verticalScroll
import androidx.compose.material3.*
import androidx.compose.runtime.*
import androidx.compose.runtime.saveable.rememberSaveable
import androidx.compose.runtime.saveable.listSaver
import androidx.compose.ui.Modifier
import androidx.compose.ui.platform.LocalContext
import androidx.compose.ui.platform.LocalHapticFeedback
import androidx.compose.ui.hapticfeedback.HapticFeedbackType
import androidx.compose.ui.input.pointer.pointerInput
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
import kotlin.math.roundToInt

private val SketchSaver = listSaver<Sketch, String>(
    save = { listOf(SketchDraft.encode(it)) },
    restore = { entries -> entries.singleOrNull()?.let(SketchDraft::decode) },
)

/** A local draft only; it is not an engine project and does not fabricate statistical output. */
@Composable
fun ModelSketch() {
    val context = LocalContext.current
    val haptic = LocalHapticFeedback.current
    val preferences = remember(context) { context.getSharedPreferences("statforge_canvas_draft", android.content.Context.MODE_PRIVATE) }
    fun readDraft() = runCatching { preferences.getString("draft", null) }.getOrElse { "!unreadable!" }
    val stored = remember(preferences) { readDraft() }
    val restored = remember(stored) { stored?.let(SketchDraft::decode) }
    var recoveryNeeded by rememberSaveable { mutableStateOf(stored != null && restored == null) }
    var model by rememberSaveable(stateSaver = SketchSaver) { mutableStateOf(restored ?: Sketch()) }
    var expectedDraft by rememberSaveable { mutableStateOf(stored) }
    var externalChange by remember { mutableStateOf(false) }
    DisposableEffect(preferences) {
        val listener = android.content.SharedPreferences.OnSharedPreferenceChangeListener { _, key ->
            if ((key == "draft" || key == null) && readDraft() != expectedDraft) externalChange = true
        }
        preferences.registerOnSharedPreferenceChangeListener(listener)
        if (readDraft() != expectedDraft) externalChange = true
        onDispose { preferences.unregisterOnSharedPreferenceChangeListener(listener) }
    }
    val locked = recoveryNeeded || externalChange
    val undo = remember { mutableStateListOf<Sketch>() }
    val redo = remember { mutableStateListOf<Sketch>() }
    var name by rememberSaveable { mutableStateOf("") }
    var selected by remember { mutableStateOf<Int?>(null) }
    var renameIndex by rememberSaveable { mutableStateOf<Int?>(null) }
    var renameInput by rememberSaveable { mutableStateOf("") }
    var replaceDraftRequested by rememberSaveable { mutableStateOf(false) }
    var removeIndex by rememberSaveable { mutableStateOf<Int?>(null) }
    var moveIndex by rememberSaveable { mutableStateOf<Int?>(null) }
    var moveBlocked by remember { mutableStateOf(false) }
    var zoom by rememberSaveable { mutableFloatStateOf(1f) }
    var dragIndex by remember { mutableStateOf<Int?>(null) }
    var dragPreview by remember { mutableStateOf<SketchPoint?>(null) }
    fun save(next: Sketch): Boolean {
        if (externalChange || readDraft() != expectedDraft) {
            externalChange = true
            return false
        }
        val encoded = SketchDraft.encode(next)
        val previous = expectedDraft
        expectedDraft = encoded
        val written = runCatching { preferences.edit().putString("draft", encoded).apply(); true }.getOrDefault(false)
        if (!written) { expectedDraft = previous; externalChange = true; return false }
        model = next
        return true
    }
    fun apply(next: Sketch): Boolean {
        if (locked || next == model) return false
        val previous = model
        if (!save(next)) return false
        undo.add(previous)
        if (undo.size > 50) undo.removeAt(0)
        redo.clear()
        selected = null
        return true
    }
    fun move(index: Int, position: SketchPoint) {
        val next = model.moveConstruct(index, position)
        moveBlocked = next == model && model.positions.getOrNull(index) != position
        if (next != model && apply(next)) haptic.performHapticFeedback(HapticFeedbackType.TextHandleMove)
    }
    val primary = MaterialTheme.colorScheme.primary
    val onPrimary = MaterialTheme.colorScheme.onPrimary
    val gridColor = MaterialTheme.colorScheme.outlineVariant
    val incomingColor = MaterialTheme.colorScheme.tertiary
    val onIncoming = MaterialTheme.colorScheme.onTertiary
    val incoming = remember(model) { nodesWithIncomingPaths(model) }
    val description = stringResource(R.string.diagram_description)
    if (replaceDraftRequested && recoveryNeeded && !externalChange) {
        AlertDialog(
            onDismissRequest = { replaceDraftRequested = false },
            title = { Text(stringResource(R.string.replace_draft_confirm_title)) },
            text = { Text(stringResource(R.string.replace_draft_confirm_description)) },
            confirmButton = { TextButton(onClick = {
                if (save(Sketch())) {
                    undo.clear(); redo.clear(); selected = null; moveIndex = null; moveBlocked = false; recoveryNeeded = false
                }
                replaceDraftRequested = false
            }, modifier = Modifier.testTag("confirm_replace_draft")) { Text(stringResource(R.string.replace_draft)) } },
            dismissButton = { TextButton(onClick = { replaceDraftRequested = false }) { Text(stringResource(R.string.cancel)) } },
        )
    }
    val removeTarget = removeIndex?.takeIf { it in model.nodes.indices && !locked }
    if (removeTarget != null) {
        val affected = model.paths.count { (from, to) -> from == removeTarget || to == removeTarget }
        AlertDialog(
            onDismissRequest = { removeIndex = null },
            title = { Text(stringResource(R.string.confirm_remove_construct_title)) },
            text = { Text(stringResource(R.string.confirm_remove_construct_description, model.nodes[removeTarget], affected)) },
            confirmButton = { TextButton(onClick = { apply(model.removeConstruct(removeTarget)); removeIndex = null; moveIndex = null; moveBlocked = false },
                modifier = Modifier.testTag("confirm_remove_construct")) { Text(stringResource(R.string.remove)) } },
            dismissButton = { TextButton(onClick = { removeIndex = null }) { Text(stringResource(R.string.cancel)) } },
        )
    }
    val target = renameIndex?.takeIf { it in model.nodes.indices && !locked }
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
        if (externalChange) {
            Text(stringResource(R.string.draft_changed), color = MaterialTheme.colorScheme.error)
            OutlinedButton(onClick = {
                val latest = readDraft()
                val decoded = latest?.let(SketchDraft::decode)
                expectedDraft = latest
                model = decoded ?: Sketch()
                recoveryNeeded = latest != null && decoded == null
                externalChange = false
                undo.clear(); redo.clear(); selected = null; moveIndex = null; moveBlocked = false
                renameIndex = null; removeIndex = null; replaceDraftRequested = false
            }, modifier = Modifier.testTag("reload_canvas_draft")) { Text(stringResource(R.string.reload_draft)) }
        } else if (recoveryNeeded) {
            Text(stringResource(R.string.draft_unreadable), color = MaterialTheme.colorScheme.error)
            OutlinedButton(onClick = { replaceDraftRequested = true }, modifier = Modifier.testTag("replace_unreadable_draft")) {
                Text(stringResource(R.string.replace_draft))
            }
        }
        OutlinedTextField(value = name, onValueChange = { if (it.length <= 120) name = it }, label = { Text(stringResource(R.string.construct_name)) }, singleLine = true, modifier = Modifier.testTag("construct_name_input"))
        Button(onClick = { if (apply(model.addConstruct(name))) name = "" }, enabled = !locked && validConstructName(name) && model.nodes.size < 8 && model.availablePosition() != null, modifier = Modifier.testTag("add_construct")) { Text(stringResource(R.string.add_construct)) }
        if (model.nodes.size < 8 && model.availablePosition() == null) Text(stringResource(R.string.sketch_no_space), style = MaterialTheme.typography.bodySmall)
        Row(Modifier.horizontalScroll(rememberScrollState()).testTag("sketch_history_actions"), horizontalArrangement = Arrangement.spacedBy(8.dp)) {
            OutlinedButton(onClick = {
                val previous = model
                if (undo.isNotEmpty() && save(undo.last())) {
                    undo.removeAt(undo.lastIndex); redo.add(previous); selected = null; moveIndex = null; moveBlocked = false
                }
            }, enabled = !locked && undo.isNotEmpty()) { Text(stringResource(R.string.undo)) }
            OutlinedButton(onClick = {
                val previous = model
                if (redo.isNotEmpty() && save(redo.last())) {
                    redo.removeAt(redo.lastIndex); undo.add(previous); selected = null; moveIndex = null; moveBlocked = false
                }
            }, enabled = !locked && redo.isNotEmpty()) { Text(stringResource(R.string.redo)) }
            OutlinedButton(onClick = { apply(model.autoLayout()); moveBlocked = false }, enabled = !locked && model.autoLayout() != model,
                modifier = Modifier.testTag("sketch_auto_layout")) { Text(stringResource(R.string.sketch_auto_layout)) }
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
                    FilterChip(selected = selected == index, enabled = !locked, modifier = Modifier.testTag("sketch_node_$index"), onClick = {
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
        if (model.nodes.isNotEmpty()) {
            Text(stringResource(R.string.sketch_path_color_key), style = MaterialTheme.typography.bodySmall)
            Text(stringResource(R.string.sketch_move_help), style = MaterialTheme.typography.bodySmall)
        }
        if (moveBlocked) Text(stringResource(R.string.sketch_move_blocked), color = MaterialTheme.colorScheme.error, modifier = Modifier.testTag("sketch_move_blocked"))
        if (model.nodes.isNotEmpty()) {
            Text(stringResource(R.string.sketch_zoom, (zoom * 100).roundToInt()), modifier = Modifier.testTag("sketch_zoom_value"), style = MaterialTheme.typography.bodySmall)
            val zoomLabel = stringResource(R.string.sketch_zoom_label)
            Slider(value = zoom, onValueChange = { zoom = it }, valueRange = 1f..2f,
                modifier = Modifier.semantics { contentDescription = zoomLabel }.testTag("sketch_zoom"))
            TextButton(onClick = { zoom = 1f }, enabled = zoom != 1f, modifier = Modifier.testTag("sketch_zoom_reset")) { Text(stringResource(R.string.sketch_zoom_reset)) }
        }
        BoxWithConstraints(Modifier.fillMaxWidth()) {
            val canvasWidth = maxWidth * zoom
            Row(Modifier.fillMaxWidth().horizontalScroll(rememberScrollState())) {
                Canvas(Modifier.width(canvasWidth).height(240.dp * zoom).semantics { contentDescription = description }
                    .testTag("sketch_diagram")
                    .pointerInput(model, locked) {
                        detectDragGesturesAfterLongPress(
                            onDragStart = { touch ->
                                if (!locked && size.width > 0 && size.height > 0) {
                                    val radius = minOf(size.width / 14f, size.height / 7f)
                                    dragIndex = model.positions.indices.firstOrNull { index ->
                                        val point = model.positions[index]
                                        val dx = touch.x - point.x * size.width
                                        val dy = touch.y - point.y * size.height
                                        dx * dx + dy * dy <= radius * radius
                                    }
                                    dragPreview = dragIndex?.let { model.positions[it] }
                                    if (dragIndex != null) haptic.performHapticFeedback(HapticFeedbackType.LongPress)
                                }
                            },
                            onDrag = { change, delta ->
                                val point = dragPreview
                                if (dragIndex != null && point != null && size.width > 0 && size.height > 0) {
                                    change.consume()
                                    dragPreview = SketchPoint((point.x + delta.x / size.width).coerceIn(0.1f, 0.9f),
                                        (point.y + delta.y / size.height).coerceIn(0.15f, 0.85f))
                                }
                            },
                            onDragEnd = {
                                val index = dragIndex
                                val point = dragPreview
                                dragIndex = null; dragPreview = null
                                if (index != null && point != null && point != model.positions[index]) {
                                    fun snap(value: Float) = (value * 20f).roundToInt() / 20f
                                    move(index, SketchPoint(snap(point.x).coerceIn(0.1f, 0.9f), snap(point.y).coerceIn(0.15f, 0.85f)))
                                }
                            },
                            onDragCancel = { dragIndex = null; dragPreview = null },
                        )
                    }) {
                    fun position(index: Int): Offset {
                        val point = if (dragIndex == index) dragPreview ?: model.positions[index] else model.positions[index]
                        return Offset(size.width * point.x, size.height * point.y)
                    }
                    val radius = minOf(size.width / 14f, size.height / 7f)
                    sketchGridPoints.forEach { point ->
                        drawCircle(gridColor, radius = 1.dp.toPx(), center = Offset(point.x * size.width, point.y * size.height))
                    }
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
                        val hasIncoming = index in incoming
                        drawCircle(if (hasIncoming) incomingColor else primary, radius, center)
                        drawContext.canvas.nativeCanvas.drawText((index + 1).toString(), center.x, center.y + 5.dp.toPx(), Paint().apply {
                            color = (if (hasIncoming) onIncoming else onPrimary).toArgb(); textAlign = Paint.Align.CENTER; textSize = 16.dp.toPx(); isAntiAlias = true
                        })
                    }
                }
            }
        }
        model.nodes.forEachIndexed { index, label ->
            Column(Modifier.fillMaxWidth()) {
                Text("${index + 1}. $label")
                Text(stringResource(if (index in incoming) R.string.sketch_has_incoming else R.string.sketch_no_incoming),
                    modifier = Modifier.testTag("sketch_path_status_$index"), style = MaterialTheme.typography.bodySmall)
                Row(Modifier.horizontalScroll(rememberScrollState()).testTag("construct_actions_$index")) {
                    TextButton(onClick = { renameIndex = index; renameInput = label }, enabled = !locked,
                        modifier = Modifier.testTag("rename_construct_$index")) { Text(stringResource(R.string.rename_construct)) }
                    TextButton(onClick = { removeIndex = index }, enabled = !locked, modifier = Modifier.testTag("remove_construct_$index")) {
                        Text(stringResource(R.string.remove_construct, "${index + 1}. $label"))
                    }
                    TextButton(onClick = { moveIndex = if (moveIndex == index) null else index; moveBlocked = false }, enabled = !locked,
                        modifier = Modifier.testTag("move_construct_$index")) { Text(stringResource(R.string.sketch_move_construct, "${index + 1}. $label")) }
                }
                if (moveIndex == index) {
                    val point = model.positions[index]
                    Text(stringResource(R.string.sketch_position, (point.x * 100).roundToInt(), (point.y * 100).roundToInt()), style = MaterialTheme.typography.bodySmall)
                    Row(Modifier.horizontalScroll(rememberScrollState()).testTag("sketch_move_actions_$index"), horizontalArrangement = Arrangement.spacedBy(4.dp)) {
                        listOf(Triple(R.string.sketch_left, -0.05f, 0f), Triple(R.string.sketch_right, 0.05f, 0f),
                            Triple(R.string.sketch_up, 0f, -0.05f), Triple(R.string.sketch_down, 0f, 0.05f)).forEachIndexed { direction, (labelId, dx, dy) ->
                            val directionLabel = stringResource(labelId)
                            val moveDescription = stringResource(R.string.sketch_move_direction, "${index + 1}. $label", directionLabel)
                            OutlinedButton(onClick = { move(index, SketchPoint(point.x + dx, point.y + dy)) }, enabled = !locked,
                                modifier = Modifier.semantics { contentDescription = moveDescription }.testTag("sketch_move_${index}_$direction")) { Text(directionLabel) }
                        }
                    }
                }
            }
        }
        model.paths.forEach { (from, to) ->
            val source = "${from + 1}. ${model.nodes[from]}"
            val destination = "${to + 1}. ${model.nodes[to]}"
            Column(Modifier.fillMaxWidth()) {
                Text("$source → $destination")
                TextButton(onClick = { apply(model.removePath(from, to)) }, enabled = !locked) {
                    Text(stringResource(R.string.remove_path, source, destination))
                }
            }
        }
    }
}
