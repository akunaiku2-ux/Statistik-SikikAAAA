package id.statforge.engine.api

/** Preserve engine ordering inside each tier/family while making catalog structure explicit. */
data class MethodCatalogGroup(val tier: String, val family: String, val methods: List<Method>)

/** Search IDs and both localized titles so switching language does not hide a known method. */
fun filterMethodCatalog(methods: List<Method>, query: String): List<MethodCatalogGroup> {
    val needle = query.trim()
    return methods.asSequence()
        .filter { method ->
            needle.isEmpty() || listOf(method.id, method.tier, method.family, method.titleId, method.titleEn)
                .any { it.contains(needle, ignoreCase = true) }
        }
        .groupBy { it.tier to it.family }
        .map { (key, members) -> MethodCatalogGroup(key.first, key.second, members) }
}
