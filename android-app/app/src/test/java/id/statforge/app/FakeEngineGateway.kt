package id.statforge.app

import id.statforge.engine.api.EngineGateway
import id.statforge.engine.api.EngineJob
import id.statforge.engine.api.EngineSession

/** Small deterministic contract fixture, exclusively for JVM tests. */
class FakeEngineGateway : EngineGateway {
    val session = FakeSession()
    override fun engineInfo() = """{"engine_version":"test","contract_version":"1.0","git_sha":"test","methods_implemented":["general.example.summary"],"methods_planned":[]}"""
    override fun listMethods() = """{"contract":"1.0","methods":[{"id":"general.example.summary","tier":"general","family":"example","title_id":"Ringkasan","title_en":"Summary","description_id":"Ringkasan data","description_en":"Data summary","status":"implemented","profiles_supported":["neutral"],"slots":[{"key":"variables","label_id":"Variabel","label_en":"Variables","accepts":{"measures":["scale"],"dtypes":["f64"]},"min":1,"max":1,"required":true}],"options":[],"references":[],"supports_canvas":false}]}"""
    override fun listSampleDatasets() = """[{"id":"sample.test","title_id":"Contoh","title_en":"Example","description_id":"Contoh uji","description_en":"Test fixture","suitable_for":["general.example.summary"]}]"""
    override fun newSession(): EngineSession = session
}

class FakeSession : EngineSession {
    @Volatile var closed = false
    var runCount = 0
    override fun loadSampleDataset(sampleId: String): String {
        require(sampleId == "sample.test")
        return """{"dataset_id":"test-dataset","name":"Example","n_rows":2,"n_cols":1,"revision":1,"can_undo":false,"can_redo":false,"filter_active":false,"weight_col":null,"split_cols":[],"columns":[{"index":0,"name":"score","label":"Score","dtype":"f64","measure":"scale","value_labels":{},"user_missing":[],"n_missing":0}]}"""
    }
    override fun datasetRows(datasetId: String, offset: Long, limit: Int, cols: IntArray): String {
        require(datasetId == "test-dataset" && offset == 0L && limit >= 2 && cols.contentEquals(intArrayOf(0)))
        return """{"dataset_id":"test-dataset","revision":1,"offset":0,"row_count":2,"columns":[{"index":0,"name":"score","values":[1,3],"user_missing_flags":[false,false]}]}"""
    }
    override fun validateRequest(requestJson: String) = """{"ok":true,"issues":[]}"""
    override fun runMethod(requestJson: String): EngineJob { runCount++; return FakeJob() }
    override fun close() { closed = true }
    override fun datasetOpen(path: String, format: String, optionsJson: String): String = error("Not used by this test fixture")
    override fun datasetColumnProfile(datasetId: String, col: Int): String {
        require(datasetId == "test-dataset" && col == 0)
        return """{"missing_count":0,"n_unique":2,"stats":{"mean":2.0},"sparkline_bins":[1,1]}"""
    }
    override fun datasetApply(datasetId: String, opJson: String): String = error("Not used by this test fixture")
    override fun datasetUndo(datasetId: String): String = error("Not used by this test fixture")
    override fun datasetRedo(datasetId: String): String = error("Not used by this test fixture")
    override fun datasetSave(datasetId: String, path: String, format: String): String = error("Not used by this test fixture")
    override fun runScript(language: String, source: String, datasetId: String?): EngineJob = error("Not used by this test fixture")
    override fun modelImport(path: String, format: String): String = error("Not used by this test fixture")
    override fun projectSave(path: String, projectJson: String): String = error("Not used by this test fixture")
    override fun projectOpen(path: String): String = error("Not used by this test fixture")
    override fun exportTable(tableJson: String, format: String): String {
        require(format == "csv")
        return """{"format":"csv","content":"mean\n2.0\n"}"""
    }
}

class FakeJob : EngineJob {
    private var cancelled = false
    override fun poll(): String = if (cancelled) """{"state":"cancelled","progress":0,"stage":"cancelled"}""" else """{"state":"succeeded","progress":100,"stage":"done","result":{"contract":"1.0","method_id":"general.example.summary","profile":"neutral","seed":0,"engine_version":"test","options_effective":{},"warnings":[],"blocks":[{"type":"table","id":"summary","title":"Summary","columns":[{"key":"mean","label":"Mean","align":"right","format":"num","decimals":2}],"rows":[[2.0]],"notes":[]}],"references":[]}}"""
    override fun cancel() { cancelled = true }
    override fun close() = Unit
}
