package id.statforge.engine.api

import kotlinx.serialization.json.JsonPrimitive
import kotlinx.serialization.json.intOrNull

const val MAX_SPLIT_COLUMNS = 8
val SUPPORTED_SPLIT_DTYPES = setOf("f64", "i64", "str", "bool", "date", "datetime")

/** Resolve existing engine indices without guessing when a response is malformed or ambiguous. */
fun currentSplitNames(dataset: DatasetInfo): List<String>? {
    if (dataset.splitColumns.size > MAX_SPLIT_COLUMNS) return null
    val names = dataset.splitColumns.map { raw ->
        val number = raw as? JsonPrimitive ?: return null
        val index = number.takeUnless { it.isString }?.intOrNull?.takeIf { it >= 0 } ?: return null
        val column = dataset.columns.singleOrNull { it.index == index } ?: return null
        if (!validSplitName(dataset, column.name)) return null
        column.name
    }
    return names.takeIf { it.distinct().size == it.size }
}

fun validSplitName(dataset: DatasetInfo, name: String): Boolean {
    if (name.isBlank() || name.length > 4096 || !Charsets.UTF_8.newEncoder().canEncode(name)) return false
    val column = dataset.columns.singleOrNull { it.name == name } ?: return false
    return column.dtype in SUPPORTED_SPLIT_DTYPES && column.index >= 0 && dataset.columns.count { it.index == column.index } == 1
}

fun validSplitNames(dataset: DatasetInfo, names: List<String>): Boolean =
    names.size <= MAX_SPLIT_COLUMNS && names.distinct().size == names.size && names.all { validSplitName(dataset, it) }
