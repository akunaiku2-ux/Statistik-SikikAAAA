package id.statforge.engine.api

/** Preserve catalog-provided suitability order; never offer planned or unselectable methods. */
fun recommendedSampleMethods(sample: SampleDataset?, methods: List<Method>): List<Method> {
    if (sample == null) return emptyList()
    val byId = methods.associateBy { it.id }
    return sample.suitableFor.distinct().mapNotNull { id ->
        byId[id]?.takeIf { it.status == "implemented" && it.profilesSupported.isNotEmpty() }
    }
}
