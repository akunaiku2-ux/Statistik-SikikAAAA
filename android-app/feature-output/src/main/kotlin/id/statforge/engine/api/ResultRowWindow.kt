package id.statforge.engine.api

/** Row interval for a result table; arithmetic remains safe for large advertised counts. */
fun resultRowWindow(totalRows: Int, page: Int, pageSize: Int = 50): IntRange? {
    require(totalRows >= 0 && page >= 0 && pageSize > 0)
    if (totalRows == 0) {
        require(page == 0)
        return null
    }
    val start = page.toLong() * pageSize
    require(start < totalRows)
    val endExclusive = minOf(start + pageSize, totalRows.toLong())
    return start.toInt() until endExclusive.toInt()
}
