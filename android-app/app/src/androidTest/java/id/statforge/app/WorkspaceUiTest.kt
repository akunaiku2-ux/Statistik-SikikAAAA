package id.statforge.app

import androidx.compose.runtime.collectAsState
import androidx.compose.runtime.getValue
import androidx.compose.ui.test.assertExists
import androidx.compose.ui.test.assertIsEnabled
import androidx.compose.ui.test.junit4.createComposeRule
import androidx.compose.ui.test.onNodeWithTag
import androidx.compose.ui.test.performClick
import androidx.compose.ui.test.performScrollTo
import androidx.test.ext.junit.runners.AndroidJUnit4
import org.junit.Rule
import org.junit.Test
import org.junit.runner.RunWith

/** Device tests use the shared test-only gateway; production never installs a fake engine. */
@RunWith(AndroidJUnit4::class)
class WorkspaceUiTest {
    @get:Rule val compose = createComposeRule()

    @Test fun sampleToResultAndAllWorkspaces() {
        val gateway = FakeEngineGateway()
        val controller = WorkspaceController(indonesian = false) { gateway }
        try {
            compose.setContent {
                val state by controller.state.collectAsState()
                StatForgeTheme { StatForgeScreen(state, controller, indonesian = false) }
            }
            compose.runOnIdle { controller.start() }
            compose.waitUntil(10_000) { controller.state.value.connection == Connection.Ready && !controller.state.value.busy }

            // Verify the four top-level destinations before navigating into the analysis flow.
            listOf(Workspace.Canvas, Workspace.Output, Workspace.Analyze, Workspace.Data).forEach { workspace ->
                compose.onNodeWithTag("workspace_${workspace.name}").performClick()
                compose.waitUntil(5_000) { controller.state.value.workspace == workspace }
            }
            compose.onNodeWithTag("sample_sample.test").performClick()
            compose.waitUntil(10_000) { controller.state.value.dataset != null && !controller.state.value.busy }
            compose.onNodeWithTag("workspace_Analyze").performClick()
            compose.onNodeWithTag("method_general.example.summary").performClick()
            compose.onNodeWithTag("slot_variables_0").performScrollTo().performClick()
            compose.waitUntil(10_000) { controller.state.value.validation?.ok == true && !controller.state.value.validating }
            compose.onNodeWithTag("run_analysis").performScrollTo().assertIsEnabled().performClick()
            compose.waitUntil(10_000) { controller.state.value.workspace == Workspace.Output && controller.state.value.result != null && !controller.state.value.busy }
            compose.onNodeWithTag("result_block_summary").assertExists()
        } finally {
            compose.runOnIdle { controller.close() }
            compose.waitUntil(10_000) { gateway.session.closed }
        }
    }

    @Test fun missingBridgeShowsAnHonestEmptyState() {
        val controller = WorkspaceController(indonesian = false) { null }
        try {
            compose.setContent {
                val state by controller.state.collectAsState()
                StatForgeTheme { StatForgeScreen(state, controller, indonesian = false) }
            }
            compose.runOnIdle { controller.start() }
            compose.waitUntil(10_000) { controller.state.value.connection == Connection.Missing && !controller.state.value.busy }
            compose.onNodeWithTag("engine_missing").assertExists()
        } finally { compose.runOnIdle { controller.close() } }
    }
}
