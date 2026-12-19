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

    @Test fun unsupportedCodecsNeverEnterCopyOrEngineBranch() {
        var copies = 0
        var engineOpens = 0
        listOf("survey.sav", "survey.zsav", "survey.dta", "survey.parquet", "project.sforge", "survey.csv.bak", "survey.").forEach { name ->
            val result = runCatching {
                withDatasetImportFormat(name, unsupported = { throw UnsupportedOperationException("unsupported") }) {
                    copies++
                    engineOpens++
                    it
                }
            }
            assertTrue("Expected unsupported format: $name", result.exceptionOrNull() is UnsupportedOperationException)
        }
        assertEquals(0, copies)
        assertEquals(0, engineOpens)
    }

    @Test fun supportedCodecsRunImportBranchWithCanonicalFormat() {
        val copiedFormats = mutableListOf<String>()
        listOf("Survey.CSV" to "csv", "household.TsV" to "tsv").forEach { (name, expected) ->
            val format = withDatasetImportFormat(name, unsupported = { error("unexpected rejection") }) {
                copiedFormats += it
                it
            }
            assertEquals(expected, format)
        }
        assertEquals(listOf("csv", "tsv"), copiedFormats)
    }
}
