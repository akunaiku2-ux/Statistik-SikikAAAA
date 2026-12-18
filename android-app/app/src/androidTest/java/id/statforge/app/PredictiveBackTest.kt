package id.statforge.app

import androidx.activity.BackEventCompat
import androidx.activity.ComponentActivity
import androidx.compose.runtime.collectAsState
import androidx.compose.runtime.getValue
import androidx.compose.ui.test.junit4.createAndroidComposeRule
import androidx.test.ext.junit.runners.AndroidJUnit4
import org.junit.Assert.assertEquals
import org.junit.Rule
import org.junit.Test
import org.junit.runner.RunWith

/** Exercises dispatcher gesture lifecycle, not an OEM's visual back animation. */
@RunWith(AndroidJUnit4::class)
class PredictiveBackTest {
    @get:Rule val compose = createAndroidComposeRule<ComponentActivity>()

    @Test fun cancelledGestureKeepsWorkspaceAndCompletedGestureReturnsToData() {
        val controller = WorkspaceController(false) { FakeEngineGateway() }
        try {
            compose.setContent {
                val state by controller.state.collectAsState()
                StatForgeTheme { StatForgeScreen(state, controller, false) }
            }
            compose.runOnIdle { controller.start() }
            compose.waitUntil(10_000) { controller.state.value.connection == Connection.Ready && !controller.state.value.busy }
            compose.runOnIdle { controller.navigate(Workspace.Canvas) }
            val event = BackEventCompat(0f, 0f, 0.3f, BackEventCompat.EDGE_LEFT)
            compose.runOnIdle { compose.activity.onBackPressedDispatcher.dispatchOnBackStarted(event) }
            compose.runOnIdle { compose.activity.onBackPressedDispatcher.dispatchOnBackProgressed(event) }
            compose.runOnIdle { compose.activity.onBackPressedDispatcher.dispatchOnBackCancelled() }
            compose.runOnIdle { assertEquals(Workspace.Canvas, controller.state.value.workspace) }
            compose.runOnIdle { compose.activity.onBackPressedDispatcher.dispatchOnBackStarted(event) }
            compose.runOnIdle { compose.activity.onBackPressedDispatcher.dispatchOnBackProgressed(event) }
            compose.runOnIdle { compose.activity.onBackPressedDispatcher.onBackPressed() }
            compose.waitUntil(5_000) { controller.state.value.workspace == Workspace.Data }
        } finally { compose.runOnIdle { controller.close() } }
    }
}
