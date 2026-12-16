package id.statforge.engine.api

import org.junit.Assert.*
import org.junit.Test

class DatasetSnapshotTest {
    @Test fun requiresBothDatasetIdentityAndExactRevision() {
        val data = DatasetInfo("d", "Data", 0, 0, 4, false, false, false, splitColumns = emptyList(), columns = emptyList())
        assertTrue(datasetSnapshotMatches(data, "d", 4))
        assertFalse(datasetSnapshotMatches(data, "d", 5))
        assertFalse(datasetSnapshotMatches(data, "other", 4))
        assertFalse(datasetSnapshotMatches(data, null, 4))
        assertFalse(datasetSnapshotMatches(data, "d", null))
        assertFalse(datasetSnapshotMatches(null, "d", 4))
    }
}
