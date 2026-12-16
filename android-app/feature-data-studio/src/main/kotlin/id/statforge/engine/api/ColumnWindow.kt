package id.statforge.engine.api

/** Limit each engine request and grid window even for very wide datasets. */
const val COLUMN_WINDOW_SIZE = 10

fun columnWindow(columns: List<DatasetColumn>, offset: Int): List<DatasetColumn> {
    require(offset >= 0 && offset % COLUMN_WINDOW_SIZE == 0)
    require(offset < columns.size || (offset == 0 && columns.isEmpty()))
    return columns.subList(offset, offset + minOf(COLUMN_WINDOW_SIZE, columns.size - offset))
}
