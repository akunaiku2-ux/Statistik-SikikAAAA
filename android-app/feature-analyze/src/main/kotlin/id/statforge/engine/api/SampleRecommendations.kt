package id.statforge.engine.api

/** A method without a supported profile cannot produce a valid request. */
fun isMethodSelectable(method: Method): Boolean = method.status == "implemented" && method.profilesSupported.isNotEmpty()

/** Preserve catalog-provided suitability order; never offer planned or unselectable methods. */
fun recommendedSampleMethods(sample: SampleDataset?, methods: List<Method>): List<Method> {
    if (sample == null) return emptyList()
    val byId = methods.associateBy { it.id }
    return sample.suitableFor.distinct().mapNotNull { id ->
        byId[id]?.takeIf { isMethodSelectable(it) }
    }
}
