package id.statforge.app

import androidx.compose.foundation.layout.*
import androidx.compose.foundation.rememberScrollState
import androidx.compose.foundation.verticalScroll
import androidx.compose.foundation.text.KeyboardActions
import androidx.compose.foundation.text.KeyboardOptions
import androidx.compose.material3.*
import androidx.compose.runtime.*
import androidx.compose.ui.Modifier
import androidx.compose.ui.platform.testTag
import androidx.compose.ui.platform.LocalFocusManager
import androidx.compose.ui.text.input.ImeAction
import androidx.compose.ui.res.stringResource
import androidx.compose.ui.unit.dp
import id.statforge.engine.api.DatasetInfo
import id.statforge.engine.api.MAX_SPLIT_COLUMNS
import id.statforge.engine.api.SUPPORTED_SPLIT_DTYPES
import id.statforge.engine.api.currentSplitNames

/** Review ordered keys against a captured revision; controller checks the revision again. */
@Composable
fun SplitGroupDialog(dataset: DatasetInfo, busy: Boolean, onDismiss: () -> Unit, onReview: (List<String>) -> Unit) {
    val initial = remember(dataset) { currentSplitNames(dataset) }
    var selected by remember(dataset) { mutableStateOf(initial.orEmpty()) }
    var query by remember(dataset) { mutableStateOf("") }
    var page by remember(dataset) { mutableIntStateOf(0) }
    val matches = remember(dataset, query) {
        val counts = dataset.columns.groupingBy { it.name }.eachCount()
        val indexCounts = dataset.columns.groupingBy { it.index }.eachCount()
        val search = query.trim()
        dataset.columns.filter { column ->
            counts[column.name] == 1 && column.dtype in SUPPORTED_SPLIT_DTYPES && column.index >= 0 && indexCounts[column.index] == 1 && column.name.isNotBlank() && column.name.length <= 4096 &&
                Charsets.UTF_8.newEncoder().canEncode(column.name) &&
                (search.isEmpty() || column.name.contains(search, true) || column.label?.contains(search, true) == true)
        }
    }
    val maxPage = if (matches.isEmpty()) 0 else (matches.size - 1) / 20
    val safePage = page.coerceIn(0, maxPage)
    AlertDialog(onDismissRequest = onDismiss, title = { Text(stringResource(R.string.split_setup_title)) },
        text = {
            val focusManager = LocalFocusManager.current
            Column(Modifier.heightIn(max = 360.dp).verticalScroll(rememberScrollState()), verticalArrangement = Arrangement.spacedBy(4.dp)) {
                Text(stringResource(R.string.split_setup_help), style = MaterialTheme.typography.bodySmall)
                if (initial == null) Text(stringResource(R.string.split_setup_unknown), color = MaterialTheme.colorScheme.error)
                if (initial != null) {
                    Text(stringResource(R.string.split_selected_count, selected.size, MAX_SPLIT_COLUMNS))
                    selected.forEachIndexed { index, name ->
                        TextButton(onClick = { selected = selected.filterIndexed { i, _ -> i != index } },
                            enabled = !busy, modifier = Modifier.testTag("split_remove_$index")) {
                            Text(stringResource(R.string.split_remove_selected, index + 1, name))
                        }
                    }
                    OutlinedTextField(value = query, onValueChange = { if (it.length <= 256) { query = it; page = 0 } },
                        label = { Text(stringResource(R.string.search)) }, singleLine = true,
                        keyboardOptions = KeyboardOptions(imeAction = ImeAction.Done),
                        keyboardActions = KeyboardActions(onDone = { focusManager.clearFocus() }),
                        modifier = Modifier.fillMaxWidth().testTag("split_search"), enabled = !busy)
                    matches.drop(safePage * 20).take(20).forEach { column ->
                        val chosen = column.name in selected
                        TextButton(onClick = { if (!chosen && selected.size < MAX_SPLIT_COLUMNS) selected = selected + column.name },
                            enabled = !busy && !chosen && selected.size < MAX_SPLIT_COLUMNS,
                            modifier = Modifier.fillMaxWidth().testTag("split_column_${column.index}")) { Text(column.name) }
                    }
                    Row(horizontalArrangement = Arrangement.spacedBy(8.dp)) {
                        TextButton(onClick = { page = safePage - 1 }, enabled = !busy && safePage > 0,
                            modifier = Modifier.testTag("split_previous")) { Text(stringResource(R.string.previous)) }
                        Text(stringResource(R.string.split_page, safePage + 1, maxPage + 1))
                        TextButton(onClick = { page = safePage + 1 }, enabled = !busy && safePage < maxPage,
                            modifier = Modifier.testTag("split_next")) { Text(stringResource(R.string.next)) }
                    }
                }
            }
        },
        confirmButton = { TextButton(onClick = { onReview(selected) }, enabled = !busy && initial != null && selected != initial,
            modifier = Modifier.testTag("split_review")) { Text(stringResource(R.string.split_review)) } },
        dismissButton = { TextButton(onClick = onDismiss, modifier = Modifier.testTag("split_cancel")) { Text(stringResource(R.string.cancel)) } })
}
