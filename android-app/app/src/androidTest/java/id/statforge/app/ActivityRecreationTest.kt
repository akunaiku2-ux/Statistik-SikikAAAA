package id.statforge.app

import androidx.lifecycle.ViewModelProvider
import androidx.test.core.app.ActivityScenario
import androidx.test.ext.junit.runners.AndroidJUnit4
import org.junit.Assert.assertEquals
import org.junit.Assert.assertNotSame
import org.junit.Assert.assertSame
import org.junit.Test
import org.junit.runner.RunWith

/** Real activity recreation, distinct from Compose's simulated saveable-state restore. */
@RunWith(AndroidJUnit4::class)
class ActivityRecreationTest {
    @Test fun retainsControllerAndWorkspaceAcrossActivityRecreation() {
        ActivityScenario.launch(MainActivity::class.java).use { scenario ->
            lateinit var firstActivity: MainActivity
            lateinit var firstViewModel: WorkspaceViewModel
            lateinit var firstController: WorkspaceController
            scenario.onActivity { activity ->
                firstActivity = activity
                firstViewModel = ViewModelProvider(activity)[WorkspaceViewModel::class.java]
                firstController = firstViewModel.controller(false)
                firstController.navigate(Workspace.Canvas)
            }
            scenario.recreate()
            scenario.onActivity { activity ->
                val restoredViewModel = ViewModelProvider(activity)[WorkspaceViewModel::class.java]
                assertNotSame(firstActivity, activity)
                assertSame(firstViewModel, restoredViewModel)
                assertSame(firstController, restoredViewModel.controller(false))
                assertEquals(Workspace.Canvas, firstController.state.value.workspace)
            }
        }
    }
}
