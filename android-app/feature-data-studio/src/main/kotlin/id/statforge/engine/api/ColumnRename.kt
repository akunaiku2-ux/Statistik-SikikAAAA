package id.statforge.engine.api

/** The UI never silently trims or replaces a column name. */
fun isValidColumnRename(current: String, proposed: String, existing: Collection<String>): Boolean =
    proposed.isNotBlank() && proposed == proposed.trim() && proposed.length <= 120 &&
        Charsets.UTF_8.newEncoder().canEncode(proposed) && proposed != current && proposed !in existing
