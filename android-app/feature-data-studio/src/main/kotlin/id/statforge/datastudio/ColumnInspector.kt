package id.statforge.datastudio

import androidx.compose.foundation.Canvas
import androidx.compose.foundation.layout.*
import androidx.compose.foundation.rememberScrollState
import androidx.compose.foundation.verticalScroll
import androidx.compose.material3.ExperimentalMaterial3Api
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.ModalBottomSheet
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.ui.Modifier
import androidx.compose.ui.geometry.Offset
import androidx.compose.ui.res.stringResource
import androidx.compose.ui.semantics.contentDescription
import androidx.compose.ui.semantics.semantics
import androidx.compose.ui.unit.dp
import id.statforge.engine.api.ColumnProfile
import id.statforge.engine.api.DatasetColumn
import id.statforge.feature.data.studio.R

/** Read-only inspector for fields returned by the engine. */
@OptIn(ExperimentalMaterial3Api::class)
@Composable
fun ColumnInspector(column: DatasetColumn, profile: ColumnProfile, onDismiss: () -> Unit) {
    val primary = MaterialTheme.colorScheme.primary
    val chartDescription = stringResource(R.string.distribution_description)
    ModalBottomSheet(onDismissRequest = onDismiss) {
        Column(Modifier.fillMaxWidth().verticalScroll(rememberScrollState()).padding(horizontal = 24.dp).padding(bottom = 32.dp), verticalArrangement = Arrangement.spacedBy(8.dp)) {
            Text(column.label?.takeIf { it.isNotBlank() } ?: column.name, style = MaterialTheme.typography.headlineSmall)
            Text("${column.name} · ${column.dtype} · ${column.measure}", style = MaterialTheme.typography.bodyMedium)
            profile.missingCount?.let { Text(stringResource(R.string.missing_count, it)) }
            profile.uniqueCount?.let { Text(stringResource(R.string.unique_count, it)) }
            if (profile.unsupportedSparkline) {
                Text(stringResource(R.string.distribution_unsupported), color = MaterialTheme.colorScheme.error)
            }
            if (profile.sparkline.isNotEmpty()) {
                Text(stringResource(R.string.distribution), style = MaterialTheme.typography.titleMedium)
                Canvas(Modifier.fillMaxWidth().height(72.dp).semantics { contentDescription = chartDescription }) {
                    val maximum = profile.sparkline.maxOrNull() ?: 0.0
                    val width = size.width / profile.sparkline.size
                    if (maximum > 0) profile.sparkline.forEachIndexed { index, value ->
                        val height = (value / maximum).toFloat() * size.height
                        drawLine(primary, Offset((index + 0.5f) * width, size.height), Offset((index + 0.5f) * width, size.height - height), strokeWidth = (width * 0.7f).coerceAtLeast(1f))
                    }
                }
            }
            if (profile.stats.isNotEmpty()) {
                Text(stringResource(R.string.statistics), style = MaterialTheme.typography.titleMedium)
                profile.stats.forEach { (name, value) -> Text("$name: $value") }
            }
        }
    }
}
