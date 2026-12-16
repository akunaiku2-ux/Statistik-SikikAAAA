package id.statforge.app

import androidx.lifecycle.ViewModel

/** Retains the engine session across configuration changes, not process death. */
class WorkspaceViewModel : ViewModel() {
    private var retainedController: WorkspaceController? = null

    fun controller(indonesian: Boolean): WorkspaceController = retainedController ?: WorkspaceController(indonesian).also {
        retainedController = it
        it.start()
    }

    override fun onCleared() {
        retainedController?.close()
        retainedController = null
        super.onCleared()
    }
}
