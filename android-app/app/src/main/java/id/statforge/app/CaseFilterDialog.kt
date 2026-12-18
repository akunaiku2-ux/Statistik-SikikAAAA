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
import id.statforge.engine.api.caseFilterOperation

private val operators = listOf("eq", "ne", "lt", "lte", "gt", "gte", "is_missing", "is_not_missing")
internal fun filterOperatorLabel(operator: String): Int = when (operator) {
    "eq" -> R.string.filter_eq
    "ne" -> R.string.filter_ne
    "lt" -> R.string.filter_lt
    "lte" -> R.string.filter_lte
    "gt" -> R.string.filter_gt
    "gte" -> R.string.filter_gte
    "is_missing" -> R.string.filter_is_missing
    "is_not_missing" -> R.string.filter_not_missing
    else -> R.string.filter_unknown
}

@Composable
fun CaseFilterDialog(column: DatasetColumn, active: Boolean, busy: Boolean, onDismiss: () -> Unit,
                     onReview: (String, String, String?, String, String) -> Unit) {
    var comparison by remember(column) { mutableStateOf("eq") }
    var input by remember(column) { mutableStateOf("") }
    var secondEnabled by remember(column) { mutableStateOf(false) }
    var secondComparison by remember(column) { mutableStateOf("eq") }
    var secondInput by remember(column) { mutableStateOf("") }
    var logic by remember(column) { mutableStateOf("and") }
    val valid = remember(column, comparison, input) { caseFilterOperation(column, comparison, input) != null }
    val secondValid = remember(column, secondComparison, secondInput) { caseFilterOperation(column, secondComparison, secondInput) != null }
    AlertDialog(onDismissRequest = onDismiss, title = { Text(stringResource(R.string.filter_setup_title, column.name)) },
        text = {
            val focus = LocalFocusManager.current
            Column(Modifier.heightIn(max = 320.dp).verticalScroll(rememberScrollState()), verticalArrangement = Arrangement.spacedBy(8.dp)) {
                Text(stringResource(if (active) R.string.filter_replaces else R.string.filter_setup_help), style = MaterialTheme.typography.bodySmall)
                Text(stringResource(R.string.filter_missing_help), style = MaterialTheme.typography.bodySmall)
                Text(stringResource(R.string.filter_condition_first), style = MaterialTheme.typography.labelLarge)
                Row(Modifier.horizontalScroll(rememberScrollState()), horizontalArrangement = Arrangement.spacedBy(8.dp)) {
                    operators.forEach { operator ->
                        val label = stringResource(filterOperatorLabel(operator))
                        val description = stringResource(R.string.filter_condition_accessible, 1, label)
                        FilterChip(selected = comparison == operator, onClick = { comparison = operator }, enabled = !busy,
                            label = { Text(label) }, modifier = Modifier.semantics { contentDescription = description }.testTag("filter_op_$operator"))
                    }
                }
                if (comparison !in setOf("is_missing", "is_not_missing")) {
                    if (column.dtype == "bool") {
                        Row(horizontalArrangement = Arrangement.spacedBy(8.dp)) {
                            listOf("true", "false").forEach { value ->
                                val description = stringResource(R.string.filter_condition_accessible, 1, value)
                                FilterChip(selected = input == value, onClick = { input = value }, enabled = !busy,
                                    label = { Text(value) }, modifier = Modifier.semantics { contentDescription = description }.testTag("filter_bool_$value"))
                            }
                        }
                    } else {
                        val hint = when (column.dtype) { "date" -> R.string.filter_date_hint; "datetime" -> R.string.filter_datetime_hint; else -> R.string.filter_value }
                        OutlinedTextField(value = input, onValueChange = { if (it.length <= 4096) input = it },
                            label = { Text(stringResource(R.string.filter_condition_accessible, 1, stringResource(hint))) }, enabled = !busy, singleLine = true,
                            keyboardOptions = KeyboardOptions(imeAction = ImeAction.Done),
                            keyboardActions = KeyboardActions(onDone = { focus.clearFocus() }),
                            isError = !valid, modifier = Modifier.fillMaxWidth().testTag("filter_value"))
                    }
                    if (!valid) Text(stringResource(R.string.filter_invalid), color = MaterialTheme.colorScheme.error, style = MaterialTheme.typography.bodySmall)
                }
                val secondLabel = stringResource(R.string.filter_add_second)
                Row { Switch(checked = secondEnabled, onCheckedChange = { secondEnabled = it }, enabled = !busy,
                    modifier = Modifier.semantics { contentDescription = secondLabel }.testTag("filter_second_toggle")); Text(secondLabel, Modifier.padding(start = 8.dp, top = 12.dp)) }
                if (secondEnabled) {
                    Text(stringResource(R.string.filter_second_help), style = MaterialTheme.typography.bodySmall)
                    Text(stringResource(R.string.filter_condition_second), style = MaterialTheme.typography.labelLarge)
                    Row(horizontalArrangement = Arrangement.spacedBy(8.dp)) {
                        listOf("and", "or").forEach { item ->
                            FilterChip(selected = logic == item, onClick = { logic = item }, enabled = !busy,
                                label = { Text(stringResource(if (item == "and") R.string.filter_logic_and else R.string.filter_logic_or)) },
                                modifier = Modifier.testTag("filter_logic_$item"))
                        }
                    }
                    Row(Modifier.horizontalScroll(rememberScrollState()), horizontalArrangement = Arrangement.spacedBy(8.dp)) {
                        operators.forEach { operator ->
                            val label = stringResource(filterOperatorLabel(operator))
                            val description = stringResource(R.string.filter_condition_accessible, 2, label)
                            FilterChip(selected = secondComparison == operator, onClick = { secondComparison = operator }, enabled = !busy,
                                label = { Text(label) }, modifier = Modifier.semantics { contentDescription = description }.testTag("filter_second_op_$operator"))
                        }
                    }
                    if (secondComparison !in setOf("is_missing", "is_not_missing")) {
                        if (column.dtype == "bool") {
                            Row(horizontalArrangement = Arrangement.spacedBy(8.dp)) {
                                listOf("true", "false").forEach { value ->
                                    val description = stringResource(R.string.filter_condition_accessible, 2, value)
                                    FilterChip(selected = secondInput == value, onClick = { secondInput = value }, enabled = !busy,
                                        label = { Text(value) }, modifier = Modifier.semantics { contentDescription = description }.testTag("filter_second_bool_$value"))
                                }
                            }
                        } else {
                            val hint = when (column.dtype) { "date" -> R.string.filter_date_hint; "datetime" -> R.string.filter_datetime_hint; else -> R.string.filter_value }
                            OutlinedTextField(value = secondInput, onValueChange = { if (it.length <= 4096) secondInput = it },
                                label = { Text(stringResource(R.string.filter_condition_accessible, 2, stringResource(hint))) }, enabled = !busy, singleLine = true,
                                keyboardOptions = KeyboardOptions(imeAction = ImeAction.Done), keyboardActions = KeyboardActions(onDone = { focus.clearFocus() }),
                                isError = !secondValid, modifier = Modifier.fillMaxWidth().testTag("filter_second_value"))
                        }
                        if (!secondValid) Text(stringResource(R.string.filter_invalid), color = MaterialTheme.colorScheme.error, style = MaterialTheme.typography.bodySmall)
                    }
                }
            }
        },
        confirmButton = { TextButton(onClick = { onReview(comparison, input, secondComparison.takeIf { secondEnabled }, secondInput, logic) }, enabled = !busy && valid && (!secondEnabled || secondValid),
            modifier = Modifier.testTag("filter_review")) { Text(stringResource(R.string.split_review)) } },
        dismissButton = { TextButton(onClick = onDismiss, modifier = Modifier.testTag("filter_cancel")) { Text(stringResource(R.string.cancel)) } })
}
