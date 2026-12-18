package id.statforge.app

import java.util.Locale

/** Formats implemented by the currently integrated dataset_open contract, not project_open. */
internal fun datasetImportFormat(displayName: String): String? {
    val extension = displayName.substringAfterLast('.', "").lowercase(Locale.ROOT)
    return extension.takeIf { it == "csv" || it == "tsv" }
}
