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
import androidx.compose.ui.text.input.ImeAction
import androidx.compose.ui.unit.dp
import id.statforge.engine.api.DatasetInfo
import id.statforge.engine.api.computeColumnOperation

/** Review, not an expression evaluator: CORE owns syntax and numeric semantics. */
@Composable
fun ComputeColumnDialog(dataset: DatasetInfo, busy: Boolean, onDismiss: () -> Unit, onReview: (String, String) -> Unit) {
    var name by remember(dataset) { mutableStateOf("") }
    var expression by remember(dataset) { mutableStateOf("") }
    val valid = remember(dataset, name, expression) { computeColumnOperation(dataset, name, expression) != null }
    AlertDialog(onDismissRequest = onDismiss, title = { Text(stringResource(R.string.compute_title)) },
        text = {
            val focus = LocalFocusManager.current
            Column(Modifier.heightIn(max = 340.dp).verticalScroll(rememberScrollState()), verticalArrangement = Arrangement.spacedBy(8.dp)) {
                Text(stringResource(R.string.compute_help), style = MaterialTheme.typography.bodySmall)
                Text(stringResource(R.string.compute_limitations), style = MaterialTheme.typography.bodySmall)
                OutlinedTextField(value = name, onValueChange = { if (it.length <= 120) name = it },
                    label = { Text(stringResource(R.string.compute_name)) }, enabled = !busy, singleLine = true,
                    modifier = Modifier.fillMaxWidth().testTag("compute_name"))
                OutlinedTextField(value = expression, onValueChange = { if (it.length <= 4096) expression = it },
                    label = { Text(stringResource(R.string.compute_expression)) }, enabled = !busy,
                    keyboardOptions = KeyboardOptions(imeAction = ImeAction.Done),
                    keyboardActions = KeyboardActions(onDone = { focus.clearFocus() }),
                    modifier = Modifier.fillMaxWidth().testTag("compute_expression"))
                if (!valid) Text(stringResource(R.string.compute_invalid), style = MaterialTheme.typography.bodySmall)
            }
        },
        confirmButton = { TextButton(onClick = { onReview(name, expression) }, enabled = !busy && valid,
            modifier = Modifier.testTag("compute_review")) { Text(stringResource(R.string.split_review)) } },
        dismissButton = { TextButton(onClick = onDismiss, modifier = Modifier.testTag("compute_cancel")) { Text(stringResource(R.string.cancel)) } })
}
