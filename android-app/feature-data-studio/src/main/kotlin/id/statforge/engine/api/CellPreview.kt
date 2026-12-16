package id.statforge.engine.api

/** Bounds text shown in a dialog without breaking a UTF-16 surrogate pair. */
data class CellPreview(val text: String, val truncated: Boolean)

fun cellPreview(value: String, limit: Int = 4096): CellPreview {
    require(limit > 0)
    if (value.length <= limit) return CellPreview(value, false)
    val end = if (value[limit - 1].isHighSurrogate() && value[limit].isLowSurrogate()) limit - 1 else limit
    return CellPreview(value.substring(0, end), true)
}
