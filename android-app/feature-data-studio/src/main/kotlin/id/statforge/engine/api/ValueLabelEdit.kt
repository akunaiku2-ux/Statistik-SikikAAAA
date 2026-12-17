package id.statforge.engine.api

/** Add one exact text key; never replace or reinterpret existing engine-provided labels. */
fun appendValueLabel(existing: Map<String, String>, code: String, label: String): Map<String, String>? {
    if (existing.size >= 1024 || code.isEmpty() || code.length > 120 || label.isBlank() || label.length > 1024) return null
    if (!Charsets.UTF_8.newEncoder().canEncode(code) || !Charsets.UTF_8.newEncoder().canEncode(label) || code in existing) return null
    return existing + (code to label)
}
