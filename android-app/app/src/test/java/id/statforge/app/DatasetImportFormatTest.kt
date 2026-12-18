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

    @Test fun unsupportedCodecNeverEntersCopyOrEngineBranch() {
        var copies = 0
        var engineOpens = 0
        val result = runCatching {
            withDatasetImportFormat("survey.sav", unsupported = { throw UnsupportedOperationException("unsupported") }) {
                copies++
                engineOpens++
                it
            }
        }
        assertTrue(result.exceptionOrNull() is UnsupportedOperationException)
        assertEquals(0, copies)
        assertEquals(0, engineOpens)
    }

    @Test fun supportedCodecRunsImportBranchWithCanonicalFormat() {
        val copiedFormats = mutableListOf<String>()
        val format = withDatasetImportFormat("Survey.CSV", unsupported = { error("unexpected rejection") }) {
            copiedFormats += it
            it
        }
        assertEquals("csv", format)
        assertEquals(listOf("csv"), copiedFormats)
    }
}
