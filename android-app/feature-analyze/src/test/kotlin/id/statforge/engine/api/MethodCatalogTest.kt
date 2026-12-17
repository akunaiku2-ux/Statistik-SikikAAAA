package id.statforge.engine.api

import org.junit.Assert.*
import org.junit.Test

class MethodCatalogTest {
    private fun method(id: String, tier: String, family: String, idTitle: String, enTitle: String, status: String = "implemented") =
        Method(id, tier, family, idTitle, enTitle, "", "", status, listOf("neutral"), emptyList(), emptyList())
    private val methods = listOf(
        method("general.reg.ols", "general", "regression", "Regresi linear", "Linear regression"),
        method("general.test.t", "general", "tests", "Uji t", "t test", "planned"),
        method("general.reg.future", "general", "regression", "Metode baru", "Future method", "planned"),
        method("advanced.reg", "advanced", "regression", "Lanjut", "Advanced"),
    )

    @Test fun groupsWithoutReorderingWithinTierAndFamily() {
        val groups = filterMethodCatalog(methods, "  ")
        assertEquals(listOf("general" to "regression", "general" to "tests", "advanced" to "regression"), groups.map { it.tier to it.family })
        assertEquals(listOf("general.reg.ols", "general.reg.future"), groups.first().methods.map { it.id })
        assertEquals("planned", groups[1].methods.single().status)
    }
    @Test fun searchesIdentifierBothLanguagesFamilyAndTierIgnoringCase() {
        fun ids(query: String) = filterMethodCatalog(methods, query).flatMap { it.methods }.map { it.id }
        assertEquals(listOf("general.reg.ols"), ids("  REG.OLS  "))
        assertEquals(listOf("general.reg.ols"), ids("linear regression"))
        assertEquals(listOf("general.reg.ols"), ids("REGRESI LINEAR"))
        assertEquals(listOf("general.reg.ols", "general.reg.future", "advanced.reg"), ids("regression"))
        assertEquals(listOf("advanced.reg"), ids("advanced.reg"))
        assertTrue(ids("not-a-method").isEmpty())
    }
}
