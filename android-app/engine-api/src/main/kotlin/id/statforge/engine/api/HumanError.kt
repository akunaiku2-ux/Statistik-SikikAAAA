package id.statforge.engine.api

/** UI-safe error payload. Never use exception.message or raw engine JSON as user-facing text. */
data class HumanError(val message: String, val actions: List<SuggestedAction>)

fun safeEngineMessage(message: String?, indonesian: Boolean): String {
    val fallback = if (indonesian) "Operasi tidak dapat diselesaikan. Silakan coba lagi." else "The operation could not be completed. Please try again."
    return message?.takeIf {
        it.isNotBlank() && !it.contains("panicked at", ignoreCase = true) &&
            !it.contains("SingularMatrixError", ignoreCase = true)
    } ?: fallback
}

fun humanizeEngineError(error: Throwable, indonesian: Boolean): HumanError {
    val parsed = if (error is EngineException) runCatching { ContractJson.error(error.errorJson) }.getOrNull() else null
    val message = if (indonesian) parsed?.messageId else parsed?.messageEn
    return HumanError(safeEngineMessage(message, indonesian), parsed?.suggestedActions.orEmpty())
}
