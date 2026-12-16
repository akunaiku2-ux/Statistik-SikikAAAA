package id.statforge.engine.api

/** A bounded cache keyed by revision, page, and requested columns. Not thread-safe. */
class WindowPaging(private val pageSize: Int = 100, private val maxPages: Int = 8) {
    init { require(pageSize > 0); require(maxPages > 0) }

    private data class Key(val datasetId: String, val revision: Long, val offset: Long, val columns: List<Int>)
    private val cache = object : LinkedHashMap<Key, RowsWindow>(16, 0.75f, true) {
        override fun removeEldestEntry(eldest: MutableMap.MutableEntry<Key, RowsWindow>?): Boolean = size > maxPages
    }

    /** Call on an IO/Default dispatcher; never call the synchronous engine on the UI thread. */
    fun page(session: EngineSession, dataset: DatasetInfo, row: Long, columnIndices: List<Int>): RowsWindow {
        require(row >= 0 && row < dataset.rowCount) { "Row outside dataset" }
        require(columnIndices.distinct().size == columnIndices.size) { "Duplicate column indices" }
        val available = dataset.columns.map { it.index }.toSet()
        require(columnIndices.all { it in available }) { "Unknown column index" }
        val offset = row - row % pageSize
        val key = Key(dataset.datasetId, dataset.revision, offset, columnIndices.toList())
        cache[key]?.let { return it }
        val response = ContractJson.rows(session.datasetRows(dataset.datasetId, offset, pageSize, columnIndices.toIntArray()))
        require(response.datasetId == dataset.datasetId && response.revision == dataset.revision && response.offset == offset) {
            "Dataset window is stale or mismatched"
        }
        require(response.rowCount in 1..pageSize && response.rowCount.toLong() <= dataset.rowCount - offset &&
            row - offset < response.rowCount) { "Invalid row count" }
        val actualColumns = response.columns.map { it.index }
        require(actualColumns.size == columnIndices.size && actualColumns.toSet() == columnIndices.toSet()) { "Unexpected columns" }
        require(response.columns.all { it.values.size == response.rowCount && it.userMissingFlags.size == response.rowCount }) { "Invalid column lengths" }
        val expectedNames = dataset.columns.associate { it.index to it.name }
        require(response.columns.all { it.name == expectedNames[it.index] }) { "Column names do not match dataset metadata" }
        val byIndex = response.columns.associateBy { it.index }
        val ordered = response.copy(columns = columnIndices.map { requireNotNull(byIndex[it]) })
        cache[key] = ordered
        return ordered
    }

    fun clear() = cache.clear()
}
