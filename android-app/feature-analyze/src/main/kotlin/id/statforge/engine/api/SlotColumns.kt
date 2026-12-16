package id.statforge.engine.api

const val SLOT_COLUMN_PAGE_SIZE = 30

/** Type-guarded matches retain dataset order; a search never alters assigned roles. */
fun matchingSlotColumns(columns: List<DatasetColumn>, slot: MethodSlot, search: String): List<DatasetColumn> {
    val query = search.trim()
    return columns.filter { column ->
        column.measure in slot.accepts.measures && column.dtype in slot.accepts.dtypes &&
            (query.isEmpty() || column.name.contains(query, ignoreCase = true) || column.label?.contains(query, ignoreCase = true) == true)
    }
}

/** Restored page indices are clamped, including when the dataset or filter shrinks. */
fun slotColumnRange(count: Int, page: Int, pageSize: Int = SLOT_COLUMN_PAGE_SIZE): IntRange? {
    require(count >= 0 && pageSize > 0)
    if (count == 0) return null
    val safePage = page.coerceIn(0, (count - 1) / pageSize)
    val start = safePage * pageSize
    val end = start + minOf(pageSize, count - start)
    return start until end
}

/** Refuse unknown/incompatible columns and overfilling; removing an existing selection remains possible. */
fun toggleSlotColumn(form: AnalysisForm, slotKey: String, columnName: String): AnalysisForm {
    val slot = form.method.slots.firstOrNull { it.key == slotKey } ?: return form
    val assigned = form.roles[slotKey].orEmpty()
    if (columnName in assigned) return form.copy(roles = form.roles + (slotKey to (assigned - columnName)))
    val column = form.dataset.columns.firstOrNull { it.name == columnName } ?: return form
    if (column.dtype !in slot.accepts.dtypes || column.measure !in slot.accepts.measures || assigned.size >= slot.max) return form
    return form.copy(roles = form.roles + (slotKey to (assigned + columnName)))
}
