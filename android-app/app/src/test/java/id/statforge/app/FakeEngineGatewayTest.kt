package id.statforge.app

import id.statforge.engine.api.ContractJson
import id.statforge.engine.api.parseColumnProfile
import id.statforge.engine.api.decodeTableExport
import org.junit.Assert.*
import org.junit.Test

class FakeEngineGatewayTest {
    @Test fun exposesAnImplementedCatalogSampleAndResult() {
        val gateway = FakeEngineGateway()
        val method = ContractJson.methods(gateway.listMethods()).methods.single()
        assertEquals("implemented", method.status)
        val sample = ContractJson.samples(gateway.listSampleDatasets()).single()
        assertTrue(method.id in sample.suitableFor)
        val dataset = ContractJson.dataset(gateway.session.loadSampleDataset(sample.id))
        assertEquals(2L, dataset.rowCount)
        val profile = parseColumnProfile(gateway.session.datasetColumnProfile(dataset.datasetId, 0))
        assertEquals(2L, profile.uniqueCount)
        val rows = ContractJson.rows(gateway.session.datasetRows(dataset.datasetId, 0, 50, intArrayOf(0)))
        assertEquals(2, rows.rowCount)
        val result = ContractJson.job(gateway.session.runMethod("{}").poll())
        assertEquals("succeeded", result.state)
        assertEquals(1, result.result?.knownBlocks()?.size)
        val table = requireNotNull(result.result).knownBlocks().single()
        assertEquals("mean\n2.0\n", decodeTableExport(gateway.session.exportTable(table.toString(), "csv"), "csv"))
    }
}
