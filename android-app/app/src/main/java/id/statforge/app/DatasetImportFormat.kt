package id.statforge.app

import java.util.Locale

/** Formats implemented by the currently integrated dataset_open contract, not project_open. */
internal fun datasetImportFormat(displayName: String): String? {
    val extension = displayName.substringAfterLast('.', "").lowercase(Locale.ROOT)
    return extension.takeIf { it == "csv" || it == "tsv" }
}

/** Keep all file copying and engine mutation inside the supported-format branch. */
internal inline fun <T> withDatasetImportFormat(
    displayName: String,
    unsupported: () -> Nothing,
    open: (format: String) -> T,
): T {
    val format = datasetImportFormat(displayName) ?: return unsupported()
    return open(format)
}
