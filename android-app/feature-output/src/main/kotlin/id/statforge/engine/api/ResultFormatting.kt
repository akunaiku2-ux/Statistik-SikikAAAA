package id.statforge.engine.api

import java.math.RoundingMode
import java.text.NumberFormat
import java.util.Locale
import kotlinx.serialization.json.JsonElement
import kotlinx.serialization.json.JsonNull
import kotlinx.serialization.json.JsonPrimitive

/** Formats only finite JSON numbers; strings and unknown formats are left unchanged. */
fun formatResultCell(value: JsonElement?, format: String?, decimals: Int?, locale: Locale, unsupported: String = "—"): String {
    if (value == null || value is JsonNull) return "—"
    val primitive = value as? JsonPrimitive ?: return unsupported
    if (primitive.isString || format !in setOf("num", "int", "p")) return primitive.content
    // Bound parsing as well as formatting: a malicious JSON number must not require
    // unbounded BigDecimal work or silently underflow to a fabricated zero.
    if (primitive.content.length > 128) return unsupported
    val finite = primitive.content.toDoubleOrNull()?.takeIf { it.isFinite() } ?: return unsupported
    val number = primitive.content.toBigDecimalOrNull() ?: return unsupported
    if (finite == 0.0 && number.signum() != 0) return unsupported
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
