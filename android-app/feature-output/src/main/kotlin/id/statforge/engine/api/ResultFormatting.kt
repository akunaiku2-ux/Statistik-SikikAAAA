package id.statforge.engine.api

import java.math.RoundingMode
import java.text.NumberFormat
import java.util.Locale
import kotlinx.serialization.json.JsonElement
import kotlinx.serialization.json.JsonNull
import kotlinx.serialization.json.JsonPrimitive

/** Match the displayable numeric subset without rounding or fabricating zero. */
internal fun isRepresentableResultNumber(value: JsonPrimitive): Boolean {
    if (value.isString || value.content.length > 128) return false
    val finite = value.content.toDoubleOrNull()?.takeIf { it.isFinite() } ?: return false
    return finite != 0.0 || value.content.toBigDecimalOrNull()?.signum() == 0
}

internal fun representableResultNumber(value: JsonPrimitive): java.math.BigDecimal? =
    if (isRepresentableResultNumber(value)) value.content.toBigDecimalOrNull() else null

/** Formats only finite JSON numbers; strings and unknown formats are left unchanged. */
fun formatResultCell(value: JsonElement?, format: String?, decimals: Int?, locale: Locale, unsupported: String = "—"): String {
    if (value == null || value is JsonNull) return "—"
    val primitive = value as? JsonPrimitive ?: return unsupported
    if (primitive.isString || format !in setOf("num", "int", "p")) return primitive.content
    val number = representableResultNumber(primitive) ?: return unsupported
    val digits = when (format) { "int" -> 0; "p" -> (decimals ?: 3).coerceIn(1, 12); else -> (decimals ?: 2).coerceIn(0, 12) }
    if (format == "p" && (number.signum() < 0 || number > java.math.BigDecimal.ONE)) return primitive.content
    val formatter = NumberFormat.getNumberInstance(locale).apply {
        isGroupingUsed = false
        minimumFractionDigits = digits
        maximumFractionDigits = digits
        roundingMode = RoundingMode.HALF_UP
    }
    val threshold = java.math.BigDecimal.ONE.movePointLeft(digits)
    if (format == "p" && number < threshold) return "< " + formatter.format(threshold).removePrefix("0")
    val formatted = formatter.format(number)
    return if (format == "p" && number < java.math.BigDecimal.ONE) formatted.removePrefix("0") else formatted
}
