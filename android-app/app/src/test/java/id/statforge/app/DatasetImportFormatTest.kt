package id.statforge.app

import org.junit.Assert.*
import org.junit.Test

class DatasetImportFormatTest {
    @Test fun acceptsOnlyIntegratedDatasetCodecsRegardlessOfCase() {
        assertEquals("csv", datasetImportFormat("Survey.CSV"))
        assertEquals("tsv", datasetImportFormat("household.v1.TsV"))
        listOf("dataset.sav", "dataset.zsav", "dataset.dta", "dataset.parquet", "project.sforge", "data", "data.csv.bak", "data.").forEach {
            assertNull(datasetImportFormat(it))
        }
    }
}
