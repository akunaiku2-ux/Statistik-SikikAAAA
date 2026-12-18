package id.statforge.app

import androidx.compose.foundation.horizontalScroll
import androidx.compose.foundation.layout.*
import androidx.compose.foundation.rememberScrollState
import androidx.compose.foundation.text.KeyboardActions
import androidx.compose.foundation.text.KeyboardOptions
import androidx.compose.foundation.verticalScroll
import androidx.compose.material3.*
import androidx.compose.runtime.*
import androidx.compose.ui.Modifier
import androidx.compose.ui.platform.LocalFocusManager
import androidx.compose.ui.platform.testTag
import androidx.compose.ui.res.stringResource
import androidx.compose.ui.semantics.contentDescription
import androidx.compose.ui.semantics.semantics
import androidx.compose.ui.text.input.ImeAction
import androidx.compose.ui.unit.dp
import id.statforge.engine.api.DatasetColumn
import id.statforge.engine.api.DatasetInfo
import id.statforge.engine.api.MAX_RECODE_RULES
import id.statforge.engine.api.RecodeRuleInput
import id.statforge.engine.api.parseRecodeValue
import id.statforge.engine.api.recodeColumnOperation

@Composable
fun RecodeColumnDialog(dataset: DatasetInfo, source: DatasetColumn, busy: Boolean, onDismiss: () -> Unit,
                       onReview: (String, String, List<RecodeRuleInput>, String) -> Unit) {
    var output by remember(dataset, source) { mutableStateOf("") }
    var targetType by remember(dataset, source) { mutableStateOf(source.dtype) }
    var rules by remember(dataset, source) { mutableStateOf<List<RecodeRuleInput>>(emptyList()) }
    var from by remember(dataset, source) { mutableStateOf("") }
    var to by remember(dataset, source) { mutableStateOf("") }
    var toMissing by remember(dataset, source) { mutableStateOf(false) }
    var keep by remember(dataset, source) { mutableStateOf(false) }
    // Empty strings are valid rule values, so track editing rather than testing for nonempty text.
    var draftEdited by remember(dataset, source) { mutableStateOf(false) }
    var pendingType by remember(dataset, source) { mutableStateOf<String?>(null) }
    fun changeType(type: String) {
        targetType = type
        rules = emptyList()
        from = ""
        to = ""
        toMissing = false
        draftEdited = false
        keep = false
    }
    val otherwise = if (keep) "keep" else "missing"
    val draft = RecodeRuleInput(from, to, toMissing)
    val valid = recodeColumnOperation(dataset, source.name, output, targetType, rules, otherwise) != null
    val canAdd = recodeColumnOperation(dataset, source.name, output, targetType, rules + draft, otherwise) != null
    if (pendingType == null) AlertDialog(onDismissRequest = onDismiss, title = { Text(stringResource(R.string.recode_title)) },
        text = {
            val focus = LocalFocusManager.current
            Column(Modifier.heightIn(max = 360.dp).verticalScroll(rememberScrollState()), verticalArrangement = Arrangement.spacedBy(6.dp)) {
                Text(stringResource(R.string.recode_source, source.name, source.dtype))
                Text(stringResource(R.string.recode_help), style = MaterialTheme.typography.bodySmall)
                OutlinedTextField(value = output, onValueChange = { if (it.length <= 120) output = it },
                    label = { Text(stringResource(R.string.recode_output)) }, singleLine = true, enabled = !busy,
                    keyboardOptions = KeyboardOptions(imeAction = ImeAction.Done), keyboardActions = KeyboardActions(onDone = { focus.clearFocus() }),
                    modifier = Modifier.fillMaxWidth().testTag("recode_output"))
                Text(stringResource(R.string.recode_target_type))
                Row(Modifier.horizontalScroll(rememberScrollState()), horizontalArrangement = Arrangement.spacedBy(6.dp)) {
                    listOf("str", "i64", "f64", "bool", "date", "datetime").forEach { type ->
                        FilterChip(selected = targetType == type, enabled = !busy, onClick = {
                            if (targetType != type) {
                                if (rules.isNotEmpty() || draftEdited) pendingType = type else changeType(type)
                            }
                        }, label = { Text(type) }, modifier = Modifier.testTag("recode_type_$type"))
                    }
                }
                Text(stringResource(R.string.recode_type_help), style = MaterialTheme.typography.bodySmall)
                if (targetType == source.dtype) {
                    val label = stringResource(R.string.recode_keep)
                    Row { Switch(checked = keep, onCheckedChange = { keep = it }, enabled = !busy,
                        modifier = Modifier.semantics { contentDescription = label }.testTag("recode_keep")); Text(label, Modifier.padding(start = 8.dp, top = 12.dp)) }
                }
                Text(stringResource(R.string.recode_rules_count, rules.size, MAX_RECODE_RULES))
                rules.forEachIndexed { index, rule ->
                    val left = parseRecodeValue(source.dtype, rule.from).toString()
                    val right = if (rule.toMissing) "null" else parseRecodeValue(targetType, rule.to).toString()
                    TextButton(onClick = { rules = rules.filterIndexed { i, _ -> i != index } }, enabled = !busy,
                        modifier = Modifier.testTag("recode_remove_$index")) { Text(stringResource(R.string.recode_rule_remove, index + 1, left, right)) }
                }
                OutlinedTextField(value = from, onValueChange = { if (it.length <= 4096) { from = it; draftEdited = true } },
                    label = { Text(stringResource(R.string.recode_from, source.dtype)) }, singleLine = true, enabled = !busy,
                    keyboardOptions = KeyboardOptions(imeAction = ImeAction.Done), keyboardActions = KeyboardActions(onDone = { focus.clearFocus() }),
                    modifier = Modifier.fillMaxWidth().testTag("recode_from"))
                val missingLabel = stringResource(R.string.recode_to_missing)
                Row { Switch(checked = toMissing, onCheckedChange = { toMissing = it; draftEdited = true }, enabled = !busy,
                    modifier = Modifier.semantics { contentDescription = missingLabel }.testTag("recode_to_missing")); Text(missingLabel, Modifier.padding(start = 8.dp, top = 12.dp)) }
                if (!toMissing) OutlinedTextField(value = to, onValueChange = { if (it.length <= 4096) { to = it; draftEdited = true } },
                    label = { Text(stringResource(R.string.recode_to, targetType)) }, singleLine = true, enabled = !busy,
                    keyboardOptions = KeyboardOptions(imeAction = ImeAction.Done), keyboardActions = KeyboardActions(onDone = { focus.clearFocus() }),
                    modifier = Modifier.fillMaxWidth().testTag("recode_to"))
                TextButton(onClick = { rules = rules + draft; from = ""; to = ""; toMissing = false; draftEdited = false }, enabled = !busy && canAdd,
                    modifier = Modifier.testTag("recode_add")) { Text(stringResource(R.string.recode_add)) }
                if (!canAdd) Text(stringResource(R.string.recode_invalid), style = MaterialTheme.typography.bodySmall)
                if (draftEdited) {
                    Text(stringResource(R.string.recode_pending_draft), style = MaterialTheme.typography.bodySmall)
                    TextButton(onClick = { from = ""; to = ""; toMissing = false; draftEdited = false }, enabled = !busy,
                        modifier = Modifier.testTag("recode_discard_draft")) { Text(stringResource(R.string.recode_discard_draft)) }
                }
            }
        },
        confirmButton = { TextButton(onClick = { onReview(output, targetType, rules.toList(), otherwise) }, enabled = !busy && valid && !draftEdited,
            modifier = Modifier.testTag("recode_review")) { Text(stringResource(R.string.split_review)) } },
        dismissButton = { TextButton(onClick = onDismiss, modifier = Modifier.testTag("recode_cancel")) { Text(stringResource(R.string.cancel)) } })
    pendingType?.let { type ->
        AlertDialog(onDismissRequest = { pendingType = null },
            title = { Text(stringResource(R.string.recode_change_type_title)) },
            text = { Text(stringResource(R.string.recode_change_type_warning, type)) },
            confirmButton = { TextButton(onClick = { pendingType = null; changeType(type) }, enabled = !busy,
                modifier = Modifier.testTag("recode_confirm_type")) { Text(stringResource(R.string.recode_change_type_confirm)) } },
            dismissButton = { TextButton(onClick = { pendingType = null },
                modifier = Modifier.testTag("recode_cancel_type")) { Text(stringResource(R.string.cancel)) } })
    }
}
