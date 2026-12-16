package id.statforge.engine.api

import org.junit.Assert.*
import org.junit.Test

class SampleRecommendationsTest {
    private val catalog = ContractJson.methods("""{"contract":"1.0","methods":[{"id":"m1","tier":"general","family":"x","title_id":"Satu","title_en":"One","description_id":"","description_en":"","status":"implemented","profiles_supported":["neutral"],"slots":[],"options":[]},{"id":"m2","tier":"general","family":"x","title_id":"Dua","title_en":"Two","description_id":"","description_en":"","status":"planned","profiles_supported":["neutral"],"slots":[],"options":[]},{"id":"m3","tier":"general","family":"x","title_id":"Tiga","title_en":"Three","description_id":"","description_en":"","status":"implemented","profiles_supported":["neutral"],"slots":[],"options":[]}]}""").methods
    private val sample = SampleDataset("s", "S", "S", "", "", listOf("m3", "m2", "m1", "missing", "m3"))
    @Test fun respectsSuggestionsAndFiltersPlannedOrMissingMethods() {
        assertEquals(listOf("m3", "m1"), recommendedSampleMethods(sample, catalog).map { it.id })
        assertTrue(recommendedSampleMethods(null, catalog).isEmpty())
        assertTrue(recommendedSampleMethods(sample, emptyList()).isEmpty())
    }
    @Test fun methodRequiresAnImplementedStatusAndAProfile() {
        val available = catalog.first()
        assertTrue(isMethodSelectable(available))
        assertFalse(isMethodSelectable(available.copy(status = "planned")))
        assertFalse(isMethodSelectable(available.copy(profilesSupported = emptyList())))
        assertTrue(recommendedSampleMethods(sample, listOf(available.copy(profilesSupported = emptyList()))).isEmpty())
    }

}
