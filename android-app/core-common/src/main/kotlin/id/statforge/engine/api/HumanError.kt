package id.statforge.engine.api

/** UI-safe error payload. Never use exception.message or raw engine JSON as user-facing text. */
data class HumanError(val message: String, val actions: List<SuggestedAction>)

private val stackFrame = Regex("(?m)^\\s*at\\s+[\\w.$]+\\([^\\n]*\\)")
private val technicalType = Regex("\\b(?:[a-zA-Z_$][\\w$]*\\.)*[A-Z][\\w$]*(?:Exception|Error|Panic)\\b")
private val unixPath = Regex("(?:^|[\\s(:])/(?:[^\\s/]+/)+[^\\s]*")
private val windowsPath = Regex("\\b[A-Za-z]:\\\\[^\\s]+")
private val messageKey = Regex("^[a-z][a-z0-9]*(?:[._][a-z0-9]+)+$")

fun safeEngineMessage(message: String?, indonesian: Boolean): String {
    val fallback = if (indonesian) "Operasi tidak dapat diselesaikan. Silakan coba lagi." else "The operation could not be completed. Please try again."
    return message?.takeIf {
        val text = it.trim()
        text.isNotEmpty() && text.length <= 1_000 && !text.startsWith("{") && !text.startsWith("[") &&
            text.none { ch -> ch.isISOControl() && ch != '\n' && ch != '\t' } &&
            !text.contains("panicked at", ignoreCase = true) &&
            !text.contains("SingularMatrixError", ignoreCase = true) &&
            !text.contains("stack backtrace", ignoreCase = true) &&
            !stackFrame.containsMatchIn(text) && !technicalType.containsMatchIn(text) &&
            !unixPath.containsMatchIn(text) && !windowsPath.containsMatchIn(text) && !messageKey.matches(text)
    } ?: fallback
}

fun humanizeEngineError(error: Throwable, indonesian: Boolean): HumanError {
    val parsed = if (error is EngineException) runCatching { ContractJson.error(error.errorJson) }.getOrNull() else null
    val message = if (indonesian) parsed?.messageId else parsed?.messageEn
    return HumanError(safeEngineMessage(message, indonesian), parsed?.suggestedActions.orEmpty())
}
