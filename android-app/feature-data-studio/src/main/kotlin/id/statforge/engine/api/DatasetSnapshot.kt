package id.statforge.engine.api

/** SAF callbacks may return after navigation or recreation; never export a different revision. */
fun datasetSnapshotMatches(dataset: DatasetInfo?, expectedId: String?, expectedRevision: Long?): Boolean =
    dataset != null && expectedId != null && expectedRevision != null &&
        dataset.datasetId == expectedId && dataset.revision == expectedRevision
