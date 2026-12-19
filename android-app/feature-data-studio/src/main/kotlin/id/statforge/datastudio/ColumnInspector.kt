package id.statforge.datastudio

import androidx.compose.foundation.Canvas
import androidx.compose.foundation.horizontalScroll
import androidx.compose.foundation.text.KeyboardActions
import androidx.compose.foundation.text.KeyboardOptions
import androidx.compose.foundation.layout.*
import androidx.compose.foundation.rememberScrollState
import androidx.compose.foundation.verticalScroll
import androidx.compose.material3.ExperimentalMaterial3Api
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.ModalBottomSheet
import androidx.compose.material3.rememberModalBottomSheetState
import androidx.compose.material3.Text
import androidx.compose.material3.TextButton
import androidx.compose.material3.OutlinedButton
import androidx.compose.material3.FilterChip
import androidx.compose.material3.OutlinedTextField
import androidx.compose.runtime.Composable
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableIntStateOf
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.setValue
import androidx.compose.ui.Modifier
import androidx.compose.ui.geometry.Offset
import androidx.compose.ui.res.stringResource
import androidx.compose.ui.platform.testTag
import androidx.compose.ui.platform.LocalFocusManager
import androidx.compose.ui.text.input.ImeAction
import androidx.compose.ui.semantics.contentDescription
import androidx.compose.ui.semantics.semantics
import androidx.compose.ui.unit.dp
import id.statforge.engine.api.ColumnProfile
import id.statforge.engine.api.DatasetColumn
import id.statforge.engine.api.missingDefinitionText
import id.statforge.engine.api.canDrawProfileDistribution
import id.statforge.engine.api.isValidColumnRename
import id.statforge.engine.api.appendMissingCode
import id.statforge.engine.api.removeMissingCode
import id.statforge.engine.api.appendValueLabel
import id.statforge.engine.api.updateValueLabel
import id.statforge.feature.data.studio.R

/** Inspector displays engine fields and optionally offers supported measurement-level edits. */
@OptIn(ExperimentalMaterial3Api::class)
@Composable
fun ColumnInspector(
    column: DatasetColumn, profile: ColumnProfile, onDismiss: () -> Unit,
    onChangeMeasure: ((String) -> Unit)? = null, busy: Boolean = false,
    existingNames: Collection<String> = emptyList(), onRename: ((String) -> Unit)? = null,
    onDrop: (() -> Unit)? = null, canDrop: Boolean = false,
    onSort: ((String) -> Unit)? = null, canSort: Boolean = false,
    onSetWeight: (() -> Unit)? = null, onSetFilter: (() -> Unit)? = null, onMakeDummies: (() -> Unit)? = null, onRecode: (() -> Unit)? = null,
    onAddMissingCode: ((String) -> Unit)? = null, onRemoveMissingCode: ((Int) -> Unit)? = null,
    onAddValueLabel: ((String, String) -> Unit)? = null, onUpdateValueLabel: ((String, String?) -> Unit)? = null,
) {
    val primary = MaterialTheme.colorScheme.primary
    val chartDescription = stringResource(R.string.distribution_description)
    var showEditTools by remember(column) { mutableStateOf(false) }
    var editingLabelCode by remember(column) { mutableStateOf<String?>(null) }
    var editingLabelValue by remember(column) { mutableStateOf("") }
    var showAddLabel by remember(column) { mutableStateOf(false) }
    var labelCode by remember(column) { mutableStateOf("") }
    var labelText by remember(column) { mutableStateOf("") }
    var showAddMissing by remember(column) { mutableStateOf(false) }
    var missingInput by remember(column) { mutableStateOf("") }
    var showSort by remember(column) { mutableStateOf(false) }
    var showRename by remember(column) { mutableStateOf(false) }
    var newName by remember(column) { mutableStateOf(column.name) }
    var showMeasures by remember(column) { mutableStateOf(false) }
    var showBins by remember(column, profile) { mutableStateOf(false) }
    var binOffset by remember(column, profile) { mutableIntStateOf(0) }
    var showLabels by remember(column) { mutableStateOf(false) }
    var labelOffset by remember(column) { mutableIntStateOf(0) }
    var showMissing by remember(column) { mutableStateOf(false) }
    var missingOffset by remember(column) { mutableIntStateOf(0) }
    val valueLabels = remember(column) { column.valueLabels.entries.toList() }
    // Long inspector forms must be reachable even when the sheet initially exceeds
    // the partially expanded viewport; keep a single fully expanded scroll surface.
    val sheetState = rememberModalBottomSheetState(skipPartiallyExpanded = true)
    ModalBottomSheet(onDismissRequest = onDismiss, sheetState = sheetState, modifier = Modifier.testTag("column_inspector_sheet")) {
        // A sheet owns a separate dialog window and focus tree.
        val focusManager = LocalFocusManager.current
        Column(Modifier.fillMaxWidth().verticalScroll(rememberScrollState()).padding(horizontal = 24.dp).padding(bottom = 32.dp), verticalArrangement = Arrangement.spacedBy(8.dp)) {
            Text(column.label?.takeIf { it.isNotBlank() } ?: column.name, style = MaterialTheme.typography.headlineSmall)
            Text("${column.name} · ${column.dtype} · ${column.measure}", style = MaterialTheme.typography.bodyMedium)
            val hasEditTools = onChangeMeasure != null || onRename != null || onDrop != null || onSort != null || onSetWeight != null || onSetFilter != null || onMakeDummies != null || onRecode != null ||
                onAddMissingCode != null || onRemoveMissingCode != null || onAddValueLabel != null || onUpdateValueLabel != null
            if (hasEditTools) {
                TextButton(onClick = { showEditTools = !showEditTools }, enabled = !busy, modifier = Modifier.testTag("column_edit_tools")) {
                    Text(stringResource(if (showEditTools) R.string.hide_column_tools else R.string.show_column_tools))
                }
            }
            if (showEditTools) {
                if (onAddValueLabel != null) {
                    TextButton(onClick = { showAddLabel = !showAddLabel }, enabled = !busy, modifier = Modifier.testTag("add_label_options")) {
                        Text(stringResource(if (showAddLabel) R.string.hide_add_label else R.string.add_value_label))
                    }
                    if (showAddLabel) {
                        Text(stringResource(R.string.add_label_help), style = MaterialTheme.typography.bodySmall)
                        val valid = appendValueLabel(column.valueLabels, labelCode, labelText) != null
                        OutlinedTextField(value = labelCode, onValueChange = { if (it.length <= 120) labelCode = it },
                            label = { Text(stringResource(R.string.label_code)) }, singleLine = true, enabled = !busy,
                            modifier = Modifier.fillMaxWidth().testTag("value_label_code"))
                        OutlinedTextField(value = labelText, onValueChange = { if (it.length <= 1024) labelText = it },
                            label = { Text(stringResource(R.string.label_text)) }, enabled = !busy,
                            modifier = Modifier.fillMaxWidth().testTag("value_label_text"))
                        if (!valid) Text(stringResource(R.string.label_invalid), style = MaterialTheme.typography.bodySmall)
                        OutlinedButton(onClick = { onAddValueLabel(labelCode, labelText) }, enabled = !busy && valid,
                            modifier = Modifier.testTag("review_value_label")) { Text(stringResource(R.string.review_value_label)) }
                    }
                }
                if (onAddMissingCode != null) {
                    TextButton(onClick = { showAddMissing = !showAddMissing }, enabled = !busy, modifier = Modifier.testTag("add_missing_options")) {
                        Text(stringResource(if (showAddMissing) R.string.hide_add_missing else R.string.add_missing_code))
                    }
                    if (showAddMissing) {
                        Text(stringResource(R.string.add_missing_help), style = MaterialTheme.typography.bodySmall)
                        val valid = appendMissingCode(column.dtype, column.userMissing, missingInput) != null
                        if (column.dtype == "bool") {
                            Row(horizontalArrangement = Arrangement.spacedBy(8.dp)) {
                                listOf("true", "false").forEach { choice ->
                                    FilterChip(selected = missingInput == choice, onClick = { missingInput = choice }, label = { Text(choice) })
                                }
                            }
                        } else {
                            OutlinedTextField(value = missingInput, onValueChange = { if (it.length <= 4096) missingInput = it },
                                label = { Text(stringResource(R.string.new_missing_code)) }, singleLine = true, enabled = !busy,
                                keyboardOptions = KeyboardOptions(imeAction = ImeAction.Done),
                                keyboardActions = KeyboardActions(onDone = { focusManager.clearFocus() }),
                                isError = missingInput.isNotEmpty() && !valid, modifier = Modifier.fillMaxWidth().testTag("missing_code_input"))
                        }
                        if (!valid) Text(stringResource(R.string.missing_code_invalid), style = MaterialTheme.typography.bodySmall)
                        OutlinedButton(onClick = { onAddMissingCode(missingInput) }, enabled = !busy && valid,
                            modifier = Modifier.testTag("review_missing_code")) { Text(stringResource(R.string.review_missing_code)) }
                    }
                }
                if (onSort != null) {
                    TextButton(onClick = { showSort = !showSort }, enabled = !busy && canSort, modifier = Modifier.testTag("sort_options")) {
                        Text(stringResource(if (showSort) R.string.hide_sort else R.string.sort_rows))
                    }
                    if (!canSort) Text(stringResource(R.string.sort_filter_unavailable), style = MaterialTheme.typography.bodySmall)
                    if (showSort && canSort) {
                        Text(stringResource(R.string.sort_description), style = MaterialTheme.typography.bodySmall)
                        Row(Modifier.horizontalScroll(rememberScrollState()), horizontalArrangement = Arrangement.spacedBy(8.dp)) {
                            OutlinedButton(onClick = { onSort("asc") }, enabled = !busy, modifier = Modifier.testTag("sort_asc")) { Text(stringResource(R.string.sort_ascending)) }
                            OutlinedButton(onClick = { onSort("desc") }, enabled = !busy, modifier = Modifier.testTag("sort_desc")) { Text(stringResource(R.string.sort_descending)) }
                        }
                    }
                }
                if (onDrop != null) {
                    TextButton(onClick = onDrop, enabled = !busy && canDrop, modifier = Modifier.testTag("drop_column")) {
                        Text(stringResource(R.string.drop_column), color = if (canDrop) MaterialTheme.colorScheme.error else MaterialTheme.colorScheme.onSurfaceVariant)
                    }
                    if (!canDrop) Text(stringResource(R.string.keep_last_column), style = MaterialTheme.typography.bodySmall)
                }
                if (onRename != null) {
                    TextButton(onClick = { showRename = !showRename }, enabled = !busy, modifier = Modifier.testTag("rename_options")) {
                        Text(stringResource(if (showRename) R.string.hide_rename else R.string.rename_column))
                    }
                    if (showRename) {
                        val valid = isValidColumnRename(column.name, newName, existingNames)
                        OutlinedTextField(value = newName, onValueChange = { if (it.length <= 120) newName = it },
                            label = { Text(stringResource(R.string.new_column_name)) }, singleLine = true, enabled = !busy,
                            isError = newName != column.name && !valid, modifier = Modifier.fillMaxWidth().testTag("rename_input"))
                        Text(stringResource(R.string.rename_name_help), style = MaterialTheme.typography.bodySmall)
                        OutlinedButton(onClick = { onRename(newName) }, enabled = !busy && valid, modifier = Modifier.testTag("rename_review")) {
                            Text(stringResource(R.string.review_rename))
                        }
                    }
                }
                if (onChangeMeasure != null) {
                    TextButton(onClick = { showMeasures = !showMeasures }, enabled = !busy, modifier = Modifier.testTag("measure_options")) {
                        Text(stringResource(if (showMeasures) R.string.hide_measure_options else R.string.change_measure))
                    }
                    if (showMeasures) {
                        Text(stringResource(R.string.measure_not_conversion), style = MaterialTheme.typography.bodySmall)
                        Row(Modifier.horizontalScroll(rememberScrollState()), horizontalArrangement = Arrangement.spacedBy(8.dp)) {
                            listOf("nominal" to R.string.measure_nominal, "ordinal" to R.string.measure_ordinal, "scale" to R.string.measure_scale).forEach { (value, label) ->
                                FilterChip(selected = column.measure == value, enabled = !busy && column.measure != value,
                                    onClick = { onChangeMeasure(value) }, label = { Text(stringResource(label)) }, modifier = Modifier.testTag("measure_$value"))
                            }
                        }
                    }
                }
                if (onRecode != null && column.dtype in id.statforge.engine.api.SUPPORTED_SPLIT_DTYPES) {
                    OutlinedButton(onClick = onRecode, enabled = !busy, modifier = Modifier.testTag("recode_column")) {
                        Text(stringResource(R.string.recode_use_column))
                    }
                }
                if (onMakeDummies != null && column.dtype in id.statforge.engine.api.SUPPORTED_SPLIT_DTYPES) {
                    OutlinedButton(onClick = onMakeDummies, enabled = !busy, modifier = Modifier.testTag("dummy_column")) {
                        Text(stringResource(R.string.dummy_use_column))
                    }
                }
                if (onSetFilter != null && column.dtype in id.statforge.engine.api.SUPPORTED_SPLIT_DTYPES) {
                    OutlinedButton(onClick = onSetFilter, enabled = !busy, modifier = Modifier.testTag("filter_column")) {
                        Text(stringResource(R.string.filter_use_column))
                    }
                }
                if (onSetWeight != null && column.dtype in setOf("f64", "i64")) {
                    OutlinedButton(onClick = onSetWeight, enabled = !busy, modifier = Modifier.testTag("review_weight_column")) {
                        Text(stringResource(R.string.weight_use_column))
                    }
                }
            }
            if (valueLabels.isNotEmpty()) {
                TextButton(onClick = { showLabels = !showLabels }) {
                    Text(stringResource(if (showLabels) R.string.hide_value_labels else R.string.show_value_labels, valueLabels.size))
                }
                if (showLabels) {
                    val end = labelOffset + minOf(25, valueLabels.size - labelOffset)
                    valueLabels.subList(labelOffset, end).forEachIndexed { index, (code, label) ->
                        val absoluteIndex = labelOffset + index
                        Text(stringResource(R.string.value_label_entry, code, label))
                        if (showEditTools && onUpdateValueLabel != null) {
                            val editable = updateValueLabel(column.valueLabels, code, null) != null
                            Row(Modifier.horizontalScroll(rememberScrollState()).testTag("value_label_actions_$absoluteIndex"), horizontalArrangement = Arrangement.spacedBy(8.dp)) {
                                TextButton(onClick = { editingLabelCode = code; editingLabelValue = label }, enabled = !busy && editable,
                                    modifier = Modifier.testTag("edit_value_label_$absoluteIndex")) {
                                    Text(stringResource(R.string.edit_value_label, absoluteIndex + 1))
                                }
                                TextButton(onClick = { onUpdateValueLabel(code, null) }, enabled = !busy && editable,
                                    modifier = Modifier.testTag("remove_value_label_$absoluteIndex")) {
                                    Text(stringResource(R.string.remove_value_label, absoluteIndex + 1))
                                }
                            }
                            if (editingLabelCode == code && editable) {
                                Text(stringResource(R.string.editing_value_label_code, code), style = MaterialTheme.typography.bodySmall)
                                OutlinedTextField(value = editingLabelValue, onValueChange = { if (it.length <= 1024) editingLabelValue = it },
                                    label = { Text(stringResource(R.string.label_text)) }, enabled = !busy,
                                    keyboardOptions = KeyboardOptions(imeAction = ImeAction.Done),
                                    keyboardActions = KeyboardActions(onDone = { focusManager.clearFocus() }),
                                    modifier = Modifier.fillMaxWidth().testTag("edit_value_label_input"))
                                OutlinedButton(onClick = { onUpdateValueLabel(code, editingLabelValue) },
                                    enabled = !busy && updateValueLabel(column.valueLabels, code, editingLabelValue) != null,
                                    modifier = Modifier.testTag("review_value_label_change")) { Text(stringResource(R.string.review_value_label_change)) }
                            }
                        }
                    }
                    MetadataPageControls(labelOffset, end, valueLabels.size, onPrevious = { labelOffset = (labelOffset - 25).coerceAtLeast(0) }, onNext = { labelOffset = end })
                }
            }
            if (column.userMissing.isNotEmpty()) {
                TextButton(onClick = { showMissing = !showMissing }) {
                    Text(stringResource(if (showMissing) R.string.hide_user_missing else R.string.show_user_missing, column.userMissing.size))
                }
                if (showMissing) {
                    val end = missingOffset + minOf(25, column.userMissing.size - missingOffset)
                    column.userMissing.subList(missingOffset, end).forEachIndexed { index, value ->
                        val absoluteIndex = missingOffset + index
                        Text(missingDefinitionText(value) ?: stringResource(R.string.missing_definition_unsupported))
                        if (showEditTools && onRemoveMissingCode != null) {
                            TextButton(onClick = { onRemoveMissingCode(absoluteIndex) },
                                enabled = !busy && removeMissingCode(column.dtype, column.userMissing, absoluteIndex) != null,
                                modifier = Modifier.testTag("remove_missing_$absoluteIndex")) {
                                Text(stringResource(R.string.remove_missing_code, absoluteIndex + 1))
                            }
                        }
                    }
                    MetadataPageControls(missingOffset, end, column.userMissing.size, onPrevious = { missingOffset = (missingOffset - 25).coerceAtLeast(0) }, onNext = { missingOffset = end })
                }
            }
            profile.missingCount?.let { Text(stringResource(R.string.missing_count, it)) }
            profile.uniqueCount?.let { Text(stringResource(R.string.unique_count, it)) }
            if (profile.unsupportedSparkline) {
                Text(stringResource(R.string.distribution_unsupported), color = MaterialTheme.colorScheme.error)
            }
            if (profile.sparkline.isNotEmpty()) {
                Text(stringResource(R.string.distribution), style = MaterialTheme.typography.titleMedium)
                if (canDrawProfileDistribution(profile)) {
                    Canvas(Modifier.fillMaxWidth().height(72.dp).semantics { contentDescription = chartDescription }) {
                        val maximum = profile.sparkline.maxOrNull() ?: 0.0
                        val width = size.width / profile.sparkline.size
                        if (maximum > 0) profile.sparkline.forEachIndexed { index, value ->
                            val height = (value / maximum).toFloat() * size.height
                            drawLine(primary, Offset((index + 0.5f) * width, size.height), Offset((index + 0.5f) * width, size.height - height), strokeWidth = (width * 0.7f).coerceAtLeast(1f))
                        }
                    }
                } else Text(stringResource(R.string.distribution_too_dense), style = MaterialTheme.typography.bodySmall)
                TextButton(onClick = { showBins = !showBins }) {
                    Text(stringResource(if (showBins) R.string.hide_distribution_values else R.string.show_distribution_values))
                }
                if (showBins) {
                    val end = binOffset + minOf(25, profile.sparkline.size - binOffset)
                    profile.sparklineValues.subList(binOffset, end).forEachIndexed { index, value ->
                        Text(stringResource(R.string.distribution_bin_value, binOffset + index + 1, value))
                    }
                    if (profile.sparkline.size > 25) {
                        Text(stringResource(R.string.distribution_bin_range, binOffset + 1, end, profile.sparkline.size))
                        Row(Modifier.horizontalScroll(rememberScrollState()).testTag("bin_page_actions"), horizontalArrangement = Arrangement.spacedBy(8.dp)) {
                            OutlinedButton(onClick = { binOffset = (binOffset - 25).coerceAtLeast(0) }, enabled = binOffset > 0) { Text(stringResource(R.string.previous_bins)) }
                            OutlinedButton(onClick = { binOffset = end }, enabled = end < profile.sparkline.size) { Text(stringResource(R.string.next_bins)) }
                        }
                    }
                }
            }
            if (profile.unsupportedStats) Text(stringResource(R.string.statistics_unsupported), color = MaterialTheme.colorScheme.error)
            if (profile.stats.isNotEmpty()) {
                Text(stringResource(R.string.statistics), style = MaterialTheme.typography.titleMedium)
                profile.stats.forEach { (name, value) -> Text("$name: $value") }
            }
        }
    }
}

@Composable
private fun MetadataPageControls(start: Int, end: Int, total: Int, onPrevious: () -> Unit, onNext: () -> Unit) {
    if (total <= 25) return
    Text(stringResource(R.string.metadata_range, start + 1, end, total), style = MaterialTheme.typography.bodySmall)
    Row(Modifier.horizontalScroll(rememberScrollState()).testTag("metadata_page_actions"), horizontalArrangement = Arrangement.spacedBy(8.dp)) {
        OutlinedButton(onClick = onPrevious, enabled = start > 0) { Text(stringResource(R.string.previous_metadata)) }
        OutlinedButton(onClick = onNext, enabled = end < total) { Text(stringResource(R.string.next_metadata)) }
    }
}
