package id.statforge.app

import android.net.Uri
import androidx.activity.compose.rememberLauncherForActivityResult
import androidx.activity.compose.PredictiveBackHandler
import androidx.activity.result.contract.ActivityResultContracts
import androidx.compose.foundation.Canvas
import androidx.compose.foundation.ExperimentalFoundationApi
import androidx.compose.foundation.background
import androidx.compose.foundation.clickable
import androidx.compose.foundation.horizontalScroll
import androidx.compose.foundation.selection.selectable
import androidx.compose.foundation.layout.*
import androidx.compose.foundation.lazy.LazyColumn
import androidx.compose.foundation.lazy.items
import androidx.compose.foundation.lazy.itemsIndexed
import androidx.compose.foundation.lazy.rememberLazyListState
import androidx.compose.foundation.rememberScrollState
import androidx.compose.foundation.text.KeyboardOptions
import androidx.compose.foundation.text.KeyboardActions
import androidx.compose.foundation.text.selection.SelectionContainer
import androidx.compose.foundation.verticalScroll
import androidx.compose.material3.*
import androidx.compose.runtime.*
import androidx.compose.runtime.saveable.rememberSaveable
import androidx.compose.runtime.saveable.rememberSaveableStateHolder
import androidx.compose.ui.Modifier
import androidx.compose.ui.geometry.Offset
import androidx.compose.ui.geometry.CornerRadius
import androidx.compose.ui.geometry.Size
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.graphics.StrokeCap
import androidx.compose.ui.graphics.drawscope.Stroke
import androidx.compose.ui.platform.testTag
import androidx.compose.ui.res.stringResource
import androidx.compose.ui.semantics.Role
import androidx.compose.ui.semantics.clearAndSetSemantics
import androidx.compose.ui.semantics.contentDescription
import androidx.compose.ui.semantics.LiveRegionMode
import androidx.compose.ui.semantics.liveRegion
import androidx.compose.ui.semantics.semantics
import androidx.compose.ui.text.input.KeyboardType
import androidx.compose.ui.text.input.ImeAction
import androidx.compose.ui.text.style.TextOverflow
import androidx.compose.ui.platform.LocalContext
import androidx.compose.ui.platform.LocalHapticFeedback
import androidx.compose.ui.hapticfeedback.HapticFeedbackType
import androidx.compose.ui.platform.LocalConfiguration
import androidx.compose.ui.platform.LocalDensity
import androidx.compose.ui.platform.LocalFocusManager
import androidx.compose.ui.platform.LocalUriHandler
import androidx.compose.ui.unit.Dp
import androidx.compose.ui.unit.dp
import id.statforge.engine.api.*
import id.statforge.canvas.ModelSketch
import id.statforge.datastudio.ColumnInspector
import id.statforge.output.ResultChart
import id.statforge.output.splitGroupDisplay
import id.statforge.output.hasSplitGroupMetadata
import id.statforge.output.canExportChartSvg
import id.statforge.output.canExportChartPng
import kotlinx.coroutines.Dispatchers
import kotlinx.coroutines.launch
import kotlinx.coroutines.withContext
import kotlinx.serialization.json.JsonArray
import kotlinx.serialization.json.JsonNull
import kotlinx.serialization.json.JsonObject
import kotlinx.serialization.json.JsonPrimitive
import kotlinx.serialization.json.booleanOrNull
import kotlinx.serialization.json.intOrNull

@OptIn(ExperimentalMaterial3ExpressiveApi::class)
@Composable
fun StatForgeScreen(state: WorkspaceState, controller: WorkspaceController, indonesian: Boolean,
                    pureBlack: Boolean = false, onPureBlackChange: ((Boolean) -> Unit)? = null) {
    val haptic = LocalHapticFeedback.current
    // Dialogs and sheets register their own back handlers in their own windows.
    // A completed gesture from a non-Data workspace returns to Data; cancelling
    // the gesture does not navigate. Preserve workspace-local saveable state.
    val backWorkspace = state.workspace
    PredictiveBackHandler(enabled = state.connection == Connection.Ready && backWorkspace != Workspace.Data) { progress ->
        progress.collect { /* No preview animation yet. */ }
        if (controller.state.value.connection == Connection.Ready && controller.state.value.workspace == backWorkspace) {
            controller.navigate(Workspace.Data)
        }
    }
    var acknowledgedRuns by remember(controller) { mutableLongStateOf(state.completedRuns) }
    LaunchedEffect(state.completedRuns) {
        if (state.completedRuns != acknowledgedRuns) {
            acknowledgedRuns = state.completedRuns
            haptic.performHapticFeedback(HapticFeedbackType.LongPress)
        }
    }
    var appearanceOpen by rememberSaveable { mutableStateOf(false) }
    if (appearanceOpen && onPureBlackChange != null) {
        AlertDialog(
            onDismissRequest = { appearanceOpen = false },
            title = { Text(stringResource(R.string.appearance_title)) },
            text = {
                val switchLabel = stringResource(R.string.appearance_pure_black)
                Column(Modifier.heightIn(max = 200.dp).verticalScroll(rememberScrollState())) {
                    Row(Modifier.fillMaxWidth(), horizontalArrangement = Arrangement.SpaceBetween, verticalAlignment = androidx.compose.ui.Alignment.CenterVertically) {
                        Text(switchLabel, Modifier.weight(1f))
                        Switch(checked = pureBlack, onCheckedChange = onPureBlackChange,
                            modifier = Modifier.semantics { contentDescription = switchLabel }.testTag("appearance_pure_black"))
                    }
                    Text(stringResource(R.string.appearance_pure_black_help), style = MaterialTheme.typography.bodySmall)
                }
            },
            confirmButton = { TextButton(onClick = { appearanceOpen = false }) { Text(stringResource(R.string.dismiss)) } },
        )
    }
    val workspaceStateHolder = rememberSaveableStateHolder()
    BoxWithConstraints(Modifier.fillMaxSize()) {
        val windowSizeClass = appWindowSizeClass(maxWidth)
        val wide = windowSizeClass != AppWindowSizeClass.Compact
        Scaffold(
            topBar = {
                Row(Modifier.fillMaxWidth().statusBarsPadding().padding(start = 20.dp, end = 8.dp, top = 4.dp, bottom = 4.dp),
                    verticalAlignment = androidx.compose.ui.Alignment.CenterVertically) {
                    Text(stringResource(R.string.app_name), modifier = Modifier.weight(1f), style = MaterialTheme.typography.headlineSmall)
                    if (onPureBlackChange != null) TextButton(onClick = { appearanceOpen = true }, modifier = Modifier.testTag("appearance_settings")) {
                        Text(stringResource(R.string.appearance_title))
                    }
                }
            },
            bottomBar = {
                if (!wide && state.connection == Connection.Ready) {
                    WorkspacePillNavigation(state.workspace, controller::navigate)
                }
            },
        ) { padding ->
            Row(Modifier.fillMaxSize().padding(padding)) {
                if (wide && state.connection == Connection.Ready) {
                    NavigationRail(modifier = Modifier.testTag("navigation_rail")) {
                        Workspace.entries.forEach { destination ->
                            NavigationRailItem(
                                selected = state.workspace == destination,
                                modifier = Modifier.testTag("workspace_${destination.name}"),
                                onClick = { controller.navigate(destination) },
                                icon = { WorkspaceIcon(destination) },
                                label = { Text(stringResource(destination.label())) },
                            )
                        }
                    }
                }
                Column(Modifier.weight(1f).fillMaxHeight().padding(horizontal = 16.dp)) {
                    if (state.busy && state.connection != Connection.Loading) {
                        if (state.progress == null) LinearProgressIndicator(Modifier.fillMaxWidth())
                        else {
                            LinearProgressIndicator(progress = { state.progress / 100f }, modifier = Modifier.fillMaxWidth())
                        }
                        if (state.jobActive) TextButton(onClick = controller::cancelRun, modifier = Modifier.testTag("cancel_run")) { Text(stringResource(R.string.cancel)) }
                    }
                    state.notice?.let { message ->
                        Row(Modifier.fillMaxWidth(), horizontalArrangement = Arrangement.SpaceBetween) {
                            Text(message, Modifier.weight(1f).heightIn(max = 120.dp).verticalScroll(rememberScrollState())
                                .semantics { liveRegion = LiveRegionMode.Polite }.testTag("notice_content"))
                            TextButton(onClick = controller::dismissError) { Text(stringResource(R.string.dismiss)) }
                        }
                    }
                    state.error?.let { message ->
                        Row(Modifier.fillMaxWidth(), horizontalArrangement = Arrangement.SpaceBetween) {
                            Column(Modifier.weight(1f).heightIn(max = 120.dp).verticalScroll(rememberScrollState())
                                .semantics { liveRegion = LiveRegionMode.Polite }.testTag("error_content")) {
                                Text(message, color = MaterialTheme.colorScheme.error)
                                if (state.errorActions.isNotEmpty()) Text(stringResource(R.string.suggested_actions), style = MaterialTheme.typography.labelMedium)
                                state.errorActions.forEach { label -> Text("• $label", style = MaterialTheme.typography.bodySmall) }
                            }
                            TextButton(onClick = controller::dismissError, modifier = Modifier.testTag("dismiss_error")) { Text(stringResource(R.string.dismiss)) }
                        }
                    }
                    when (state.connection) {
                        Connection.Loading -> Row(
                            verticalAlignment = androidx.compose.ui.Alignment.CenterVertically,
                            horizontalArrangement = Arrangement.spacedBy(12.dp),
                        ) {
                            Box(Modifier.size(48.dp).testTag("engine_loading_indicator")) {
                                LoadingIndicator(Modifier.fillMaxSize().clearAndSetSemantics { })
                            }
                            Text(stringResource(R.string.loading))
                        }
                        Connection.Missing -> Column {
                            Text(stringResource(R.string.engine_missing), Modifier.testTag("engine_missing"))
                            OutlinedButton(onClick = controller::start, enabled = !state.busy, modifier = Modifier.testTag("retry_engine")) { Text(stringResource(R.string.retry_engine)) }
                        }
                        Connection.Failed -> Column {
                            Text(stringResource(R.string.engine_failed))
                            OutlinedButton(onClick = controller::start, enabled = !state.busy, modifier = Modifier.testTag("retry_engine")) { Text(stringResource(R.string.retry_engine)) }
                        }
                        Connection.Ready -> workspaceStateHolder.SaveableStateProvider(state.workspace.name) {
                            when (state.workspace) {
                                Workspace.Data -> DataScreen(state, controller, indonesian, splitPane = windowSizeClass == AppWindowSizeClass.Expanded)
                                Workspace.Analyze -> AnalyzeScreen(state, controller, indonesian)
                                Workspace.Canvas -> ModelSketch()
                                Workspace.Output -> OutputScreen(state, controller, indonesian)
                            }
                        }
                    }
                }
            }
        }
    }
}

private enum class AppWindowSizeClass { Compact, Medium, Expanded }

/** Classify live available width so desktop-style resize updates layout without stale configuration reads. */
private fun appWindowSizeClass(width: Dp): AppWindowSizeClass = when {
    width < 600.dp -> AppWindowSizeClass.Compact
    width < 840.dp -> AppWindowSizeClass.Medium
    else -> AppWindowSizeClass.Expanded
}

/** Compact phone navigation rendered as a floating pill; items expose selected tab semantics and >=48dp targets. */
@Composable
private fun WorkspacePillNavigation(selectedWorkspace: Workspace, onNavigate: (Workspace) -> Unit) {
    Surface(
        modifier = Modifier.fillMaxWidth().navigationBarsPadding().padding(horizontal = 12.dp, vertical = 8.dp)
            .testTag("navigation_bar"),
        shape = MaterialTheme.shapes.extraLarge,
        color = MaterialTheme.colorScheme.surfaceContainer,
        tonalElevation = 3.dp,
    ) {
        Row(
            modifier = Modifier.fillMaxWidth().heightIn(min = 64.dp).padding(4.dp),
            horizontalArrangement = Arrangement.spacedBy(2.dp),
            verticalAlignment = androidx.compose.ui.Alignment.CenterVertically,
        ) {
            Workspace.entries.forEach { destination ->
                val selected = selectedWorkspace == destination
                Column(
                    modifier = Modifier.weight(1f).heightIn(min = 48.dp)
                        .background(
                            color = if (selected) MaterialTheme.colorScheme.secondaryContainer else Color.Transparent,
                            shape = MaterialTheme.shapes.extraLarge,
                        )
                        .selectable(selected = selected, role = Role.Tab, onClick = { onNavigate(destination) })
                        .testTag("workspace_${destination.name}").padding(horizontal = 2.dp, vertical = 4.dp),
                    horizontalAlignment = androidx.compose.ui.Alignment.CenterHorizontally,
                    verticalArrangement = Arrangement.Center,
                ) {
                    val contentColor = if (selected) MaterialTheme.colorScheme.onSecondaryContainer else MaterialTheme.colorScheme.onSurfaceVariant
                    androidx.compose.runtime.CompositionLocalProvider(LocalContentColor provides contentColor) {
                        WorkspaceIcon(destination)
                        Text(
                            text = stringResource(destination.label()),
                            style = MaterialTheme.typography.labelSmall,
                            maxLines = 1,
                            overflow = TextOverflow.Ellipsis,
                        )
                    }
                }
            }
        }
    }
}

/** Decorative, independently drawn line icons; the navigation label supplies semantics. */
@Composable
private fun WorkspaceIcon(workspace: Workspace) {
    val color = LocalContentColor.current
    Canvas(Modifier.size(24.dp).clearAndSetSemantics { }) {
        val unit = size.minDimension
        val stroke = 1.8.dp.toPx()
        fun pt(x: Float, y: Float) = Offset(unit * x, unit * y)
        fun line(x1: Float, y1: Float, x2: Float, y2: Float) =
            drawLine(color, pt(x1, y1), pt(x2, y2), strokeWidth = stroke, cap = StrokeCap.Round)
        when (workspace) {
            Workspace.Data -> {
                drawRoundRect(color, pt(.12f, .16f), Size(unit * .76f, unit * .68f), CornerRadius(unit * .08f), style = Stroke(stroke))
                line(.12f, .38f, .88f, .38f); line(.12f, .61f, .88f, .61f)
                line(.38f, .16f, .38f, .84f); line(.64f, .16f, .64f, .84f)
            }
            Workspace.Analyze -> {
                line(.15f, .82f, .88f, .82f); line(.15f, .82f, .15f, .18f)
                line(.28f, .68f, .46f, .48f); line(.46f, .48f, .62f, .58f); line(.62f, .58f, .84f, .28f)
                listOf(pt(.28f, .68f), pt(.46f, .48f), pt(.62f, .58f), pt(.84f, .28f)).forEach { drawCircle(color, unit * .045f, it) }
            }
            Workspace.Canvas -> {
                line(.28f, .33f, .69f, .26f); line(.28f, .37f, .58f, .72f); line(.70f, .31f, .62f, .68f)
                drawCircle(color, unit * .12f, pt(.23f, .34f), style = Stroke(stroke))
                drawCircle(color, unit * .12f, pt(.74f, .25f), style = Stroke(stroke))
                drawCircle(color, unit * .12f, pt(.60f, .77f), style = Stroke(stroke))
            }
            Workspace.Output -> {
                drawRoundRect(color, pt(.20f, .10f), Size(unit * .60f, unit * .80f), CornerRadius(unit * .06f), style = Stroke(stroke))
                line(.33f, .31f, .67f, .31f); line(.33f, .48f, .67f, .48f); line(.33f, .65f, .57f, .65f)
            }
        }
    }
}

private fun Workspace.label(): Int = when (this) {
    Workspace.Data -> R.string.data
    Workspace.Analyze -> R.string.analyze
    Workspace.Canvas -> R.string.canvas
    Workspace.Output -> R.string.output
}

private data class DataCellDetail(val datasetId: String, val revision: Long, val column: String, val dtype: String,
    val row: Long, val value: String, val missing: CellMissing, val unsupported: Boolean)
private data class PendingCellEdit(val detail: DataCellDetail, val input: String, val missing: Boolean)
private data class MeasureChange(val datasetId: String, val revision: Long, val column: String, val measure: String)
private data class ColumnRename(val datasetId: String, val revision: Long, val oldName: String, val newName: String)
private data class ColumnDrop(val datasetId: String, val revision: Long, val column: String)
private data class RecodeTarget(val dataset: DatasetInfo, val column: DatasetColumn)
private data class RecodeChange(val datasetId: String, val revision: Long, val source: String, val sourceType: String, val output: String,
    val targetType: String, val rules: List<RecodeRuleInput>, val otherwise: String)
private data class DummyTarget(val dataset: DatasetInfo, val column: String)
private data class DummyChange(val datasetId: String, val revision: Long, val column: String, val prefix: String,
    val dropFirst: Boolean, val includeMissing: Boolean)
private data class ComputeChange(val datasetId: String, val revision: Long, val name: String, val expression: String)
private data class FilterTarget(val dataset: DatasetInfo, val column: DatasetColumn)
private data class FilterChange(val datasetId: String, val revision: Long, val column: DatasetColumn?, val comparison: String, val input: String,
    val secondComparison: String? = null, val secondInput: String = "", val logic: String = "and", val secondColumn: DatasetColumn? = null)
private data class SplitChange(val datasetId: String, val revision: Long, val names: List<String>)
private data class WeightChange(val datasetId: String, val revision: Long, val column: String?)
private data class RowSort(val datasetId: String, val revision: Long, val column: String, val direction: String)
private data class MissingCodeAddition(val datasetId: String, val revision: Long, val column: String, val input: String)
private data class MissingCodeRemoval(val datasetId: String, val revision: Long, val column: String, val index: Int)
private data class ValueLabelAddition(val datasetId: String, val revision: Long, val column: String, val code: String, val label: String)
private data class ValueLabelChange(val datasetId: String, val revision: Long, val column: String, val code: String, val label: String?)

@OptIn(ExperimentalFoundationApi::class, ExperimentalMaterial3ExpressiveApi::class)
@Composable
private fun DataScreen(state: WorkspaceState, controller: WorkspaceController, indonesian: Boolean, splitPane: Boolean) {
    val dataset = state.dataset
    var showInspectorSheet by remember(dataset?.datasetId) { mutableStateOf(false) }
    val context = LocalContext.current
    var cellDetail by remember(dataset?.datasetId, dataset?.revision) { mutableStateOf<DataCellDetail?>(null) }
    var editDetail by remember(dataset?.datasetId, dataset?.revision) { mutableStateOf<DataCellDetail?>(null) }
    var pendingCellEdit by remember { mutableStateOf<PendingCellEdit?>(null) }
    var recodeSetup by remember { mutableStateOf<RecodeTarget?>(null) }
    var pendingRecode by remember { mutableStateOf<RecodeChange?>(null) }
    recodeSetup?.let { target ->
        RecodeColumnDialog(target.dataset, target.column, state.busy, onDismiss = { recodeSetup = null },
            onReview = { output, type, rules, otherwise ->
                recodeSetup = null
                pendingRecode = RecodeChange(target.dataset.datasetId, target.dataset.revision, target.column.name, target.column.dtype, output, type, rules, otherwise)
            })
    }
    pendingRecode?.let { change ->
        AlertDialog(onDismissRequest = { pendingRecode = null }, title = { Text(stringResource(R.string.recode_review_title)) },
            text = { Column(Modifier.heightIn(max = 240.dp).verticalScroll(rememberScrollState())) {
                Text(stringResource(R.string.recode_review_info, change.source, change.output, change.targetType))
                change.rules.forEachIndexed { index, rule ->
                    val from = parseRecodeValue(change.sourceType, rule.from)?.toString()
                        ?: stringResource(R.string.recode_unknown_value)
                    val to = if (rule.toMissing) "null" else parseRecodeValue(change.targetType, rule.to)?.toString()
                        ?: stringResource(R.string.recode_unknown_value)
                    Text(stringResource(R.string.recode_review_rule, index + 1, from, to))
                }
                Text(stringResource(if (change.otherwise == "keep") R.string.recode_review_keep else R.string.recode_review_missing))
                Text(stringResource(R.string.recode_review_help), style = MaterialTheme.typography.bodySmall)
            } },
            confirmButton = { TextButton(onClick = { pendingRecode = null; controller.recodeColumn(change.datasetId, change.revision,
                change.source, change.output, change.targetType, change.rules, change.otherwise) }, enabled = !state.busy,
                modifier = Modifier.testTag("confirm_recode")) { Text(stringResource(R.string.weight_apply)) } },
            dismissButton = { TextButton(onClick = { pendingRecode = null }, modifier = Modifier.testTag("cancel_recode")) { Text(stringResource(R.string.cancel)) } })
    }
    var dummySetup by remember { mutableStateOf<DummyTarget?>(null) }
    var pendingDummy by remember { mutableStateOf<DummyChange?>(null) }
    dummySetup?.let { target ->
        DummyColumnsDialog(target.dataset, target.column, state.busy, onDismiss = { dummySetup = null },
            onReview = { prefix, dropFirst, includeMissing ->
                dummySetup = null
                pendingDummy = DummyChange(target.dataset.datasetId, target.dataset.revision, target.column, prefix, dropFirst, includeMissing)
            })
    }
    pendingDummy?.let { change ->
        AlertDialog(onDismissRequest = { pendingDummy = null }, title = { Text(stringResource(R.string.dummy_review_title)) },
            text = { Column(Modifier.heightIn(max = 240.dp).verticalScroll(rememberScrollState())) {
                Text(stringResource(R.string.dummy_review_source, change.column, change.prefix))
                Text(stringResource(if (change.dropFirst) R.string.dummy_review_drop else R.string.dummy_review_keep))
                Text(stringResource(if (change.includeMissing) R.string.dummy_review_missing else R.string.dummy_review_no_missing))
                Text(stringResource(R.string.dummy_review_help), style = MaterialTheme.typography.bodySmall)
            } },
            confirmButton = { TextButton(onClick = { pendingDummy = null; controller.makeDummyColumns(change.datasetId, change.revision,
                change.column, change.prefix, change.dropFirst, change.includeMissing) }, enabled = !state.busy,
                modifier = Modifier.testTag("confirm_dummy")) { Text(stringResource(R.string.weight_apply)) } },
            dismissButton = { TextButton(onClick = { pendingDummy = null }, modifier = Modifier.testTag("cancel_dummy")) { Text(stringResource(R.string.cancel)) } })
    }
    var computeSetup by remember { mutableStateOf<DatasetInfo?>(null) }
    var pendingCompute by remember { mutableStateOf<ComputeChange?>(null) }
    computeSetup?.let { snapshot ->
        ComputeColumnDialog(snapshot, state.busy, onDismiss = { computeSetup = null }, onReview = { name, expression ->
            computeSetup = null
            pendingCompute = ComputeChange(snapshot.datasetId, snapshot.revision, name, expression)
        })
    }
    pendingCompute?.let { change ->
        AlertDialog(onDismissRequest = { pendingCompute = null }, title = { Text(stringResource(R.string.compute_review_title)) },
            text = { Column(Modifier.heightIn(max = 240.dp).verticalScroll(rememberScrollState())) {
                Text(stringResource(R.string.compute_review_name, change.name))
                SelectionContainer { Text(change.expression, Modifier.testTag("compute_review_expression")) }
                Text(stringResource(R.string.compute_review_help), style = MaterialTheme.typography.bodySmall)
            } },
            confirmButton = { TextButton(onClick = { pendingCompute = null; controller.computeColumn(change.datasetId, change.revision, change.name, change.expression) },
                enabled = !state.busy, modifier = Modifier.testTag("confirm_compute")) { Text(stringResource(R.string.weight_apply)) } },
            dismissButton = { TextButton(onClick = { pendingCompute = null }, modifier = Modifier.testTag("cancel_compute")) { Text(stringResource(R.string.cancel)) } })
    }
    var filterSetup by remember { mutableStateOf<FilterTarget?>(null) }
    var pendingFilter by remember { mutableStateOf<FilterChange?>(null) }
    filterSetup?.let { target ->
        CaseFilterDialog(target.column, target.dataset.filterActive, state.busy, onDismiss = { filterSetup = null }, onReview = { comparison, input, secondColumn, secondComparison, secondInput, logic ->
            filterSetup = null
            pendingFilter = FilterChange(target.dataset.datasetId, target.dataset.revision, target.column, comparison, input, secondComparison, secondInput, logic, secondColumn)
        }, dataset = target.dataset)
    }
    pendingFilter?.let { change ->
        AlertDialog(onDismissRequest = { pendingFilter = null }, title = { Text(stringResource(R.string.filter_confirmation_title)) },
            text = { Column(Modifier.heightIn(max = 240.dp).verticalScroll(rememberScrollState())) {
                val column = change.column
                if (column == null) Text(stringResource(R.string.filter_confirm_clear))
                else {
                    Text(stringResource(R.string.filter_confirm_set, column.name, stringResource(filterOperatorLabel(change.comparison))))
                    val operation = caseFilterOperation(column, change.comparison, change.input) as? JsonObject
                    operation?.get("value")?.let { Text(it.toString()) }
                    change.secondComparison?.let { second ->
                        val secondColumn = requireNotNull(change.secondColumn)
                        Text(stringResource(if (change.logic == "and") R.string.filter_logic_and else R.string.filter_logic_or))
                        Text(stringResource(R.string.filter_confirm_set, secondColumn.name, stringResource(filterOperatorLabel(second))))
                        (caseFilterOperation(secondColumn, second, change.secondInput) as? JsonObject)?.get("value")?.let { Text(it.toString()) }
                    }
                }
                Text(stringResource(R.string.filter_confirmation_help), style = MaterialTheme.typography.bodySmall)
            } },
            confirmButton = { TextButton(onClick = {
                pendingFilter = null
                val column = change.column
                val second = change.secondComparison
                if (column != null && second != null) controller.setCaseFilterGroup(change.datasetId, change.revision, change.logic,
                    listOf(CaseFilterCondition(column.name, change.comparison, change.input), CaseFilterCondition(requireNotNull(change.secondColumn).name, second, change.secondInput)))
                else controller.setCaseFilter(change.datasetId, change.revision, column?.name, change.comparison, change.input)
            }, enabled = !state.busy,
                modifier = Modifier.testTag("confirm_filter")) { Text(stringResource(R.string.weight_apply)) } },
            dismissButton = { TextButton(onClick = { pendingFilter = null }, modifier = Modifier.testTag("cancel_filter")) { Text(stringResource(R.string.cancel)) } })
    }
    var splitSetup by remember { mutableStateOf<DatasetInfo?>(null) }
    var pendingSplit by remember { mutableStateOf<SplitChange?>(null) }
    splitSetup?.let { snapshot ->
        SplitGroupDialog(snapshot, state.busy, onDismiss = { splitSetup = null }, onReview = { names ->
            splitSetup = null
            pendingSplit = SplitChange(snapshot.datasetId, snapshot.revision, names.toList())
        })
    }
    pendingSplit?.let { change ->
        AlertDialog(onDismissRequest = { pendingSplit = null }, title = { Text(stringResource(R.string.split_confirmation_title)) },
            text = { Column(Modifier.heightIn(max = 240.dp).verticalScroll(rememberScrollState())) {
                Text(stringResource(if (change.names.isEmpty()) R.string.split_confirm_clear else R.string.split_confirm_set))
                change.names.forEachIndexed { index, name -> Text("${index + 1}. $name") }
                Text(stringResource(R.string.split_confirmation_help), style = MaterialTheme.typography.bodySmall)
            } },
            confirmButton = { TextButton(onClick = { pendingSplit = null; controller.setSplit(change.datasetId, change.revision, change.names) },
                enabled = !state.busy, modifier = Modifier.testTag("confirm_split")) { Text(stringResource(R.string.weight_apply)) } },
            dismissButton = { TextButton(onClick = { pendingSplit = null }, modifier = Modifier.testTag("cancel_split")) { Text(stringResource(R.string.cancel)) } })
    }
    var pendingWeight by remember { mutableStateOf<WeightChange?>(null) }
    pendingWeight?.let { change ->
        AlertDialog(onDismissRequest = { pendingWeight = null },
            title = { Text(stringResource(R.string.weight_confirmation_title)) },
            text = { Column(Modifier.verticalScroll(rememberScrollState())) {
                Text(if (change.column == null) stringResource(R.string.weight_clear_confirmation)
                    else stringResource(R.string.weight_set_confirmation, change.column))
                Text(stringResource(R.string.weight_explanation), style = MaterialTheme.typography.bodySmall)
            } },
            confirmButton = { TextButton(onClick = { pendingWeight = null; controller.setWeight(change.datasetId, change.revision, change.column) },
                enabled = !state.busy, modifier = Modifier.testTag("confirm_weight")) { Text(stringResource(R.string.weight_apply)) } },
            dismissButton = { TextButton(onClick = { pendingWeight = null }, modifier = Modifier.testTag("cancel_weight")) { Text(stringResource(R.string.cancel)) } })
    }
    pendingCellEdit?.let { change ->
        AlertDialog(
            onDismissRequest = { pendingCellEdit = null },
            title = { Text(stringResource(R.string.confirm_cell_edit_title)) },
            text = { Text(stringResource(R.string.confirm_cell_edit_description, change.detail.column, change.detail.row)) },
            confirmButton = { TextButton(onClick = {
                pendingCellEdit = null
                controller.editCell(change.detail.datasetId, change.detail.revision, change.detail.column,
                    change.detail.row - 1, change.input, change.missing)
            }, enabled = !state.busy, modifier = Modifier.testTag("confirm_cell_edit")) { Text(stringResource(R.string.save_cell)) } },
            dismissButton = { TextButton(onClick = { pendingCellEdit = null }, modifier = Modifier.testTag("cancel_cell_edit")) { Text(stringResource(R.string.cancel)) } },
        )
    }
    editDetail?.let { detail ->
        var input by remember(detail) { mutableStateOf(if (detail.missing == CellMissing.SYSTEM || detail.missing == CellMissing.SYSTEM_AND_USER) "" else detail.value) }
        var missing by remember(detail) { mutableStateOf(detail.missing == CellMissing.SYSTEM || detail.missing == CellMissing.SYSTEM_AND_USER) }
        val parsed = remember(detail.dtype, input, missing) { parseCellEdit(detail.dtype, input, missing) }
        AlertDialog(
            onDismissRequest = { editDetail = null },
            title = { Text(stringResource(R.string.edit_cell_title, detail.column, detail.row)) },
            text = {
                Column(Modifier.verticalScroll(rememberScrollState()), verticalArrangement = Arrangement.spacedBy(8.dp)) {
                    Row(horizontalArrangement = Arrangement.spacedBy(8.dp)) {
                        val label = stringResource(R.string.set_system_missing)
                        Switch(checked = missing, onCheckedChange = { missing = it }, modifier = Modifier.semantics { contentDescription = label })
                        Text(label, Modifier.padding(top = 12.dp))
                    }
                    if (!missing) {
                        if (detail.dtype == "bool") {
                            Row(horizontalArrangement = Arrangement.spacedBy(8.dp)) {
                                listOf("true", "false").forEach { choice ->
                                    FilterChip(selected = input == choice, onClick = { input = choice }, label = { Text(choice) })
                                }
                            }
                        } else {
                            OutlinedTextField(value = input, onValueChange = { if (it.length <= 4096) input = it },
                                label = { Text(stringResource(R.string.cell_new_value)) }, isError = parsed == null,
                                modifier = Modifier.fillMaxWidth().testTag("cell_edit_input"))
                        }
                        if (detail.dtype == "f64") Text(stringResource(R.string.cell_float_note), style = MaterialTheme.typography.bodySmall)
                        if (parsed == null) Text(stringResource(R.string.cell_invalid_value), color = MaterialTheme.colorScheme.error)
                    }
                }
            },
            confirmButton = { TextButton(onClick = { editDetail = null; pendingCellEdit = PendingCellEdit(detail, input, missing) },
                enabled = parsed != null && !state.busy, modifier = Modifier.testTag("review_cell_edit")) { Text(stringResource(R.string.review_cell_edit)) } },
            dismissButton = { TextButton(onClick = { editDetail = null }) { Text(stringResource(R.string.cancel)) } },
        )
    }
    var showSamples by rememberSaveable { mutableStateOf(false) }
    var sampleMenuOpen by rememberSaveable { mutableStateOf(false) }
    var pendingSample by rememberSaveable { mutableStateOf<String?>(null) }
    var pendingMeasure by remember { mutableStateOf<MeasureChange?>(null) }
    var pendingRename by remember { mutableStateOf<ColumnRename?>(null) }
    var pendingDrop by remember { mutableStateOf<ColumnDrop?>(null) }
    var pendingSort by remember { mutableStateOf<RowSort?>(null) }
    var pendingMissingCode by remember { mutableStateOf<MissingCodeAddition?>(null) }
    var pendingMissingRemoval by remember { mutableStateOf<MissingCodeRemoval?>(null) }
    pendingMissingRemoval?.let { change ->
        AlertDialog(
            onDismissRequest = { pendingMissingRemoval = null },
            title = { Text(stringResource(R.string.confirm_missing_removal_title)) },
            text = { Text(stringResource(R.string.confirm_missing_removal_description, change.index + 1, change.column)) },
            confirmButton = { TextButton(onClick = {
                pendingMissingRemoval = null
                controller.removeMissingCode(change.datasetId, change.revision, change.column, change.index)
            }, enabled = !state.busy, modifier = Modifier.testTag("confirm_missing_removal")) { Text(stringResource(R.string.confirm_missing_removal_action)) } },
            dismissButton = { TextButton(onClick = { pendingMissingRemoval = null }, modifier = Modifier.testTag("cancel_missing_removal")) { Text(stringResource(R.string.cancel)) } },
        )
    }
    var pendingValueLabel by remember { mutableStateOf<ValueLabelAddition?>(null) }
    var pendingLabelChange by remember { mutableStateOf<ValueLabelChange?>(null) }
    pendingLabelChange?.let { change ->
        val removing = change.label == null
        AlertDialog(
            onDismissRequest = { pendingLabelChange = null },
            title = { Text(stringResource(if (removing) R.string.confirm_label_remove_title else R.string.confirm_label_change_title)) },
            text = { Text(stringResource(if (removing) R.string.confirm_label_remove_description else R.string.confirm_label_change_description, change.code, change.column)) },
            confirmButton = { TextButton(onClick = {
                pendingLabelChange = null
                controller.updateValueLabel(change.datasetId, change.revision, change.column, change.code, change.label)
            }, enabled = !state.busy, modifier = Modifier.testTag("confirm_label_change")) {
                Text(stringResource(if (removing) R.string.confirm_label_remove_action else R.string.confirm_label_change_action))
            } },
            dismissButton = { TextButton(onClick = { pendingLabelChange = null }, modifier = Modifier.testTag("cancel_label_change")) { Text(stringResource(R.string.cancel)) } },
        )
    }
    pendingValueLabel?.let { change ->
        AlertDialog(
            onDismissRequest = { pendingValueLabel = null },
            title = { Text(stringResource(R.string.confirm_value_label_title)) },
            text = { Text(stringResource(R.string.confirm_value_label_description, change.column)) },
            confirmButton = { TextButton(onClick = {
                pendingValueLabel = null
                controller.addValueLabel(change.datasetId, change.revision, change.column, change.code, change.label)
            }, enabled = !state.busy, modifier = Modifier.testTag("confirm_value_label")) { Text(stringResource(R.string.confirm_value_label_action)) } },
            dismissButton = { TextButton(onClick = { pendingValueLabel = null }, modifier = Modifier.testTag("cancel_value_label")) { Text(stringResource(R.string.cancel)) } },
        )
    }
    pendingMissingCode?.let { change ->
        AlertDialog(
            onDismissRequest = { pendingMissingCode = null },
            title = { Text(stringResource(R.string.confirm_missing_code_title)) },
            text = { Text(stringResource(R.string.confirm_missing_code_description, change.column)) },
            confirmButton = { TextButton(onClick = {
                pendingMissingCode = null
                controller.addMissingCode(change.datasetId, change.revision, change.column, change.input)
            }, enabled = !state.busy, modifier = Modifier.testTag("confirm_missing_code")) { Text(stringResource(R.string.confirm_missing_code_action)) } },
            dismissButton = { TextButton(onClick = { pendingMissingCode = null }, modifier = Modifier.testTag("cancel_missing_code")) { Text(stringResource(R.string.cancel)) } },
        )
    }
    pendingSort?.let { change ->
        val direction = stringResource(if (change.direction == "asc") R.string.sort_ascending else R.string.sort_descending)
        AlertDialog(
            onDismissRequest = { pendingSort = null },
            title = { Text(stringResource(R.string.confirm_sort_title)) },
            text = { Text(stringResource(R.string.confirm_sort_description, change.column, direction)) },
            confirmButton = { TextButton(onClick = {
                pendingSort = null
                controller.sortRows(change.datasetId, change.revision, change.column, change.direction)
            }, enabled = !state.busy, modifier = Modifier.testTag("confirm_sort")) { Text(stringResource(R.string.confirm_sort_action)) } },
            dismissButton = { TextButton(onClick = { pendingSort = null }, modifier = Modifier.testTag("cancel_sort")) { Text(stringResource(R.string.cancel)) } },
        )
    }
    pendingDrop?.let { change ->
        AlertDialog(
            onDismissRequest = { pendingDrop = null },
            title = { Text(stringResource(R.string.confirm_drop_title)) },
            text = { Text(stringResource(R.string.confirm_drop_description, change.column)) },
            confirmButton = { TextButton(onClick = {
                pendingDrop = null
                controller.dropColumn(change.datasetId, change.revision, change.column)
            }, enabled = !state.busy, modifier = Modifier.testTag("confirm_drop_column")) { Text(stringResource(R.string.confirm_drop_action)) } },
            dismissButton = { TextButton(onClick = { pendingDrop = null }, modifier = Modifier.testTag("cancel_drop_column")) { Text(stringResource(R.string.cancel)) } },
        )
    }
    pendingRename?.let { change ->
        AlertDialog(
            onDismissRequest = { pendingRename = null },
            title = { Text(stringResource(R.string.confirm_rename_title)) },
            text = { Text(stringResource(R.string.confirm_rename_description, change.oldName, change.newName)) },
            confirmButton = { TextButton(onClick = {
                pendingRename = null
                controller.renameColumn(change.datasetId, change.revision, change.oldName, change.newName)
            }, enabled = !state.busy, modifier = Modifier.testTag("confirm_rename")) { Text(stringResource(R.string.confirm_rename_action)) } },
            dismissButton = { TextButton(onClick = { pendingRename = null }, modifier = Modifier.testTag("cancel_rename")) { Text(stringResource(R.string.cancel)) } },
        )
    }
    pendingMeasure?.let { change ->
        val measureLabel = stringResource(when (change.measure) {
            "nominal" -> R.string.measure_nominal
            "ordinal" -> R.string.measure_ordinal
            else -> R.string.measure_scale
        })
        AlertDialog(
            onDismissRequest = { pendingMeasure = null },
            title = { Text(stringResource(R.string.confirm_measure_title)) },
            text = { Text(stringResource(R.string.confirm_measure_description, change.column, measureLabel)) },
            confirmButton = { TextButton(onClick = {
                pendingMeasure = null
                controller.changeMeasure(change.datasetId, change.revision, change.column, change.measure)
            }, enabled = !state.busy, modifier = Modifier.testTag("confirm_measure")) { Text(stringResource(R.string.confirm_measure_action)) } },
            dismissButton = { TextButton(onClick = { pendingMeasure = null }, modifier = Modifier.testTag("cancel_measure")) { Text(stringResource(R.string.cancel)) } },
        )
    }
    val candidate = state.samples.firstOrNull { it.id == pendingSample }
    if (candidate != null && dataset != null) {
        AlertDialog(
            onDismissRequest = { pendingSample = null },
            title = { Text(stringResource(R.string.switch_sample_title)) },
            text = { Text(stringResource(R.string.switch_sample_description, if (indonesian) candidate.titleId else candidate.titleEn)) },
            confirmButton = { TextButton(onClick = { pendingSample = null; showSamples = false; controller.loadSample(candidate.id) }, enabled = !state.busy,
                modifier = Modifier.testTag("confirm_switch_sample")) { Text(stringResource(R.string.switch_sample_confirm)) } },
            dismissButton = { TextButton(onClick = { pendingSample = null }) { Text(stringResource(R.string.cancel)) } },
        )
    }
    cellDetail?.let { detail ->
        AlertDialog(
            onDismissRequest = { cellDetail = null },
            title = { Text(stringResource(R.string.cell_detail_title, detail.column, detail.row)) },
            text = {
                Column(Modifier.verticalScroll(rememberScrollState()), verticalArrangement = Arrangement.spacedBy(8.dp)) {
                    val status = if (detail.unsupported && detail.missing == CellMissing.USER) R.string.cell_unsupported_user_missing
                    else if (detail.unsupported) R.string.cell_unsupported else when (detail.missing) {
                        CellMissing.NONE -> R.string.cell_regular
                        CellMissing.SYSTEM -> R.string.cell_system_missing
                        CellMissing.USER -> R.string.cell_user_missing
                        CellMissing.SYSTEM_AND_USER -> R.string.cell_both_missing
                    }
                    Text(stringResource(status), style = MaterialTheme.typography.labelMedium)
                    val preview = remember(detail.value) { cellPreview(detail.value) }
                    SelectionContainer { Text(preview.text, Modifier.testTag("cell_detail_value")) }
                    if (preview.truncated) Text(stringResource(R.string.cell_value_truncated), color = MaterialTheme.colorScheme.error)
                    if (dataset?.filterActive == true) Text(stringResource(R.string.cell_edit_filtered), style = MaterialTheme.typography.bodySmall)
                    else if (detail.dtype !in setOf("str", "bool", "i64", "f64") || detail.unsupported) Text(stringResource(R.string.cell_edit_unsupported), style = MaterialTheme.typography.bodySmall)
                }
            },
            confirmButton = {
                Row {
                    if (!detail.unsupported && dataset?.filterActive == false && detail.dtype in setOf("str", "bool", "i64", "f64") && !cellPreview(detail.value).truncated) {
                        TextButton(onClick = { cellDetail = null; editDetail = detail }, enabled = !state.busy,
                            modifier = Modifier.testTag("edit_cell")) { Text(stringResource(R.string.edit_cell)) }
                    }
                    TextButton(onClick = { cellDetail = null }, modifier = Modifier.testTag("cell_detail_close")) { Text(stringResource(R.string.dismiss)) }
                }
            },
        )
    }
    var importDatasetId by rememberSaveable { mutableStateOf<String?>(null) }
    var importRevision by rememberSaveable { mutableStateOf<Long?>(null) }
    val openLauncher = rememberLauncherForActivityResult(ActivityResultContracts.OpenDocument()) { uri ->
        val id = importDatasetId
        val revision = importRevision
        importDatasetId = null
        importRevision = null
        if (uri != null) controller.openDocument(context.contentResolver, uri, context.cacheDir, id, revision)
    }
    val startImport = {
        importDatasetId = dataset?.datasetId
        importRevision = dataset?.revision
        openLauncher.launch(arrayOf("*/*"))
    }
    var confirmImport by rememberSaveable { mutableStateOf(false) }
    if (confirmImport && dataset != null) {
        AlertDialog(
            onDismissRequest = { confirmImport = false },
            title = { Text(stringResource(R.string.replace_dataset_title)) },
            text = { Text(stringResource(R.string.replace_dataset_description)) },
            confirmButton = { TextButton(onClick = { confirmImport = false; startImport() },
                enabled = !state.busy, modifier = Modifier.testTag("confirm_import")) { Text(stringResource(R.string.import_data)) } },
            dismissButton = { TextButton(onClick = { confirmImport = false }, modifier = Modifier.testTag("cancel_import")) { Text(stringResource(R.string.cancel)) } },
        )
    }
    var exportDatasetId by rememberSaveable { mutableStateOf<String?>(null) }
    var exportRevision by rememberSaveable { mutableStateOf<Long?>(null) }
    val exportLauncher = rememberLauncherForActivityResult(ActivityResultContracts.CreateDocument("text/csv")) { uri ->
        val id = exportDatasetId
        val revision = exportRevision
        exportDatasetId = null
        exportRevision = null
        if (uri != null) controller.exportCsv(context.contentResolver, uri, context.cacheDir, id, revision)
    }
    var confirmDatasetCsv by rememberSaveable { mutableStateOf(false) }
    if (confirmDatasetCsv) AlertDialog(
        onDismissRequest = { confirmDatasetCsv = false; exportDatasetId = null; exportRevision = null },
        title = { Text(stringResource(R.string.csv_export_title)) },
        text = { Text(stringResource(R.string.csv_export_confirmation)) },
        confirmButton = { TextButton(onClick = {
            confirmDatasetCsv = false
            if (datasetSnapshotMatches(controller.state.value.dataset, exportDatasetId, exportRevision)) exportLauncher.launch("statforge.csv")
            else { exportDatasetId = null; exportRevision = null; controller.reportStaleDatasetExport() }
        }, enabled = !state.busy, modifier = Modifier.testTag("confirm_dataset_csv")) { Text(stringResource(R.string.csv_export_continue)) } },
        dismissButton = { TextButton(onClick = { confirmDatasetCsv = false; exportDatasetId = null; exportRevision = null },
            modifier = Modifier.testTag("cancel_dataset_csv")) { Text(stringResource(R.string.cancel)) } },
    )
    val horizontal = rememberScrollState()
    if (!splitPane || showInspectorSheet) state.inspectedColumn?.let { inspected ->
        ColumnInspector(inspected.column, inspected.profile, onDismiss = {
            showInspectorSheet = false
            controller.closeInspector()
        },
            onChangeMeasure = { measure ->
                dataset?.let { pendingMeasure = MeasureChange(it.datasetId, it.revision, inspected.column.name, measure) }
            }, busy = state.busy, existingNames = dataset?.columns?.map { it.name }.orEmpty(),
            onRename = { newName ->
                dataset?.let { pendingRename = ColumnRename(it.datasetId, it.revision, inspected.column.name, newName) }
            }, onDrop = {
                dataset?.let { pendingDrop = ColumnDrop(it.datasetId, it.revision, inspected.column.name) }
            }, canDrop = (dataset?.columns?.size ?: 0) > 1, onSort = { direction ->
                dataset?.let { pendingSort = RowSort(it.datasetId, it.revision, inspected.column.name, direction) }
            }, canSort = dataset?.filterActive == false, onRecode = {
                dataset?.let { recodeSetup = RecodeTarget(it, inspected.column) }
            }, onMakeDummies = {
                dataset?.let { dummySetup = DummyTarget(it, inspected.column.name) }
            }, onSetFilter = {
                dataset?.let { filterSetup = FilterTarget(it, inspected.column) }
            }, onSetWeight = {
                dataset?.let { pendingWeight = WeightChange(it.datasetId, it.revision, inspected.column.name) }
            }, onAddMissingCode = { input ->
                dataset?.let { pendingMissingCode = MissingCodeAddition(it.datasetId, it.revision, inspected.column.name, input) }
            }, onRemoveMissingCode = { index ->
                dataset?.let { pendingMissingRemoval = MissingCodeRemoval(it.datasetId, it.revision, inspected.column.name, index) }
            }, onAddValueLabel = { code, label ->
                dataset?.let { pendingValueLabel = ValueLabelAddition(it.datasetId, it.revision, inspected.column.name, code, label) }
            }, onUpdateValueLabel = { code, label ->
                dataset?.let { pendingLabelChange = ValueLabelChange(it.datasetId, it.revision, inspected.column.name, code, label) }
            })
    }
    val listState = rememberLazyListState()
    val density = LocalDensity.current
    var requestedRow by remember(dataset?.datasetId, dataset?.revision) { mutableStateOf<Long?>(null) }
    LaunchedEffect(requestedRow, state.rows, state.busy) {
        val target = requestedRow ?: return@LaunchedEffect
        if (state.busy) return@LaunchedEffect
        val rows = state.rows
        if (rows != null && target >= rows.offset && target - rows.offset < rows.rowCount) {
            // Rows are followed by one footer item; wait for the new lazy layout
            // before calculating the target index from its actual item count.
            withFrameNanos { }
            val rowIndex = listState.layoutInfo.totalItemsCount - 1 - rows.rowCount + (target - rows.offset).toInt()
            val headerSize = listState.layoutInfo.visibleItemsInfo.firstOrNull { it.key == "dataset_headers" }?.size
                ?: with(density) { 48.dp.roundToPx() }
            if (rowIndex >= 0) listState.scrollToItem(rowIndex, scrollOffset = -headerSize)
        }
        requestedRow = null
    }
    Row(Modifier.fillMaxSize().testTag(if (splitPane) "data_split_pane" else "data_workspace")) {
        Box(Modifier.weight(if (splitPane) 0.64f else 1f).fillMaxHeight()) {
            LazyColumn(state = listState, modifier = Modifier.fillMaxSize().testTag("data_list"),
                verticalArrangement = Arrangement.spacedBy(12.dp), contentPadding = PaddingValues(vertical = 16.dp)) {
        item { Text(stringResource(R.string.data), style = MaterialTheme.typography.headlineSmall) }
        item { Text(stringResource(R.string.dataset_import_limit), style = MaterialTheme.typography.bodySmall) }
        item {
            Row(Modifier.horizontalScroll(rememberScrollState()), horizontalArrangement = Arrangement.spacedBy(8.dp)) {
                if (state.samples.isEmpty()) {
                    OutlinedButton(onClick = { if (dataset == null) startImport() else confirmImport = true },
                        enabled = !state.busy, modifier = Modifier.testTag("import_data")) { Text(stringResource(R.string.import_data)) }
                } else {
                    SplitButtonLayout(
                        modifier = Modifier.testTag("import_sample_split_button"),
                        leadingButton = {
                            SplitButtonDefaults.LeadingButton(
                                onClick = { if (dataset == null) startImport() else confirmImport = true },
                                enabled = !state.busy,
                                modifier = Modifier.testTag("import_data"),
                            ) { Text(stringResource(R.string.import_data)) }
                        },
                        trailingButton = {
                            Box {
                                val menuLabel = stringResource(R.string.quick_sample_menu)
                                SplitButtonDefaults.TrailingButton(
                                    onClick = { sampleMenuOpen = true },
                                    enabled = !state.busy,
                                    modifier = Modifier.sizeIn(minWidth = 48.dp, minHeight = 48.dp)
                                        .semantics { contentDescription = menuLabel }.testTag("sample_menu_toggle"),
                                ) { Text("⌄", style = MaterialTheme.typography.titleLarge) }
                                DropdownMenu(expanded = sampleMenuOpen, onDismissRequest = { sampleMenuOpen = false }) {
                                    state.samples.forEach { sample ->
                                        DropdownMenuItem(
                                            text = { Text(if (indonesian) sample.titleId else sample.titleEn) },
                                            enabled = !state.busy,
                                            modifier = Modifier.testTag("quick_sample_${sample.id}"),
                                            onClick = {
                                                sampleMenuOpen = false
                                                if (dataset == null) controller.loadSample(sample.id) else pendingSample = sample.id
                                            },
                                        )
                                    }
                                }
                            }
                        },
                    )
                }
                if (dataset != null) OutlinedButton(onClick = {
                    exportDatasetId = dataset.datasetId
                    exportRevision = dataset.revision
                    confirmDatasetCsv = true
                }, enabled = !state.busy, modifier = Modifier.testTag("export_dataset_csv")) { Text(stringResource(R.string.export_csv)) }
            }
        }
        if (dataset != null && state.samples.isNotEmpty()) item {
            TextButton(onClick = { showSamples = !showSamples }, enabled = !state.busy, modifier = Modifier.testTag("toggle_samples")) {
                Text(stringResource(if (showSamples) R.string.hide_samples else R.string.show_samples))
            }
        }
        if (dataset == null || showSamples) {
            item { Text(stringResource(R.string.sample_hint)) }
            items(state.samples, key = { it.id }) { sample ->
                OutlinedButton(onClick = { if (dataset == null) controller.loadSample(sample.id) else pendingSample = sample.id }, enabled = !state.busy, modifier = Modifier.fillMaxWidth().testTag("sample_${sample.id}")) {
                    Text(if (indonesian) sample.titleId else sample.titleEn)
                }
            }
            if (state.samples.isEmpty()) item { Text(stringResource(R.string.no_samples)) }
        }
        if (dataset != null) {
            item {
                Text(dataset.name, style = MaterialTheme.typography.titleLarge)
                Text(stringResource(R.string.dataset_size, dataset.rowCount, dataset.columnCount))
                DatasetScopeNotice(dataset)
                Row(Modifier.horizontalScroll(rememberScrollState()), horizontalArrangement = Arrangement.spacedBy(8.dp)) {
                    OutlinedButton(onClick = controller::undo, enabled = !state.busy && dataset.canUndo) { Text(stringResource(R.string.undo)) }
                    OutlinedButton(onClick = controller::redo, enabled = !state.busy && dataset.canRedo) { Text(stringResource(R.string.redo)) }
                    OutlinedButton(onClick = { computeSetup = dataset }, enabled = !state.busy,
                        modifier = Modifier.testTag("compute_column")) { Text(stringResource(R.string.compute_title)) }
                    if (dataset.filterActive) OutlinedButton(onClick = {
                        pendingFilter = FilterChange(dataset.datasetId, dataset.revision, null, "", "")
                    }, enabled = !state.busy, modifier = Modifier.testTag("clear_filter")) { Text(stringResource(R.string.filter_clear)) }
                    OutlinedButton(onClick = { splitSetup = dataset }, enabled = !state.busy,
                        modifier = Modifier.testTag("configure_split")) { Text(stringResource(R.string.split_configure)) }
                    if (dataset.splitColumns.isNotEmpty()) OutlinedButton(onClick = {
                        pendingSplit = SplitChange(dataset.datasetId, dataset.revision, emptyList())
                    }, enabled = !state.busy, modifier = Modifier.testTag("clear_split")) { Text(stringResource(R.string.split_clear)) }
                    if (dataset.weightColumn != null && dataset.weightColumn !is JsonNull)
                        OutlinedButton(onClick = { pendingWeight = WeightChange(dataset.datasetId, dataset.revision, null) },
                            enabled = !state.busy, modifier = Modifier.testTag("clear_weight")) { Text(stringResource(R.string.weight_clear)) }
                }
            }
            val sample = state.samples.firstOrNull { it.id == state.sampleId }
            val recommendations = recommendedSampleMethods(sample, state.methods)
            if (recommendations.isNotEmpty()) {
                item { Text(stringResource(R.string.sample_recommended), style = MaterialTheme.typography.titleMedium) }
                items(recommendations, key = { "recommendation_${it.id}" }) { method ->
                    OutlinedButton(onClick = { controller.chooseSampleMethod(method) }, enabled = !state.busy,
                        modifier = Modifier.fillMaxWidth().testTag("sample_method_${method.id}")) {
                        val title = if (indonesian) method.titleId else method.titleEn
                        val template = sampleTemplateForm(sample, method, dataset)
                        Text(if (template != null) stringResource(R.string.sample_template_action, title) else title)
                    }
                }
            }
            if (dataset.columns.size > COLUMN_WINDOW_SIZE) item {
                Row(Modifier.horizontalScroll(rememberScrollState()), horizontalArrangement = Arrangement.spacedBy(8.dp)) {
                    OutlinedButton(onClick = { controller.showColumns(state.columnOffset - COLUMN_WINDOW_SIZE) },
                        enabled = !state.busy && state.columnOffset > 0) { Text(stringResource(R.string.previous_columns)) }
                    Text(stringResource(R.string.column_range, state.columnOffset + 1,
                        minOf(state.columnOffset + COLUMN_WINDOW_SIZE, dataset.columns.size), dataset.columns.size), Modifier.padding(top = 12.dp))
                    OutlinedButton(onClick = { controller.showColumns(state.columnOffset + COLUMN_WINDOW_SIZE) },
                        enabled = !state.busy && state.columnOffset + COLUMN_WINDOW_SIZE < dataset.columns.size) { Text(stringResource(R.string.next_columns)) }
                }
            }
            stickyHeader(key = "dataset_headers") {
                Row(Modifier.fillMaxWidth().background(MaterialTheme.colorScheme.surface).testTag("data_grid_header")) {
                    Text("#", Modifier.width(64.dp), style = MaterialTheme.typography.labelLarge)
                    Row(Modifier.weight(1f).horizontalScroll(horizontal)) {
                        val headers = state.rows?.columns?.map { it.index to it.name } ?: columnWindow(dataset.columns, state.columnOffset).map { it.index to it.name }
                        headers.forEach { (index, name) ->
                            TextButton(onClick = { controller.inspectColumn(index) }, enabled = !state.busy, modifier = Modifier.width(140.dp).testTag("column_header_$index")) {
                                Text(name, style = MaterialTheme.typography.labelLarge, maxLines = 1, overflow = TextOverflow.Ellipsis)
                            }
                        }
                    }
                }
            }
            val rows = state.rows
            if (dataset.rowCount > 0) item {
                var rowInput by rememberSaveable(dataset.datasetId) { mutableStateOf("") }
                val target = rowInput.toLongOrNull()
                Row(horizontalArrangement = Arrangement.spacedBy(8.dp)) {
                    OutlinedTextField(value = rowInput, onValueChange = { if (it.length <= 19) rowInput = it },
                        label = { Text(stringResource(R.string.row_number)) }, modifier = Modifier.weight(1f).testTag("jump_row_input"),
                        singleLine = true, enabled = !state.busy, keyboardOptions = KeyboardOptions(keyboardType = KeyboardType.Number),
                        isError = rowInput.isNotEmpty() && (target == null || target !in 1..dataset.rowCount))
                    OutlinedButton(onClick = { target?.let { requestedRow = it - 1; controller.showPage(it - 1) } },
                        enabled = !state.busy && target != null && target in 1..dataset.rowCount,
                        modifier = Modifier.testTag("jump_row_go")) { Text(stringResource(R.string.go_to_row)) }
                }
                if (rows == null) TextButton(onClick = { controller.showPage(0) }, enabled = !state.busy) { Text(stringResource(R.string.retry_rows)) }
            }
            if (rows != null) {
                if (rows.columns.any { column -> column.userMissingFlags.any { it } || column.values.any { it is JsonNull } }) item {
                    Text(stringResource(R.string.user_missing_legend), style = MaterialTheme.typography.bodySmall)
                }
                items(rows.rowCount) { index ->
                    Row(Modifier.fillMaxWidth()) {
                        Text((rows.offset + index + 1).toString(), Modifier.width(64.dp).testTag("data_row_id_${rows.offset + index}"),
                            style = MaterialTheme.typography.bodyMedium.copy(fontFeatureSettings = "tnum"))
                        Row(Modifier.weight(1f).horizontalScroll(horizontal).testTag("data_row_values_${rows.offset + index}")) {
                            rows.columns.forEach { column ->
                                val value = column.values.getOrNull(index)
                                val missing = cellMissing(value, column.userMissingFlags.getOrNull(index) == true)
                                val unsupported = value != null && value !is JsonPrimitive
                                val raw = if (unsupported) stringResource(R.string.cell_unsupported) else cellText(value)
                                val description = when (missing) {
                                    CellMissing.NONE -> stringResource(R.string.data_cell, column.name, rows.offset + index + 1, raw)
                                    CellMissing.SYSTEM -> stringResource(R.string.system_missing_cell, column.name, rows.offset + index + 1)
                                    CellMissing.USER -> stringResource(R.string.user_missing_cell, column.name, rows.offset + index + 1, raw)
                                    CellMissing.SYSTEM_AND_USER -> stringResource(R.string.both_missing_cell, column.name, rows.offset + index + 1)
                                }
                                val display = if (missing == CellMissing.USER || missing == CellMissing.SYSTEM_AND_USER) "$raw †" else raw
                                val actionLabel = stringResource(R.string.open_cell_detail)
                                Text(display, Modifier.width(140.dp).heightIn(min = 48.dp)
                                    .clickable(onClickLabel = actionLabel) { cellDetail = DataCellDetail(dataset.datasetId, dataset.revision, column.name,
                                        dataset.columns.firstOrNull { it.index == column.index }?.dtype.orEmpty(), rows.offset + index + 1, raw, missing, unsupported) }
                                    .semantics { contentDescription = description }.testTag("data_cell_${column.index}_${rows.offset + index}"),
                                    style = MaterialTheme.typography.bodyMedium.copy(fontFeatureSettings = "tnum"), maxLines = 1, overflow = TextOverflow.Ellipsis)
                            }
                        }
                    }
                }
                item {
                    Row(Modifier.horizontalScroll(rememberScrollState()), horizontalArrangement = Arrangement.spacedBy(8.dp)) {
                        if (rows.offset > 0) OutlinedButton(onClick = { controller.showPage((rows.offset - 1).coerceAtLeast(0)) }, enabled = !state.busy) { Text(stringResource(R.string.previous)) }
                        if (rows.offset + rows.rowCount < dataset.rowCount) OutlinedButton(onClick = { controller.showPage(rows.offset + rows.rowCount) }, enabled = !state.busy) { Text(stringResource(R.string.next)) }
                    }
                }
            }
            }
            }
        }
        if (splitPane) {
            VerticalDivider(Modifier.fillMaxHeight())
            ColumnDetailPane(state, Modifier.weight(0.36f), onOpenInspector = { showInspectorSheet = true })
        }
    }
}

@Composable
private fun ColumnDetailPane(state: WorkspaceState, modifier: Modifier = Modifier, onOpenInspector: () -> Unit) {
    val inspected = state.inspectedColumn
    Column(modifier.fillMaxHeight().verticalScroll(rememberScrollState()).padding(20.dp)
        .testTag("column_inspector_side_pane"), verticalArrangement = Arrangement.spacedBy(12.dp)) {
        Text(stringResource(R.string.column_detail_title), style = MaterialTheme.typography.titleLarge)
        if (inspected == null) {
            Text(stringResource(R.string.column_detail_empty), style = MaterialTheme.typography.bodyMedium)
        } else {
            Text(inspected.column.label?.takeIf { it.isNotBlank() } ?: inspected.column.name,
                style = MaterialTheme.typography.headlineSmall)
            Text("${inspected.column.name} · ${inspected.column.dtype} · ${inspected.column.measure}",
                style = MaterialTheme.typography.bodyMedium)
            inspected.profile.missingCount?.let {
                Text(stringResource(id.statforge.feature.data.studio.R.string.missing_count, it))
            }
            inspected.profile.uniqueCount?.let {
                Text(stringResource(id.statforge.feature.data.studio.R.string.unique_count, it))
            }
            if (inspected.profile.stats.isNotEmpty()) {
                Text(stringResource(id.statforge.feature.data.studio.R.string.statistics), style = MaterialTheme.typography.titleMedium)
                inspected.profile.stats.forEach { (name, value) -> Text("$name: $value") }
            }
            if (inspected.profile.unsupportedStats || inspected.profile.unsupportedSparkline) {
                Text(stringResource(R.string.column_detail_partial), style = MaterialTheme.typography.bodySmall,
                    color = MaterialTheme.colorScheme.error)
            }
            OutlinedButton(onClick = onOpenInspector, enabled = !state.busy,
                modifier = Modifier.fillMaxWidth().testTag("open_column_inspector")) {
                Text(stringResource(R.string.column_detail_actions))
            }
        }
    }
}

@Composable
private fun AnalyzeScreen(state: WorkspaceState, controller: WorkspaceController, indonesian: Boolean) {
    var console by rememberSaveable { mutableStateOf(false) }
    val tabState = rememberSaveableStateHolder()
    Column(Modifier.fillMaxSize()) {
        Row(Modifier.horizontalScroll(rememberScrollState()), horizontalArrangement = Arrangement.spacedBy(8.dp)) {
            FilterChip(selected = !console, onClick = { console = false }, label = { Text(stringResource(R.string.procedures)) })
            FilterChip(selected = console, onClick = { console = true }, label = { Text(stringResource(R.string.script_console)) }, modifier = Modifier.testTag("open_script_console"))
        }
        tabState.SaveableStateProvider(if (console) "console" else "procedures") {
            if (console) ScriptConsole(state, controller) else ProcedureScreen(state, controller, indonesian)
        }
    }
}

private data class VariableRestoreTarget(val datasetId: String, val revision: Long, val serialized: String)

@OptIn(ExperimentalFoundationApi::class, ExperimentalMaterial3ExpressiveApi::class)
@Composable
private fun ProcedureScreen(state: WorkspaceState, controller: WorkspaceController, indonesian: Boolean) {
    val haptic = LocalHapticFeedback.current
    val context = LocalContext.current
    val variablePrefs = remember(context) { context.getSharedPreferences("statforge_variable_draft", android.content.Context.MODE_PRIVATE) }
    fun readVariableDraft() = runCatching { variablePrefs.getString("latest", null) }.getOrElse { "!unreadable!" }
    var savedVariables by remember(variablePrefs) { mutableStateOf(readVariableDraft()) }
    DisposableEffect(variablePrefs) {
        val listener = android.content.SharedPreferences.OnSharedPreferenceChangeListener { _, key ->
            if (key == "latest" || key == null) savedVariables = readVariableDraft()
        }
        variablePrefs.registerOnSharedPreferenceChangeListener(listener)
        // Close the gap between the initial read and listener registration.
        savedVariables = readVariableDraft()
        onDispose { variablePrefs.unregisterOnSharedPreferenceChangeListener(listener) }
    }
    var variableSaveFailed by remember { mutableStateOf(false) }
    var pendingVariableRestore by remember { mutableStateOf<VariableRestoreTarget?>(null) }
    var variableRestoreFailed by remember { mutableStateOf(false) }
    var discardVariableTarget by remember { mutableStateOf<String?>(null) }
    var query by rememberSaveable { mutableStateOf("") }
    var expert by rememberSaveable { mutableStateOf(false) }
    val dataset = state.dataset
    val form = state.form
    if (dataset == null) {
        Text(stringResource(R.string.select_data_first), Modifier.padding(vertical = 24.dp))
    } else if (form == null) {
        Column(Modifier.fillMaxSize()) {
            OutlinedTextField(value = query, onValueChange = { if (it.length <= 256) query = it }, label = { Text(stringResource(R.string.search)) },
                supportingText = { Text(stringResource(R.string.method_search_hint)) },
                modifier = Modifier.fillMaxWidth().testTag("method_search"), singleLine = true)
            val groups = remember(state.methods, query) { filterMethodCatalog(state.methods, query) }
            LazyColumn(contentPadding = PaddingValues(vertical = 12.dp)) {
                groups.forEach { group ->
                    stickyHeader {
                        Text("${group.tier} / ${group.family}", Modifier.fillMaxWidth().background(MaterialTheme.colorScheme.surface).padding(vertical = 6.dp),
                            style = MaterialTheme.typography.labelLarge)
                    }
                    items(group.methods, key = { it.id }) { method ->
                        Column(Modifier.fillMaxWidth().padding(vertical = 4.dp)) {
                            TextButton(onClick = { controller.chooseMethod(method) }, enabled = !state.busy && isMethodSelectable(method), modifier = Modifier.testTag("method_${method.id}")) {
                                val availability = when {
                                    method.status != "implemented" -> " · ${stringResource(R.string.coming_soon)}"
                                    method.profilesSupported.isEmpty() -> " · ${stringResource(R.string.method_no_profile)}"
                                    else -> ""
                                }
                                Text((if (indonesian) method.titleId else method.titleEn) + availability)
                            }
                            val description = if (indonesian) method.descriptionId else method.descriptionEn
                            if (description.isNotBlank()) Text(description, style = MaterialTheme.typography.bodySmall)
                        }
                    }
                }
                if (groups.isEmpty()) item { Text(stringResource(R.string.no_methods)) }
            }
        }
    } else {
        Column(Modifier.fillMaxSize().verticalScroll(rememberScrollState()), verticalArrangement = Arrangement.spacedBy(8.dp)) {
            Text(if (indonesian) form.method.titleId else form.method.titleEn, style = MaterialTheme.typography.titleLarge)
            DatasetScopeNotice(dataset)
            val description = if (indonesian) form.method.descriptionId else form.method.descriptionEn
            if (description.isNotBlank()) Text(description, style = MaterialTheme.typography.bodyMedium)
            TextButton(onClick = { controller.clearMethod() }, enabled = !state.busy) { Text(stringResource(R.string.change_method)) }
            Text(stringResource(R.string.profile))
            ButtonGroup(
                overflowIndicator = { menuState -> ButtonGroupDefaults.OverflowIndicator(menuState = menuState) },
                modifier = Modifier.testTag("profile_group"),
            ) {
                form.method.profilesSupported.forEach { profile ->
                    toggleableItem(
                        checked = profile == form.profile,
                        label = profile,
                        onCheckedChange = { checked ->
                            if (checked && profile != form.profile) {
                                controller.selectProfile(profile)
                                haptic.performHapticFeedback(HapticFeedbackType.TextHandleMove)
                            }
                        },
                        enabled = !state.busy,
                    )
                }
            }
            val savedDraft = remember(savedVariables) { savedVariables?.let(::decodeVariableDraft) }
            val canRestoreVariables = remember(savedDraft, form) {
                savedDraft != null && form.roles.values.none { it.isNotEmpty() } && restoreVariableDraft(savedDraft, form) != null
            }
            pendingVariableRestore?.let { target ->
                AlertDialog(
                    onDismissRequest = { pendingVariableRestore = null },
                    title = { Text(stringResource(R.string.variable_draft_restore_title)) },
                    text = { Text(stringResource(R.string.variable_draft_restore_explanation)) },
                    confirmButton = { TextButton(onClick = {
                        pendingVariableRestore = null
                        val draft = if (readVariableDraft() == target.serialized) decodeVariableDraft(target.serialized) else null
                        variableRestoreFailed = draft == null || !controller.restoreVariableSelection(draft, target.datasetId, target.revision)
                    }, modifier = Modifier.testTag("confirm_variable_restore")) { Text(stringResource(R.string.variable_draft_restore)) } },
                    dismissButton = { TextButton(onClick = { pendingVariableRestore = null }) { Text(stringResource(R.string.cancel)) } },
                )
            }
            discardVariableTarget?.let { target ->
                AlertDialog(
                    onDismissRequest = { discardVariableTarget = null },
                    title = { Text(stringResource(R.string.variable_draft_discard_title)) },
                    text = { Text(stringResource(R.string.variable_draft_discard_explanation)) },
                    confirmButton = { TextButton(onClick = {
                        discardVariableTarget = null
                        val removed = readVariableDraft() == target && runCatching { variablePrefs.edit().remove("latest").apply(); true }.getOrDefault(false)
                        if (removed) { savedVariables = null; variableSaveFailed = false } else { savedVariables = readVariableDraft(); variableSaveFailed = true }
                    }, modifier = Modifier.testTag("confirm_discard_variable_draft")) { Text(stringResource(R.string.variable_draft_discard)) } },
                    dismissButton = { TextButton(onClick = { discardVariableTarget = null }) { Text(stringResource(R.string.cancel)) } },
                )
            }
            if (savedVariables != null && savedDraft == null) {
                Text(stringResource(R.string.variable_draft_unreadable), color = MaterialTheme.colorScheme.error)
            } else if (canRestoreVariables) {
                OutlinedButton(onClick = {
                    val raw = savedVariables
                    if (raw != null) { pendingVariableRestore = VariableRestoreTarget(form.dataset.datasetId, form.dataset.revision, raw); variableRestoreFailed = false }
                }, enabled = !state.busy,
                    modifier = Modifier.testTag("restore_variable_draft")) { Text(stringResource(R.string.variable_draft_restore)) }
            }
            if (savedVariables != null) TextButton(onClick = { discardVariableTarget = savedVariables }, modifier = Modifier.testTag("discard_variable_draft")) { Text(stringResource(R.string.variable_draft_discard)) }
            if (variableSaveFailed) Text(stringResource(R.string.variable_draft_save_failed), color = MaterialTheme.colorScheme.error)
            if (variableRestoreFailed) Text(stringResource(R.string.variable_draft_restore_failed), color = MaterialTheme.colorScheme.error)
            Text(stringResource(R.string.variable_draft_auto_save), style = MaterialTheme.typography.bodySmall)
            form.method.slots.forEach { slot ->
                SlotColumnPicker(form, slot, state.busy, indonesian) { slotKey, column ->
                    val before = controller.state.value.form
                    val intended = before?.let { toggleSlotColumn(it, slotKey, column) }
                    controller.toggleColumn(slotKey, column)
                    val after = controller.state.value.form
                    if (before != null && intended != before && after != null && after == intended && (savedVariables == null || savedDraft != null)) {
                        val currentStored = readVariableDraft()
                        if (currentStored != savedVariables) {
                            savedVariables = currentStored
                            variableSaveFailed = true
                        } else {
                            val encoded = encodeVariableDraft(after)
                            val saved = encoded != null && runCatching { variablePrefs.edit().putString("latest", encoded).apply(); true }.getOrDefault(false)
                            if (saved) savedVariables = encoded
                            variableSaveFailed = !saved
                        }
                    }
                }
            }
            val expertLabel = stringResource(R.string.expert_mode)
            Row(Modifier.fillMaxWidth(), horizontalArrangement = Arrangement.SpaceBetween) {
                Text(expertLabel, Modifier.padding(top = 12.dp))
                Switch(checked = expert, onCheckedChange = { expert = it }, enabled = !state.busy,
                    modifier = Modifier.semantics { contentDescription = expertLabel }.testTag("expert_mode_switch"))
            }
            Text(stringResource(R.string.defaults_used), style = MaterialTheme.typography.bodySmall)
            if (!expert && (state.invalidOptions.isNotEmpty() || state.seedInvalid)) {
                Text(stringResource(R.string.invalid_advanced_visible), color = MaterialTheme.colorScheme.error, style = MaterialTheme.typography.bodySmall)
            }
            form.method.options.filter { expert || !it.advanced || it.key in state.invalidOptions }.forEach { option ->
                OptionEditor(option, form, state, controller, indonesian)
            }
            if (expert || state.seedInvalid) {
                OutlinedTextField(
                    value = state.seedDraft, onValueChange = controller::editSeed,
                    label = { Text(stringResource(R.string.seed)) },
                    isError = state.seedInvalid, enabled = !state.busy,
                    keyboardOptions = KeyboardOptions(keyboardType = KeyboardType.Number),
                    supportingText = { Text(stringResource(if (state.seedInvalid) R.string.invalid_value else R.string.seed_limit_hint)) },
                )
            }
            if (form.problems().isNotEmpty()) Text(stringResource(R.string.incomplete_form), color = MaterialTheme.colorScheme.error)
            if (state.validating) Text(stringResource(R.string.validating_request), style = MaterialTheme.typography.bodySmall)
            state.validation?.issues?.forEach { issue ->
                val severity = when (issue.severity) {
                    "error" -> stringResource(R.string.validation_error)
                    "warning" -> stringResource(R.string.validation_warning)
                    else -> stringResource(R.string.validation_info)
                }
                Text("$severity · ${safeEngineMessage(if (indonesian) issue.messageId else issue.messageEn, indonesian)}")
                issue.fix?.let { fix ->
                    val label = if (indonesian) fix.labelId else fix.labelEn
                    if (label.isNotBlank()) Text("• ${safeEngineMessage(label, indonesian)}", style = MaterialTheme.typography.bodySmall)
                }
            }
            Row(Modifier.horizontalScroll(rememberScrollState()).testTag("analysis_actions"), horizontalArrangement = Arrangement.spacedBy(8.dp)) {
                OutlinedButton(onClick = controller::validate, enabled = !state.busy && form.problems().isEmpty() && state.invalidOptions.isEmpty() && !state.seedInvalid) { Text(stringResource(R.string.check)) }
                Button(onClick = controller::run, enabled = !state.busy && !state.validating && state.validation?.ok == true && state.validation.issues.none { it.severity == "error" }, modifier = Modifier.testTag("run_analysis")) { Text(stringResource(R.string.run)) }
            }
            Spacer(Modifier.height(16.dp))
        }
    }
}

/** A bounded page avoids composing every column of a wide dataset at once. */
@OptIn(ExperimentalMaterial3Api::class)
@Composable
private fun SlotColumnPicker(form: AnalysisForm, slot: MethodSlot, busy: Boolean, indonesian: Boolean, onToggle: (String, String) -> Unit) {
    val dataset = form.dataset
    val slotLabel = if (indonesian) slot.labelId else slot.labelEn
    var sheetOpen by rememberSaveable(dataset.datasetId, dataset.revision, form.method.id, slot.key) { mutableStateOf(false) }
    var search by rememberSaveable(dataset.datasetId, dataset.revision, form.method.id, slot.key) { mutableStateOf("") }
    var page by rememberSaveable(dataset.datasetId, dataset.revision, form.method.id, slot.key) { mutableIntStateOf(0) }
    var selectedPage by rememberSaveable(dataset.datasetId, dataset.revision, form.method.id, slot.key) { mutableIntStateOf(0) }
    Text(slotLabel, style = MaterialTheme.typography.titleMedium)
    val selected = form.roles[slot.key].orEmpty()
    Text(stringResource(R.string.slot_selected_count, selected.size, maxOf(slot.min, if (slot.required) 1 else 0), slot.max), style = MaterialTheme.typography.bodySmall)
    if (selected.isNotEmpty()) {
        val preview = remember(selected) { selectedSlotPreview(selected) }
        Text(stringResource(R.string.slot_preview, preview.names.joinToString(", ")), modifier = Modifier.testTag("slot_preview_${slot.key}"), style = MaterialTheme.typography.bodySmall)
        if (preview.remaining > 0) Text(stringResource(R.string.slot_preview_more, preview.remaining), style = MaterialTheme.typography.bodySmall)
        if (preview.truncated) Text(stringResource(R.string.slot_preview_truncated), style = MaterialTheme.typography.bodySmall)
    }
    OutlinedButton(onClick = { sheetOpen = true }, enabled = !busy, modifier = Modifier.testTag("slot_open_${slot.key}")) {
        Text(stringResource(R.string.slot_choose_variables, slotLabel))
    }
    if (sheetOpen) ModalBottomSheet(onDismissRequest = { sheetOpen = false }, modifier = Modifier.testTag("slot_sheet_${slot.key}")) {
        val focusManager = LocalFocusManager.current
        val matches = remember(dataset.columns, slot.accepts, search) { matchingSlotColumns(dataset.columns, slot, search) }
        val range = slotColumnRange(matches.size, page)
        val currentPage = range?.first?.div(SLOT_COLUMN_PAGE_SIZE) ?: 0
        Column(Modifier.fillMaxWidth().verticalScroll(rememberScrollState()).padding(horizontal = 16.dp).padding(bottom = 24.dp),
            verticalArrangement = Arrangement.spacedBy(4.dp)) {
            Row(Modifier.fillMaxWidth(), horizontalArrangement = Arrangement.SpaceBetween) {
                Text(slotLabel, Modifier.weight(1f).padding(top = 12.dp), style = MaterialTheme.typography.titleMedium)
                TextButton(onClick = { sheetOpen = false }, modifier = Modifier.testTag("slot_done_${slot.key}")) { Text(stringResource(R.string.slot_done)) }
            }
            Text(stringResource(R.string.slot_selected_count, selected.size, maxOf(slot.min, if (slot.required) 1 else 0), slot.max), style = MaterialTheme.typography.bodySmall)
            Text(stringResource(R.string.slot_sheet_immediate), style = MaterialTheme.typography.bodySmall)
            val selectedRange = slotColumnRange(selected.size, selectedPage, pageSize = 20)
            if (selectedRange != null) {
                Text(stringResource(R.string.slot_selected_heading), style = MaterialTheme.typography.labelLarge)
                selectedRange.forEach { index ->
                    val name = selected[index]
                    TextButton(onClick = { onToggle(slot.key, name) }, enabled = !busy,
                        modifier = Modifier.testTag("slot_remove_${slot.key}_$index")) {
                        Text(stringResource(R.string.slot_remove_selected, name, slotLabel))
                    }
                }
                if (selected.size > 20) {
                    val selectedCurrentPage = selectedRange.first / 20
                    Text(stringResource(R.string.slot_selected_range, selectedRange.first + 1, selectedRange.last + 1, selected.size), style = MaterialTheme.typography.bodySmall)
                    Row(Modifier.horizontalScroll(rememberScrollState()), horizontalArrangement = Arrangement.spacedBy(8.dp)) {
                        OutlinedButton(onClick = { selectedPage = selectedCurrentPage - 1 }, enabled = !busy && selectedCurrentPage > 0,
                            modifier = Modifier.testTag("slot_selected_previous_${slot.key}")) { Text(stringResource(R.string.previous)) }
                        OutlinedButton(onClick = { selectedPage = selectedCurrentPage + 1 }, enabled = !busy && selectedRange.last + 1 < selected.size,
                            modifier = Modifier.testTag("slot_selected_next_${slot.key}")) { Text(stringResource(R.string.next)) }
                    }
                }
            }
            if (selected.size >= slot.max && slot.max > 0) Text(stringResource(R.string.slot_selection_limit), style = MaterialTheme.typography.bodySmall)
            OutlinedTextField(value = search, onValueChange = { if (it.length <= 200) { search = it; page = 0 } },
                label = { Text(stringResource(R.string.search_slot_columns, slotLabel)) }, enabled = !busy, singleLine = true,
                keyboardOptions = KeyboardOptions(imeAction = ImeAction.Done),
                keyboardActions = KeyboardActions(onDone = { focusManager.clearFocus() }),
                modifier = Modifier.fillMaxWidth().testTag("slot_search_${slot.key}"))
            if (range == null) Text(stringResource(R.string.no_slot_columns), style = MaterialTheme.typography.bodySmall)
            else {
                range.forEach { index ->
                    val column = matches[index]
                    val columnLabel = column.label?.takeIf { it.isNotBlank() } ?: column.name
                    val accessibleLabel = "$slotLabel: $columnLabel" + if (columnLabel != column.name) " (${column.name})" else ""
                    Row(Modifier.fillMaxWidth(), horizontalArrangement = Arrangement.Start) {
                        Checkbox(checked = column.name in selected, onCheckedChange = { onToggle(slot.key, column.name) },
                            enabled = !busy && (column.name in selected || selected.size < slot.max),
                            modifier = Modifier.testTag("slot_${slot.key}_${column.index}").semantics { contentDescription = accessibleLabel })
                        Text(columnLabel, Modifier.padding(top = 12.dp))
                    }
                }
                if (matches.size > SLOT_COLUMN_PAGE_SIZE) {
                    Text(stringResource(R.string.slot_column_range, range.first + 1, range.last + 1, matches.size), style = MaterialTheme.typography.bodySmall)
                    Row(Modifier.horizontalScroll(rememberScrollState()).testTag("slot_page_actions_${slot.key}"), horizontalArrangement = Arrangement.spacedBy(8.dp)) {
                        OutlinedButton(onClick = { page = currentPage - 1 }, enabled = !busy && currentPage > 0,
                            modifier = Modifier.testTag("slot_previous_${slot.key}")) { Text(stringResource(R.string.previous)) }
                        OutlinedButton(onClick = { page = currentPage + 1 }, enabled = !busy && range.last + 1 < matches.size,
                            modifier = Modifier.testTag("slot_next_${slot.key}")) { Text(stringResource(R.string.next)) }
                    }
                }
            }
        }
    }
}

@Composable
private fun ScriptConsole(state: WorkspaceState, controller: WorkspaceController) {
    var language by rememberSaveable { mutableStateOf("stata") }
    var stataSource by rememberSaveable { mutableStateOf("") }
    var spssSource by rememberSaveable { mutableStateOf("") }
    var eviewsSource by rememberSaveable { mutableStateOf("") }
    // A rejected paste must not leave an old, apparently runnable draft in its place.
    var stataTooLong by rememberSaveable { mutableStateOf(false) }
    var spssTooLong by rememberSaveable { mutableStateOf(false) }
    var eviewsTooLong by rememberSaveable { mutableStateOf(false) }
    fun setTooLong(target: String, value: Boolean) {
        when (target) { "stata" -> stataTooLong = value; "spss" -> spssTooLong = value; else -> eviewsTooLong = value }
    }
    var importLanguage by rememberSaveable { mutableStateOf<String?>(null) }
    var importDigest by rememberSaveable { mutableStateOf<String?>(null) }
    var confirmImport by rememberSaveable { mutableStateOf(false) }
    var importStale by remember { mutableStateOf(false) }
    var importing by remember { mutableStateOf(false) }
    var importError by remember { mutableStateOf(false) }
    val context = LocalContext.current
    val focusManager = LocalFocusManager.current
    val scope = rememberCoroutineScope()
    val importer = rememberLauncherForActivityResult(ActivityResultContracts.OpenDocument()) { uri ->
        val target = importLanguage
        val expectedDigest = importDigest
        importLanguage = null
        importDigest = null
        if (uri != null && target != null && expectedDigest != null) {
            importing = true
            importError = false
            importStale = false
            scope.launch {
                val text = withContext(Dispatchers.IO) {
                    runCatching { context.contentResolver.openInputStream(uri)?.use(::readScriptDocument) }.getOrNull()
                }
                val current = when (target) { "stata" -> stataSource; "spss" -> spssSource; else -> eviewsSource }
                if (text == null) importError = true
                else if (!scriptSnapshotMatches(expectedDigest, current)) importStale = true
                else {
                    when (target) {
                        "stata" -> stataSource = text
                        "spss" -> spssSource = text
                        "eviews" -> eviewsSource = text
                    }
                    setTooLong(target, false)
                }
                importing = false
            }
        }
    }
    val source = when (language) { "stata" -> stataSource; "spss" -> spssSource; else -> eviewsSource }
    val sourceTooLong = when (language) { "stata" -> stataTooLong; "spss" -> spssTooLong; else -> eviewsTooLong }
    val invalidUnicode = remember(source) { !isValidScriptUnicode(source) }
    fun updateSource(value: String) {
        val edit = applyScriptEdit(ScriptEdit(source, sourceTooLong), value)
        setTooLong(language, edit.rejectedTooLong)
        when (language) {
            "stata" -> stataSource = edit.text
            "spss" -> spssSource = edit.text
            else -> eviewsSource = edit.text
        }
    }
    val available = state.methods.any { it.id == "script.run.$language" && it.status == "implemented" }
    fun beginImport() {
        importLanguage = language
        importDigest = scriptTextDigest(source)
        importStale = false
        importer.launch(arrayOf("*/*"))
    }
    if (confirmImport) AlertDialog(
        onDismissRequest = { confirmImport = false },
        title = { Text(stringResource(R.string.script_replace_title)) },
        text = { Text(stringResource(R.string.script_replace_description)) },
        confirmButton = { TextButton(onClick = { confirmImport = false; beginImport() }, modifier = Modifier.testTag("confirm_script_import")) { Text(stringResource(R.string.import_script)) } },
        dismissButton = { TextButton(onClick = { confirmImport = false }, modifier = Modifier.testTag("cancel_script_import")) { Text(stringResource(R.string.cancel)) } },
    )
    Column(Modifier.fillMaxSize().verticalScroll(rememberScrollState()), verticalArrangement = Arrangement.spacedBy(8.dp)) {
        Text(stringResource(R.string.script_notice), style = MaterialTheme.typography.bodySmall)
        Row(Modifier.horizontalScroll(rememberScrollState()).testTag("script_language_actions"), horizontalArrangement = Arrangement.spacedBy(8.dp)) {
            listOf("stata", "spss", "eviews").forEach { choice ->
                FilterChip(selected = language == choice, onClick = { language = choice }, label = { Text(choice) }, enabled = !state.busy && !importing, modifier = Modifier.testTag("script_language_$choice"))
            }
        }
        if (!available) Text(stringResource(R.string.script_unavailable))
        OutlinedButton(onClick = {
            // Do not leave the editor IME active over the replacement confirmation.
            focusManager.clearFocus()
            if (source.isNotEmpty()) confirmImport = true else beginImport()
        },
            enabled = !state.busy && !importing, modifier = Modifier.testTag("import_script")) { Text(stringResource(R.string.import_script)) }
        if (importing) Text(stringResource(R.string.importing_script))
        if (importError) Text(stringResource(R.string.script_import_failed), color = MaterialTheme.colorScheme.error)
        if (importStale) Text(stringResource(R.string.script_import_stale), color = MaterialTheme.colorScheme.error)
        val snippet = when (language) { "stata" -> "describe"; "spss" -> "DISPLAY DICTIONARY."; else -> "' EViews" }
        val withSnippet = remember(source, snippet) { appendScriptSnippet(source, snippet) }
        OutlinedButton(onClick = { withSnippet?.let(::updateSource) }, enabled = !state.busy && !importing && !sourceTooLong && !invalidUnicode && withSnippet != null,
            modifier = Modifier.testTag("insert_script_snippet")) {
            Text(stringResource(R.string.insert_snippet, snippet))
        }
        if (withSnippet == null) Text(stringResource(R.string.script_snippet_limit), style = MaterialTheme.typography.bodySmall)
        if (sourceTooLong) Text(stringResource(R.string.script_edit_too_long), color = MaterialTheme.colorScheme.error, modifier = Modifier.testTag("script_edit_too_long"))
        if (invalidUnicode) Text(stringResource(R.string.script_invalid_unicode), color = MaterialTheme.colorScheme.error, modifier = Modifier.testTag("script_invalid_unicode"))
        OutlinedTextField(value = source, onValueChange = ::updateSource,
            label = { Text(stringResource(R.string.script_source)) }, modifier = Modifier.fillMaxWidth().heightIn(min = 180.dp).testTag("script_source"),
            isError = sourceTooLong || invalidUnicode, enabled = !state.busy && !importing)
        Button(onClick = { controller.runScript(language, source) }, enabled = !state.busy && !importing && !sourceTooLong && !invalidUnicode && available && source.isNotBlank(),
            modifier = Modifier.testTag("run_script")) {
            Text(stringResource(R.string.run))
        }
    }
}

@Composable
private fun OptionEditor(option: MethodOption, form: AnalysisForm, state: WorkspaceState, controller: WorkspaceController, indonesian: Boolean) {
    val value = form.options[option.key] ?: option.defaultByProfile[form.profile] ?: option.defaultValue
    val label = if (indonesian) option.labelId else option.labelEn
    when (option.type) {
        "bool" -> {
            val checked = (value as? JsonPrimitive)?.booleanOrNull
            if (checked == null) Text("$label · ${stringResource(R.string.option_unavailable)}")
            else Row(Modifier.fillMaxWidth(), horizontalArrangement = Arrangement.SpaceBetween) {
                Text(label, Modifier.padding(top = 12.dp))
                Switch(checked = checked, enabled = !state.busy, onCheckedChange = { controller.chooseOption(option, JsonPrimitive(it)) }, modifier = Modifier.semantics { contentDescription = label })
            }
        }
        "enum" -> {
            Text(label, style = MaterialTheme.typography.labelLarge)
            val choices = option.choices.filterIsInstance<JsonPrimitive>().filter { it !is JsonNull }
            if (choices.isEmpty()) Text(stringResource(R.string.option_unavailable))
            else Row(Modifier.horizontalScroll(rememberScrollState()), horizontalArrangement = Arrangement.spacedBy(8.dp)) {
                choices.forEach { choice ->
                    FilterChip(selected = choice == value, onClick = { controller.chooseOption(option, choice) }, label = { Text(choice.content) }, enabled = !state.busy)
                }
            }
        }
        "int", "float", "string" -> {
            val primitive = value as? JsonPrimitive
            if (primitive == null || primitive is JsonNull) Text("$label · ${stringResource(R.string.option_unavailable)}")
            else OutlinedTextField(
                value = state.optionDrafts[option.key] ?: primitive.content,
                onValueChange = { controller.editOption(option, it) },
                label = { Text(label) },
                enabled = !state.busy,
                isError = option.key in state.invalidOptions,
                supportingText = { Text(stringResource(if (option.key in state.invalidOptions) R.string.invalid_value else R.string.option_limit_hint)) },
                // Text input permits negative numbers and scientific notation on all keyboards.
                keyboardOptions = KeyboardOptions(keyboardType = KeyboardType.Text),
                modifier = Modifier.fillMaxWidth(),
            )
        }
        else -> Text("$label · ${stringResource(R.string.option_unavailable)}")
    }
}

@Composable
private fun OutputScreen(state: WorkspaceState, controller: WorkspaceController, indonesian: Boolean) {
    val context = LocalContext.current
    var tableIndex by rememberSaveable { mutableStateOf<Int?>(null) }
    var tableDigest by rememberSaveable { mutableStateOf<String?>(null) }
    fun exportSelectedTable(uri: Uri?, format: String) {
        val index = tableIndex
        val digest = tableDigest
        tableIndex = null
        tableDigest = null
        val block = index?.let { state.result?.blocks?.getOrNull(it) }
        if (uri != null) {
            if (block != null && resultBlockSnapshotMatches(digest, block)) controller.exportTableDocument(context.contentResolver, uri, block.toString(), format)
            else controller.reportStaleOutputExport()
        }
    }
    var chartIndex by rememberSaveable { mutableStateOf<Int?>(null) }
    var chartDigest by rememberSaveable { mutableStateOf<String?>(null) }
    fun exportSelectedChart(uri: Uri?, format: String) {
        val index = chartIndex
        val digest = chartDigest
        chartIndex = null
        chartDigest = null
        val block = index?.let { state.result?.blocks?.getOrNull(it) }
        if (uri != null) {
            if (block != null && resultBlockSnapshotMatches(digest, block)) {
                if (format == "png") controller.exportChartPng(context.contentResolver, uri, block.toString())
                else controller.exportChartSvg(context.contentResolver, uri, block.toString())
            } else controller.reportStaleOutputExport()
        }
    }
    val svg = rememberLauncherForActivityResult(ActivityResultContracts.CreateDocument("image/svg+xml")) { uri -> exportSelectedChart(uri, "svg") }
    val png = rememberLauncherForActivityResult(ActivityResultContracts.CreateDocument("image/png")) { uri -> exportSelectedChart(uri, "png") }
    val csv = rememberLauncherForActivityResult(ActivityResultContracts.CreateDocument("text/csv")) { uri ->
        exportSelectedTable(uri, "csv")
    }
    val html = rememberLauncherForActivityResult(ActivityResultContracts.CreateDocument("text/html")) { uri ->
        exportSelectedTable(uri, "html")
    }
    val latex = rememberLauncherForActivityResult(ActivityResultContracts.CreateDocument("application/x-tex")) { uri ->
        exportSelectedTable(uri, "latex_booktabs")
    }
    var confirmTableCsv by rememberSaveable { mutableStateOf(false) }
    if (confirmTableCsv) AlertDialog(
        onDismissRequest = { confirmTableCsv = false; tableIndex = null; tableDigest = null },
        title = { Text(stringResource(R.string.csv_export_title)) },
        text = { Text(stringResource(R.string.csv_export_confirmation)) },
        confirmButton = { TextButton(onClick = {
            confirmTableCsv = false
            val current = tableIndex?.let { state.result?.blocks?.getOrNull(it) }
            if (current != null && resultBlockSnapshotMatches(tableDigest, current) && canExportResultTable(current)) {
                csv.launch("statforge-table.csv")
            } else { tableIndex = null; tableDigest = null; controller.reportStaleOutputExport() }
        }, enabled = !state.busy, modifier = Modifier.testTag("confirm_table_csv")) { Text(stringResource(R.string.csv_export_continue)) } },
        dismissButton = { TextButton(onClick = { confirmTableCsv = false; tableIndex = null; tableDigest = null },
            modifier = Modifier.testTag("cancel_table_csv")) { Text(stringResource(R.string.cancel)) } },
    )
    val result = state.result
    if (result == null) {
        Text(stringResource(R.string.no_output), Modifier.padding(vertical = 24.dp))
        return
    }
    LazyColumn(verticalArrangement = Arrangement.spacedBy(12.dp), contentPadding = PaddingValues(vertical = 16.dp)) {
        item { Text(stringResource(R.string.output), style = MaterialTheme.typography.headlineSmall) }
        item { ResultMetadata(result) }
        items(result.warnings) { warning ->
            Column {
                ProvenanceLabel(resultProvenance(warning.commandIndex, warning.sourceLine, warning.methodId))
                SplitGroupLabel(warning.splitGroup)
                Text(safeEngineMessage(if (indonesian) warning.messageId else warning.messageEn, indonesian))
            }
        }
        itemsIndexed(result.blocks) { index, block ->
            ResultBlock(block, state.busy, onChartExport = { format ->
                chartIndex = index
                chartDigest = resultBlockDigest(block)
                if (format == "png") png.launch("statforge-chart.png") else svg.launch("statforge-chart.svg")
            }) { format ->
                tableIndex = index
                tableDigest = resultBlockDigest(block)
                when (format) {
                    "csv" -> confirmTableCsv = true
                    "html" -> html.launch("statforge-table.html")
                    "latex_booktabs" -> latex.launch("statforge-table.tex")
                }
            }
        }
        if (result.references.isNotEmpty()) item { Text(stringResource(R.string.references), style = MaterialTheme.typography.titleMedium) }
        items(result.references) { reference -> ReferenceCard(reference, indonesian) }
    }
}

/** Preserve engine-supplied reproducibility information; do not invent option defaults. */
@Composable
private fun ResultMetadata(result: AnalysisResult) {
    var expanded by rememberSaveable(result.methodId, result.seed, result.engineVersion, result.optionsEffective) { mutableStateOf(false) }
    var page by rememberSaveable(result.methodId, result.seed, result.engineVersion, result.optionsEffective) { mutableIntStateOf(0) }
    Column(verticalArrangement = Arrangement.spacedBy(4.dp), modifier = Modifier.testTag("result_metadata")) {
        Text(stringResource(R.string.result_method, result.methodId), style = MaterialTheme.typography.bodySmall)
        Text(stringResource(R.string.result_profile, result.profile), style = MaterialTheme.typography.bodySmall)
        Text(stringResource(R.string.result_seed, result.seed.toString()), style = MaterialTheme.typography.bodySmall)
        Text(stringResource(R.string.result_engine_version, result.engineVersion), style = MaterialTheme.typography.bodySmall)
        TextButton(onClick = { expanded = !expanded }, modifier = Modifier.testTag("result_options_toggle")) {
            Text(stringResource(if (expanded) R.string.hide_effective_options else R.string.show_effective_options))
        }
        if (expanded) {
            val options = remember(result.optionsEffective) { effectiveOptions(result.optionsEffective) }
            Text(stringResource(R.string.option_path_hint), style = MaterialTheme.typography.bodySmall)
            val range = resultRowWindow(options.size, page)
            if (range == null) Text(stringResource(R.string.no_effective_options), style = MaterialTheme.typography.bodySmall)
            else {
                range.forEach { index ->
                    val option = options[index]
                    val display = when (option.kind) {
                        EffectiveValueKind.SCALAR -> option.text.orEmpty()
                        EffectiveValueKind.NULL -> "null"
                        EffectiveValueKind.EMPTY_OBJECT -> "{}"
                        EffectiveValueKind.EMPTY_ARRAY -> "[]"
                        EffectiveValueKind.TOO_LONG -> stringResource(R.string.option_value_too_large)
                        EffectiveValueKind.TOO_DEEP -> stringResource(R.string.option_value_nested)
                        EffectiveValueKind.PATH_TOO_LONG -> stringResource(R.string.option_path_too_long)
                        EffectiveValueKind.LIMIT_REACHED -> stringResource(R.string.option_limit_reached)
                    }
                    Column(Modifier.fillMaxWidth().testTag("effective_option_$index")) {
                        if (option.path.isNotEmpty()) Text(option.path, style = MaterialTheme.typography.labelMedium)
                        Text(display, style = MaterialTheme.typography.bodySmall)
                    }
                }
                if (options.size > 50) {
                    Text(stringResource(R.string.result_row_range, range.first + 1, range.last + 1, options.size), Modifier.testTag("effective_options_range"), style = MaterialTheme.typography.bodySmall)
                    Row(Modifier.horizontalScroll(rememberScrollState()), horizontalArrangement = Arrangement.spacedBy(8.dp)) {
                        OutlinedButton(onClick = { page-- }, enabled = page > 0, modifier = Modifier.testTag("effective_options_previous")) { Text(stringResource(R.string.previous)) }
                        OutlinedButton(onClick = { page++ }, enabled = range.last + 1 < options.size, modifier = Modifier.testTag("effective_options_next")) { Text(stringResource(R.string.next)) }
                    }
                }
            }
        }
    }
}

@Composable
private fun ReferenceCard(reference: JournalReference, indonesian: Boolean) {
    val handler = LocalUriHandler.current
    var failed by remember(reference.id) { mutableStateOf(false) }
    val doi = reference.doi?.takeIf { Regex("^10\\.\\d{4,9}/\\S+$").matches(it) }
    val link = doi?.let { "https://doi.org/" + Uri.encode(it, "/") }
        ?: reference.url?.takeIf { runCatching { Uri.parse(it).scheme.equals("https", true) && !Uri.parse(it).host.isNullOrBlank() }.getOrDefault(false) }
    Column(verticalArrangement = Arrangement.spacedBy(4.dp)) {
        ProvenanceLabel(resultProvenance(reference.commandIndex, reference.sourceLine, reference.methodId))
        Text(reference.citationText)
        Text(if (indonesian) reference.whyId else reference.whyEn, style = MaterialTheme.typography.bodySmall)
        if (!reference.verified) Text(stringResource(R.string.reference_unverified), style = MaterialTheme.typography.labelSmall)
        if (link != null) TextButton(onClick = { failed = runCatching { handler.openUri(link) }.isFailure }) { Text(doi ?: link) }
        if (failed) Text(stringResource(R.string.link_failed), color = MaterialTheme.colorScheme.error)
    }
}

@Composable
private fun DatasetScopeNotice(dataset: DatasetInfo) {
    val scope = remember(dataset) { datasetScope(dataset) }
    if (!scope.filterActive && !scope.weightActive && !scope.splitActive) return
    Column(Modifier.testTag("dataset_scope_notice"), verticalArrangement = Arrangement.spacedBy(2.dp)) {
        Text(stringResource(R.string.dataset_scope_title), style = MaterialTheme.typography.labelLarge)
        if (scope.filterActive) Text(stringResource(R.string.dataset_scope_filter), style = MaterialTheme.typography.bodySmall)
        if (scope.weightActive) Text(scope.weightName?.let { stringResource(R.string.dataset_scope_weight, it) }
            ?: stringResource(R.string.dataset_scope_weight_unknown), style = MaterialTheme.typography.bodySmall)
        if (scope.splitActive) {
            Text(stringResource(R.string.dataset_scope_split), style = MaterialTheme.typography.bodySmall)
            scope.splitNames.forEach { Text(it, style = MaterialTheme.typography.bodySmall) }
            if (scope.splitIncomplete) Text(stringResource(R.string.dataset_scope_split_unknown), style = MaterialTheme.typography.bodySmall)
        }
        Text(stringResource(R.string.dataset_scope_raw), style = MaterialTheme.typography.bodySmall)
    }
}

@Composable
private fun SplitGroupLabel(value: kotlinx.serialization.json.JsonElement?) {
    val group = remember(value) { splitGroupDisplay(value) } ?: return
    Column(Modifier.testTag("split_group_context")) {
        val index = group.index
        Text(if (index == null) stringResource(R.string.split_group_unknown)
            else stringResource(R.string.split_group_index, index), style = MaterialTheme.typography.labelMedium)
        group.keys.forEach { (name, value) -> Text("$name = $value", style = MaterialTheme.typography.bodySmall) }
        if (group.incomplete) Text(stringResource(R.string.split_group_incomplete), color = MaterialTheme.colorScheme.error,
            style = MaterialTheme.typography.bodySmall)
    }
}

@Composable
private fun ResultBlock(block: JsonObject, busy: Boolean, onChartExport: (String) -> Unit, onExport: (String) -> Unit) {
    val locale = LocalConfiguration.current.locales[0]
    val kind = cellText(block["type"])
    val blockId = (block["id"] as? JsonPrimitive)?.content.orEmpty()
    val fallbackTitle = stringResource(when (kind) {
        "table" -> R.string.result_table
        "chart" -> R.string.result_chart
        "model_result" -> R.string.result_model
        "text" -> R.string.result_text
        else -> R.string.result_unknown
    })
    val title = (block["title"] as? JsonPrimitive)?.takeIf { it.isString }?.content?.takeIf { it.isNotBlank() } ?: fallbackTitle
    var expanded by rememberSaveable(blockId, block) { mutableStateOf(true) }
    var page by rememberSaveable(blockId, block) { mutableIntStateOf(0) }
    ElevatedCard(Modifier.fillMaxWidth().padding(vertical = 4.dp).testTag("result_block_$blockId")) {
      Column(Modifier.fillMaxWidth().padding(16.dp), verticalArrangement = Arrangement.spacedBy(4.dp)) {
        Row(Modifier.fillMaxWidth(), horizontalArrangement = Arrangement.SpaceBetween) {
            Text(title, Modifier.weight(1f), style = MaterialTheme.typography.titleMedium)
            TextButton(onClick = { expanded = !expanded }, modifier = Modifier.testTag("result_toggle_$blockId")) { Text(stringResource(if (expanded) R.string.collapse_result else R.string.expand_result)) }
        }
        SplitGroupLabel(block["split_group"])
        if (hasSplitGroupMetadata(block) && kind in setOf("table", "chart"))
            Text(stringResource(R.string.split_group_export_unavailable), style = MaterialTheme.typography.bodySmall)
        if (expanded) ProvenanceLabel(resultProvenance(block["command_index"], block["source_line"], block["method_id"]))
        if (expanded) when (kind) {
            "text" -> Text(cellText(block["markdown"]))
            "table" -> {
                val columns = block["columns"] as? JsonArray
                val rows = block["rows"] as? JsonArray
                val unsupportedShape = remember(block) { hasUnsupportedTableShape(block) }
                val exportable = remember(block) { canExportResultTable(block) }
                if (unsupportedShape) {
                    Text(stringResource(R.string.table_shape_unsupported), color = MaterialTheme.colorScheme.error)
                }
                val range = resultRowWindow(rows?.size ?: 0, page)
                Column(Modifier.horizontalScroll(rememberScrollState()).testTag("result_table_content_$blockId")) {
                    Row { columns?.forEachIndexed { index, column ->
                        val spec = column as? JsonObject
                        val header = listOf(spec?.get("label"), spec?.get("key"))
                            .mapNotNull { (it as? JsonPrimitive)?.takeIf { value -> value.isString }?.content }
                            .firstOrNull { it.isNotBlank() } ?: stringResource(R.string.result_column_number, index + 1)
                        Text(header, Modifier.width(120.dp), style = MaterialTheme.typography.labelLarge)
                    } }
                    range?.forEach { rowIndex ->
                        Row {
                            (rows?.getOrNull(rowIndex) as? JsonArray)?.forEachIndexed { index, cell ->
                                val spec = columns?.getOrNull(index) as? JsonObject
                                val format = (spec?.get("format") as? JsonPrimitive)?.content
                                val decimals = (spec?.get("decimals") as? JsonPrimitive)?.intOrNull
                                val rendered = formatResultCell(cell, format, decimals, locale, stringResource(R.string.result_cell_unsupported))
                                val label = listOf(spec?.get("label"), spec?.get("key"))
                                    .mapNotNull { (it as? JsonPrimitive)?.takeIf { value -> value.isString }?.content }
                                    .firstOrNull { it.isNotBlank() } ?: stringResource(R.string.result_column_number, index + 1)
                                val description = stringResource(R.string.result_table_cell, rowIndex + 1, label, rendered)
                                Text(rendered, Modifier.width(120.dp).semantics { contentDescription = description }, style = MaterialTheme.typography.bodyMedium.copy(fontFeatureSettings = "tnum"))
                            }
                        }
                    }
                }
                if (range != null && rows != null && rows.size > 50) {
                    Text(stringResource(R.string.result_row_range, range.first + 1, range.last + 1, rows.size), Modifier.testTag("result_row_range_$blockId"), style = MaterialTheme.typography.bodySmall)
                    Row(Modifier.horizontalScroll(rememberScrollState()).testTag("result_page_actions_$blockId"), horizontalArrangement = Arrangement.spacedBy(8.dp)) {
                        OutlinedButton(onClick = { page-- }, enabled = page > 0, modifier = Modifier.testTag("result_previous_$blockId")) { Text(stringResource(R.string.previous)) }
                        OutlinedButton(onClick = { page++ }, enabled = range.last + 1 < rows.size, modifier = Modifier.testTag("result_next_$blockId")) { Text(stringResource(R.string.next)) }
                    }
                }
                (block["notes"] as? JsonArray)?.forEach { note -> Text(cellText(note), style = MaterialTheme.typography.bodySmall) }
                if (!exportable) Text(stringResource(R.string.table_export_unavailable), color = MaterialTheme.colorScheme.error, style = MaterialTheme.typography.bodySmall)
                else {
                    Text(stringResource(R.string.table_export_notice), style = MaterialTheme.typography.bodySmall)
                    Text(stringResource(R.string.csv_formula_warning), style = MaterialTheme.typography.bodySmall)
                }
                Row(Modifier.horizontalScroll(rememberScrollState()), horizontalArrangement = Arrangement.spacedBy(8.dp)) {
                    OutlinedButton(onClick = { onExport("csv") }, enabled = !busy && exportable) { Text(stringResource(R.string.export_table_csv)) }
                    OutlinedButton(onClick = { onExport("html") }, enabled = !busy && exportable) { Text(stringResource(R.string.export_table_html)) }
                    OutlinedButton(onClick = { onExport("latex_booktabs") }, enabled = !busy && exportable) { Text(stringResource(R.string.export_table_latex)) }
                }
            }
            "model_result" -> ModelResultContent(block, blockId)
            "chart" -> {
                ResultChart(block)
                val canSvg = remember(block) { canExportChartSvg(block) }
                val canPng = remember(block) { canExportChartPng(block) }
                Row(Modifier.horizontalScroll(rememberScrollState()), horizontalArrangement = Arrangement.spacedBy(8.dp)) {
                    OutlinedButton(onClick = { onChartExport("svg") }, enabled = !busy && canSvg) { Text(stringResource(R.string.export_chart_svg)) }
                    OutlinedButton(onClick = { onChartExport("png") }, enabled = !busy && canPng, modifier = Modifier.testTag("export_chart_png")) { Text(stringResource(R.string.export_chart_png)) }
                }
                if (!canSvg) Text(stringResource(R.string.chart_svg_unavailable), style = MaterialTheme.typography.bodySmall)
                if (!canPng) Text(stringResource(R.string.chart_png_unavailable), style = MaterialTheme.typography.bodySmall)
            }
            else -> Text(stringResource(R.string.block_unavailable))
        }
      }
    }
}

/** Displays only scalar fields as supplied; no SEM coefficients or meanings are inferred. */
@Composable
private fun ModelResultContent(block: JsonObject, blockId: String) {
    val rows = remember(block) { modelResultRows(block) }
    var page by rememberSaveable(blockId, block) { mutableIntStateOf(0) }
    val range = resultRowWindow(rows.size, page)
    if (range == null) {
        Text(stringResource(R.string.model_no_statistics))
        return
    }
    range.forEach { index ->
        val row = rows[index]
        val section = stringResource(when (row.section) {
            ModelResultSection.NODE -> R.string.model_node_statistics
            ModelResultSection.EDGE -> R.string.model_edge_statistics
            ModelResultSection.FLAG -> R.string.model_flags
        })
        val label = listOfNotNull(section, row.entity, row.field).joinToString(" · ")
        val value = when (row.kind) {
            ModelValueKind.SCALAR -> row.text.orEmpty()
            ModelValueKind.MISSING -> "—"
            ModelValueKind.NESTED -> stringResource(R.string.model_nested_unavailable)
            ModelValueKind.EMPTY_RECORD -> stringResource(R.string.model_empty_record)
            ModelValueKind.INVALID_SECTION -> stringResource(R.string.model_invalid_section)
        }
        Column(Modifier.fillMaxWidth().testTag("model_row_${blockId}_$index")) {
            Text(label, style = MaterialTheme.typography.labelMedium)
            Text(value, style = MaterialTheme.typography.bodyMedium.copy(fontFeatureSettings = "tnum"))
        }
    }
    if (rows.size > 50) {
        Text(stringResource(R.string.result_row_range, range.first + 1, range.last + 1, rows.size), Modifier.testTag("model_range_$blockId"), style = MaterialTheme.typography.bodySmall)
        Row(Modifier.horizontalScroll(rememberScrollState()).testTag("model_page_actions_$blockId"), horizontalArrangement = Arrangement.spacedBy(8.dp)) {
            OutlinedButton(onClick = { page-- }, enabled = page > 0, modifier = Modifier.testTag("model_previous_$blockId")) { Text(stringResource(R.string.previous)) }
            OutlinedButton(onClick = { page++ }, enabled = range.last + 1 < rows.size, modifier = Modifier.testTag("model_next_$blockId")) { Text(stringResource(R.string.next)) }
        }
    }
}

@Composable
private fun ProvenanceLabel(provenance: ResultProvenance) {
    val pieces = listOfNotNull(
        provenance.commandIndex?.let { stringResource(R.string.source_command, it) },
        provenance.sourceLine?.let { stringResource(R.string.source_line, it) },
        provenance.methodId?.let { stringResource(R.string.source_method, it) },
    )
    if (pieces.isNotEmpty()) Text(pieces.joinToString(" · "), style = MaterialTheme.typography.labelSmall)
}

private fun cellText(value: kotlinx.serialization.json.JsonElement?): String = when (value) {
    null, JsonNull -> "—"
    is JsonPrimitive -> value.content
    else -> "—"
}
