package id.statforge.app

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
import id.statforge.engine.api.DatasetInfo
import id.statforge.engine.api.dummyColumnsOperation

@Composable
fun DummyColumnsDialog(dataset: DatasetInfo, columnName: String, busy: Boolean, onDismiss: () -> Unit,
                       onReview: (String, Boolean, Boolean) -> Unit) {
    var prefix by remember(dataset, columnName) { mutableStateOf("") }
    var dropFirst by remember(dataset, columnName) { mutableStateOf(false) }
    var includeMissing by remember(dataset, columnName) { mutableStateOf(false) }
    val valid = remember(dataset, columnName, prefix, dropFirst, includeMissing) {
        dummyColumnsOperation(dataset, columnName, prefix, dropFirst, includeMissing) != null
    }
    AlertDialog(onDismissRequest = onDismiss, title = { Text(stringResource(R.string.dummy_title)) },
        text = {
            val focus = LocalFocusManager.current
            Column(Modifier.heightIn(max = 340.dp).verticalScroll(rememberScrollState()), verticalArrangement = Arrangement.spacedBy(8.dp)) {
                Text(stringResource(R.string.dummy_source, columnName))
                Text(stringResource(R.string.dummy_help), style = MaterialTheme.typography.bodySmall)
                OutlinedTextField(value = prefix, onValueChange = { if (it.length <= 100) prefix = it },
                    label = { Text(stringResource(R.string.dummy_prefix)) }, enabled = !busy, singleLine = true,
                    keyboardOptions = KeyboardOptions(imeAction = ImeAction.Done),
                    keyboardActions = KeyboardActions(onDone = { focus.clearFocus() }),
                    modifier = Modifier.fillMaxWidth().testTag("dummy_prefix"))
                val dropLabel = stringResource(R.string.dummy_drop_first)
                Row { Switch(checked = dropFirst, onCheckedChange = { dropFirst = it }, enabled = !busy,
                    modifier = Modifier.semantics { contentDescription = dropLabel }.testTag("dummy_drop_first")); Text(dropLabel, Modifier.padding(start = 8.dp, top = 12.dp)) }
                val missingLabel = stringResource(R.string.dummy_include_missing)
                Row { Switch(checked = includeMissing, onCheckedChange = { includeMissing = it }, enabled = !busy,
                    modifier = Modifier.semantics { contentDescription = missingLabel }.testTag("dummy_include_missing")); Text(missingLabel, Modifier.padding(start = 8.dp, top = 12.dp)) }
                Text(stringResource(R.string.dummy_warning), style = MaterialTheme.typography.bodySmall)
                if (!valid) Text(stringResource(R.string.dummy_invalid), style = MaterialTheme.typography.bodySmall)
            }
        },
        confirmButton = { TextButton(onClick = { onReview(prefix, dropFirst, includeMissing) }, enabled = !busy && valid,
            modifier = Modifier.testTag("dummy_review")) { Text(stringResource(R.string.split_review)) } },
        dismissButton = { TextButton(onClick = onDismiss, modifier = Modifier.testTag("dummy_cancel")) { Text(stringResource(R.string.cancel)) } })
}
