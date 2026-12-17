package id.statforge.bridge

import id.statforge.engine.api.EngineException
import id.statforge.engine.api.EngineGateway
import id.statforge.engine.api.EngineJob
import id.statforge.engine.api.EngineSession

/** Thin synchronous adapter. Call from a background thread and close sessions and jobs. */
class NativeEngineGateway : EngineGateway {
    override fun engineInfo(): String = nativeCall { id.statforge.bridge.engineInfo() }
    override fun listMethods(): String = nativeCall { id.statforge.bridge.listMethods() }
    override fun listSampleDatasets(): String = nativeCall { id.statforge.bridge.listSampleDatasets() }
    override fun newSession(): EngineSession = nativeCall { NativeSession(id.statforge.bridge.newSession()) }
}

internal inline fun <T> nativeCall(block: () -> T): T = try {
    block()
} catch (error: BridgeException.Json) {
    throw EngineException(error.errorJson)
}

private fun invalidNumber(): Nothing = throw EngineException(
    """{"code":"E_INVALID_REQUEST","message_id":"invalid_request","message_en":"Negative index or limit","suggested_actions":[],"details":{},"technical":""}"""
)

internal fun checkedIndex(value: Int): UInt = if (value < 0) invalidNumber() else value.toUInt()
internal fun checkedOffset(value: Long): ULong = if (value < 0) invalidNumber() else value.toULong()

private class NativeSession(private val session: Session) : EngineSession {
    override fun datasetOpen(path: String, format: String, optionsJson: String): String =
        nativeCall { session.datasetOpen(path, format, optionsJson) }
    override fun loadSampleDataset(sampleId: String): String = nativeCall { session.loadSampleDataset(sampleId) }
    override fun datasetRows(datasetId: String, offset: Long, limit: Int, cols: IntArray): String =
        nativeCall { session.datasetRows(datasetId, checkedOffset(offset), checkedIndex(limit), cols.map(::checkedIndex)) }
    override fun datasetColumnProfile(datasetId: String, col: Int): String =
        nativeCall { session.datasetColumnProfile(datasetId, checkedIndex(col)) }
    override fun datasetApply(datasetId: String, opJson: String): String = nativeCall { session.datasetApply(datasetId, opJson) }
    override fun datasetUndo(datasetId: String): String = nativeCall { session.datasetUndo(datasetId) }
    override fun datasetRedo(datasetId: String): String = nativeCall { session.datasetRedo(datasetId) }
    override fun datasetSave(datasetId: String, path: String, format: String): String = nativeCall { session.datasetSave(datasetId, path, format) }
    override fun validateRequest(requestJson: String): String = nativeCall { session.validateRequest(requestJson) }
    override fun runMethod(requestJson: String): EngineJob = nativeCall { NativeJob(session.runMethod(requestJson)) }
    override fun runScript(language: String, source: String, datasetId: String?): EngineJob =
        nativeCall { NativeJob(session.runScript(language, source, datasetId)) }
    override fun modelImport(path: String, format: String): String = nativeCall { session.modelImport(path, format) }
    override fun projectSave(path: String, projectJson: String): String = nativeCall { session.projectSave(path, projectJson) }
    override fun projectOpen(path: String): String = nativeCall { session.projectOpen(path) }
    override fun exportTable(tableJson: String, format: String): String = nativeCall { session.exportTable(tableJson, format) }
    override fun close() = session.close()
}

private class NativeJob(private val job: Job) : EngineJob {
    override fun poll(): String = nativeCall { job.poll() }
    override fun cancel() = nativeCall { job.cancel() }
    override fun close() = job.close()
}
