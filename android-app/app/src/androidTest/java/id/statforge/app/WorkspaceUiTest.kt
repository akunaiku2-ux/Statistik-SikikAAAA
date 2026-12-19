package id.statforge.app

import androidx.compose.foundation.rememberScrollState
import androidx.compose.foundation.verticalScroll
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.requiredWidth
import androidx.compose.foundation.layout.height
import androidx.compose.foundation.layout.fillMaxHeight
import androidx.compose.ui.unit.dp
import androidx.compose.ui.Modifier
import androidx.compose.material3.MaterialTheme
import androidx.compose.runtime.SideEffect
import androidx.compose.runtime.CompositionLocalProvider
import androidx.compose.ui.platform.LocalHapticFeedback
import androidx.compose.ui.platform.LocalDensity
import androidx.compose.ui.platform.LocalConfiguration
import androidx.compose.ui.platform.LocalContext
import androidx.compose.ui.platform.LocalResources
import androidx.compose.ui.platform.LocalViewConfiguration
import androidx.compose.ui.unit.Density
import androidx.compose.ui.hapticfeedback.HapticFeedback
import androidx.compose.ui.hapticfeedback.HapticFeedbackType
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.setValue
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.test.assertIsOn
import androidx.compose.ui.test.assertIsSelected
import androidx.compose.ui.test.assertIsOff
import androidx.compose.runtime.collectAsState
import androidx.compose.runtime.getValue
import androidx.compose.ui.test.assertIsDisplayed
import androidx.compose.ui.test.assert
import androidx.compose.ui.test.assertContentDescriptionEquals
import androidx.compose.ui.test.isDisplayed
import androidx.compose.ui.test.assertIsNotFocused
import androidx.compose.ui.test.hasTestTag
import androidx.compose.ui.test.hasClickAction
import androidx.compose.ui.test.onRoot
import androidx.compose.ui.test.click
import androidx.compose.ui.test.performTouchInput
import androidx.compose.ui.geometry.Offset
import androidx.compose.ui.test.performScrollToNode
import androidx.compose.ui.test.performSemanticsAction
import androidx.compose.ui.semantics.SemanticsActions
import androidx.compose.ui.semantics.SemanticsProperties
import androidx.compose.ui.semantics.LiveRegionMode
import androidx.compose.ui.test.SemanticsMatcher
import androidx.compose.ui.test.swipeLeft
import androidx.compose.ui.test.assertIsEnabled
import androidx.compose.ui.test.assertIsNotEnabled
import androidx.compose.ui.test.assertTextContains
import androidx.compose.ui.test.junit4.createComposeRule
import androidx.compose.ui.test.junit4.StateRestorationTester
import androidx.compose.ui.test.onNodeWithTag
import androidx.compose.ui.test.onAllNodesWithTag
import androidx.compose.ui.test.onNodeWithText
import androidx.compose.ui.test.onNodeWithContentDescription
import androidx.compose.ui.test.performTextInput
import androidx.compose.ui.test.performImeAction
import androidx.compose.ui.test.performTextReplacement
import androidx.compose.ui.test.performClick
import androidx.compose.ui.test.performScrollTo
import androidx.test.ext.junit.runners.AndroidJUnit4
import androidx.test.platform.app.InstrumentationRegistry
import id.statforge.canvas.ModelSketch
import id.statforge.output.ResultChart
import id.statforge.output.chartToPng
import id.statforge.output.canExportChartPng
import android.graphics.BitmapFactory
import android.net.Uri
import java.io.File
import id.statforge.datastudio.ColumnInspector
import id.statforge.engine.api.parseColumnProfile
import id.statforge.engine.api.ContractJson
import id.statforge.engine.api.MAX_SCRIPT_CHARS
import id.statforge.engine.api.DatasetInfo
import id.statforge.engine.api.EngineGateway
import id.statforge.engine.api.EngineSession
import id.statforge.engine.api.DatasetColumn
import id.statforge.engine.api.RowsWindow
import id.statforge.engine.api.WindowColumn
import kotlinx.serialization.json.Json
import kotlinx.serialization.json.jsonObject
import kotlinx.serialization.json.JsonNull
import kotlinx.serialization.json.buildJsonObject
import kotlinx.serialization.json.put
import kotlinx.serialization.json.JsonPrimitive
import org.junit.Assert.assertEquals
import org.junit.Assert.assertFalse
import org.junit.Assert.assertNotNull
import org.junit.Assert.assertTrue
import org.junit.After
import org.junit.Before
import org.junit.Rule
import org.junit.Test
import org.junit.runner.RunWith

/** Device tests use a test-only gateway; production never installs a fake engine. */
@RunWith(AndroidJUnit4::class)
class WorkspaceUiTest {
    @get:Rule val compose = createComposeRule()

    private fun clearVariableDraftPreferences() {
        InstrumentationRegistry.getInstrumentation().targetContext
            .getSharedPreferences("statforge_variable_draft", android.content.Context.MODE_PRIVATE)
            .edit().clear().commit()
    }

    private fun clearCanvasDraftPreferences() {
        InstrumentationRegistry.getInstrumentation().targetContext
            .getSharedPreferences("statforge_canvas_draft", android.content.Context.MODE_PRIVATE)
            .edit().clear().commit()
    }

    @Before fun isolateVariableDraftBeforeTest() = clearVariableDraftPreferences()
    @After fun isolateVariableDraftAfterTest() = clearVariableDraftPreferences()

    @Test fun navigationAdaptsToNarrowAndWideConstraints() {
        val controller = WorkspaceController(false) { null }
        var width by mutableStateOf(320.dp)
        try {
            compose.setContent {
                val controllerState by controller.state.collectAsState()
                StatForgeTheme {
                    Box(Modifier.requiredWidth(width).height(600.dp)) {
                        StatForgeScreen(controllerState.copy(connection = Connection.Ready), controller, false)
                    }
                }
            }
            compose.onNodeWithTag("navigation_bar").assertExists()
            compose.onNodeWithTag("navigation_rail").assertDoesNotExist()
            val minTargetPx = with(compose.density) { 48.dp.toPx() }
            for (workspace in Workspace.entries) {
                val bounds = compose.onNodeWithTag("workspace_${workspace.name}").fetchSemanticsNode().boundsInRoot
                assertTrue("Pill touch target below 48dp for $workspace: $bounds", bounds.width >= minTargetPx && bounds.height >= minTargetPx)
            }
            compose.onNodeWithTag("workspace_Data").assertIsSelected()
            compose.onNodeWithTag("workspace_Analyze").performClick().assertIsSelected()
            compose.runOnIdle { width = 840.dp }
            compose.onNodeWithTag("navigation_rail").assertExists()
            compose.onNodeWithTag("navigation_bar").assertDoesNotExist()
            compose.onNodeWithTag("workspace_Data").assertExists()
            compose.onNodeWithTag("workspace_Output").assertExists()
        } finally { compose.runOnIdle { controller.close() } }
    }

    @Test fun adaptiveInspectorUsesExpandedDetailPaneAndCompactSheet() {
        val controller = WorkspaceController(false) { FakeEngineGateway() }
        var width by mutableStateOf(840.dp)
        try {
            compose.setContent {
                val state by controller.state.collectAsState()
                StatForgeTheme {
                    Box(Modifier.requiredWidth(width).height(900.dp)) {
                        StatForgeScreen(state, controller, false)
                    }
                }
            }
            compose.runOnIdle { controller.start() }
            compose.waitUntil(10_000) { controller.state.value.connection == Connection.Ready && !controller.state.value.busy }
            compose.runOnIdle { controller.loadSample("sample.test") }
            compose.waitUntil(10_000) { controller.state.value.rows != null && !controller.state.value.busy }
            compose.onNodeWithTag("column_header_0").performScrollTo().performClick()
            compose.waitUntil(10_000) { controller.state.value.inspectedColumn != null && !controller.state.value.busy }
            compose.onNodeWithTag("data_split_pane").assertExists()
            compose.onNodeWithTag("column_inspector_side_pane").assertExists()
            compose.onNodeWithTag("column_inspector_sheet").assertDoesNotExist()

            compose.runOnIdle { width = 320.dp }
            compose.waitUntil(10_000) { compose.onAllNodesWithTag("column_inspector_sheet").fetchSemanticsNodes().isNotEmpty() }
            compose.onNodeWithTag("data_split_pane").assertDoesNotExist()
            compose.onNodeWithTag("column_inspector_side_pane").assertDoesNotExist()
            compose.onNodeWithTag("column_inspector_sheet").assertExists()
        } finally {
            compose.runOnIdle { controller.close() }
        }
    }

    @Test fun engineInitializationShowsExpressiveIndeterminateIndicatorAndAccessibleText() {
        val controller = WorkspaceController(false) { null }
        val context = InstrumentationRegistry.getInstrumentation().targetContext
        try {
            compose.setContent {
                StatForgeTheme {
                    StatForgeScreen(WorkspaceState(connection = Connection.Loading, busy = true), controller, false)
                }
            }
            compose.onNodeWithTag("engine_loading_indicator").assertExists()
            compose.onNodeWithText(context.getString(R.string.loading)).assertExists()
        } finally { compose.runOnIdle { controller.close() } }
    }

    @Test fun dataWorkspaceDisclosesDatasetImportLimit() {
        val controller = WorkspaceController(false) { null }
        val context = InstrumentationRegistry.getInstrumentation().targetContext
        try {
            compose.setContent { StatForgeTheme { StatForgeScreen(WorkspaceState(connection = Connection.Ready), controller, false) } }
            compose.onNodeWithText(context.getString(R.string.dataset_import_limit)).assertExists()
            compose.onNodeWithTag("import_data").assertExists()
        } finally { compose.runOnIdle { controller.close() } }
    }

    @Test fun quickSampleSplitButtonLoadsSampleFromImportAction() {
        val controller = WorkspaceController(false) { FakeEngineGateway() }
        try {
            compose.setContent {
                val state by controller.state.collectAsState()
                StatForgeTheme { StatForgeScreen(state, controller, false) }
            }
            compose.runOnIdle { controller.start() }
            compose.waitUntil(10_000) { controller.state.value.connection == Connection.Ready && !controller.state.value.busy }
            compose.onNodeWithTag("import_sample_split_button").assertExists()
            compose.onNodeWithTag("import_data").assertExists()
            val menuNode = compose.onNodeWithTag("sample_menu_toggle").assertContentDescriptionEquals("Choose sample")
            val menuBounds = menuNode.fetchSemanticsNode().boundsInRoot
            val minimumTargetPx = with(compose.density) { 48.dp.toPx() }
            assertTrue("Sample menu touch target is smaller than 48dp: $menuBounds",
                menuBounds.width >= minimumTargetPx && menuBounds.height >= minimumTargetPx)
            menuNode.performClick()
            compose.onNodeWithTag("quick_sample_sample.test").assertExists().performClick()
            compose.waitUntil(10_000) { controller.state.value.dataset != null && !controller.state.value.busy }
            compose.runOnIdle { assertEquals("Example", controller.state.value.dataset?.name) }

            // With a dataset already open, selecting a quick sample must use the existing review flow.
            compose.onNodeWithTag("sample_menu_toggle").performClick()
            compose.onNodeWithTag("quick_sample_sample.test").performClick()
            compose.waitUntil(5_000) {
                compose.onAllNodes(hasTestTag("confirm_switch_sample")).fetchSemanticsNodes().isNotEmpty()
            }
            compose.onNodeWithTag("confirm_switch_sample").performClick()
            compose.waitUntil(10_000) { controller.state.value.dataset != null && !controller.state.value.busy }
            compose.runOnIdle { assertEquals("Example", controller.state.value.dataset?.name) }
        } finally { compose.runOnIdle { controller.close() } }
    }

    @Test fun interactiveWorkspacesUseFortyEightDpTouchExpansionAtCompactAndWideWidths() {
        val fake = FakeEngineGateway()
        val controller = WorkspaceController(false) { fake }
        var requestedWidth by mutableStateOf(320.dp)
        val minimumTouchPx = floatArrayOf(0f)
        try {
            compose.setContent {
                val state by controller.state.collectAsState()
                val density = LocalDensity.current
                val systemTouchSize = LocalViewConfiguration.current.minimumTouchTargetSize
                SideEffect { minimumTouchPx[0] = with(density) { systemTouchSize.width.toPx() } }
                StatForgeTheme {
                    Box(Modifier.requiredWidth(requestedWidth).fillMaxHeight()) {
                        StatForgeScreen(state, controller, false)
                    }
                }
            }
            compose.runOnIdle { controller.start() }
            compose.waitUntil(10_000) { controller.state.value.connection == Connection.Ready && !controller.state.value.busy }
            compose.runOnIdle { controller.loadSample("sample.test") }
            compose.waitUntil(10_000) { controller.state.value.rows != null && !controller.state.value.busy }

            for (width in listOf(320.dp, 840.dp)) {
                compose.runOnIdle { requestedWidth = width }
                compose.waitUntil(5_000) {
                    compose.onAllNodes(hasTestTag(if (width < 600.dp) "navigation_bar" else "navigation_rail"))
                        .fetchSemanticsNodes().isNotEmpty()
                }
                for (workspace in Workspace.entries) {
                    compose.onNodeWithTag("workspace_${workspace.name}").performClick()
                    compose.waitUntil(5_000) { controller.state.value.workspace == workspace }
                    val targets = compose.onAllNodes(hasClickAction()).fetchSemanticsNodes()
                        .filter { it.boundsInRoot.width > 0f && it.boundsInRoot.height > 0f }
                    assertTrue("No visible click targets in $workspace at $width", targets.isNotEmpty())
                    assertTrue("Compose system touch expansion below 48dp at $width", minimumTouchPx[0] >= with(compose.density) { 48.dp.toPx() })
                    if (width == 320.dp && workspace == Workspace.Data) {
                        val importButton = compose.onNodeWithTag("import_data").fetchSemanticsNode().boundsInRoot
                        val touchExpansion = (minimumTouchPx[0] - importButton.height).coerceAtLeast(0f)
                        val y = if (touchExpansion > 0f) importButton.bottom + touchExpansion / 4f else importButton.center.y
                        compose.onRoot().performTouchInput { click(Offset(importButton.center.x, y)) }
                        compose.onNodeWithTag("confirm_import").assertExists()
                        compose.onNodeWithTag("cancel_import").performClick()
                    }
                }
            }
        } finally { compose.runOnIdle { controller.close() } }
    }

    @Test fun indonesianImportDisclosureAndActionStayReachableAtCompactWidthAndLargeText() {
        val controller = WorkspaceController(true) { null }
        val base = InstrumentationRegistry.getInstrumentation().targetContext
        val config = android.content.res.Configuration(base.resources.configuration).apply {
            setLocale(java.util.Locale.forLanguageTag("id-ID"))
        }
        val localized = base.createConfigurationContext(config)
        try {
            compose.setContent {
                val density = LocalDensity.current
                CompositionLocalProvider(LocalConfiguration provides config,
                    LocalResources provides localized.resources, LocalDensity provides Density(density.density, fontScale = 2f)) {
                    StatForgeTheme {
                        Box(Modifier.requiredWidth(320.dp).height(600.dp)) {
                            StatForgeScreen(WorkspaceState(connection = Connection.Ready), controller, true)
                        }
                    }
                }
            }
            compose.onNodeWithText(localized.getString(R.string.dataset_import_limit)).performScrollTo().assertIsDisplayed()
            compose.onNodeWithTag("import_data").performScrollTo().assertIsDisplayed()
        } finally { compose.runOnIdle { controller.close() } }
    }

    @Test fun backDismissesDialogBeforeReturningToDataAndKeepsScriptDraft() {
        val controller = WorkspaceController(false) { FakeEngineGateway() }
        try {
            compose.setContent {
                val state by controller.state.collectAsState()
                StatForgeTheme { StatForgeScreen(state, controller, false) }
            }
            compose.runOnIdle { controller.start() }
            compose.waitUntil(10_000) { controller.state.value.connection == Connection.Ready && !controller.state.value.busy }
            compose.onNodeWithTag("workspace_Analyze").performClick()
            compose.onNodeWithTag("open_script_console").performClick()
            compose.onNodeWithTag("script_source").performScrollTo().performTextInput("describe")
            compose.onNodeWithTag("import_script").performScrollTo().performClick()
            compose.onNodeWithTag("script_source").assertIsNotFocused()
            compose.onNodeWithTag("confirm_script_import").assertExists()
            InstrumentationRegistry.getInstrumentation().sendKeyDownUpSync(android.view.KeyEvent.KEYCODE_BACK)
            compose.onNodeWithTag("confirm_script_import").assertDoesNotExist()
            compose.runOnIdle { assertEquals(Workspace.Analyze, controller.state.value.workspace) }
            InstrumentationRegistry.getInstrumentation().sendKeyDownUpSync(android.view.KeyEvent.KEYCODE_BACK)
            compose.waitUntil(5_000) { controller.state.value.workspace == Workspace.Data }
            compose.onNodeWithTag("workspace_Analyze").performClick()
            compose.onNodeWithTag("script_source").performScrollTo().assertTextContains("describe")
        } finally { compose.runOnIdle { controller.close() } }
    }

    @Test fun completedAnalysisTriggersHapticOnlyOncePerNewResult() {
        val controller = WorkspaceController(false) { null }
        val events = mutableListOf<HapticFeedbackType>()
        val haptic = object : HapticFeedback {
            override fun performHapticFeedback(hapticFeedbackType: HapticFeedbackType) { events.add(hapticFeedbackType) }
        }
        var state by mutableStateOf(WorkspaceState(connection = Connection.Missing))
        try {
            compose.setContent {
                CompositionLocalProvider(LocalHapticFeedback provides haptic) {
                    StatForgeTheme { StatForgeScreen(state, controller, false) }
                }
            }
            compose.runOnIdle { assertTrue(events.isEmpty()); state = state.copy(completedRuns = 1) }
            compose.runOnIdle { assertEquals(1, events.size); state = state.copy(notice = "Updated") }
            compose.runOnIdle { assertEquals(1, events.size); state = state.copy(completedRuns = 2) }
            compose.runOnIdle { assertEquals(2, events.size) }
        } finally { compose.runOnIdle { controller.close() } }
    }

    @Test fun indonesianAppearanceSwitchIsReachableAndLabeledAtDoubleFontScale() {
        val controller = WorkspaceController(true) { null }
        val base = InstrumentationRegistry.getInstrumentation().targetContext
        val config = android.content.res.Configuration(base.resources.configuration).apply {
            setLocale(java.util.Locale.forLanguageTag("id-ID"))
        }
        val localized = base.createConfigurationContext(config)
        var pureBlack by mutableStateOf(false)
        try {
            assertEquals("Hitam murni", localized.getString(R.string.appearance_pure_black))
            compose.setContent {
                val density = LocalDensity.current
                CompositionLocalProvider(LocalContext provides localized, LocalConfiguration provides config,
                    LocalResources provides localized.resources, LocalDensity provides Density(density.density, fontScale = 2f)) {
                    StatForgeTheme(pureBlack = pureBlack, dark = true) {
                        StatForgeScreen(WorkspaceState(connection = Connection.Missing), controller, true, pureBlack) { pureBlack = it }
                    }
                }
            }
            compose.onNodeWithTag("appearance_settings").assertIsDisplayed().performClick()
            val localizedSwitch = compose.onNodeWithTag("appearance_pure_black")
            val switchNode = localizedSwitch.fetchSemanticsNode()
            assertTrue("Switch bounds: ${switchNode.boundsInRoot}; window bounds: ${switchNode.boundsInWindow}; semantics: ${switchNode.config}", localizedSwitch.isDisplayed())
            localizedSwitch.assertContentDescriptionEquals("Hitam murni").assertIsOff().performClick()
            compose.onNodeWithTag("appearance_pure_black").assertIsOn()
        } finally { compose.runOnIdle { controller.close() } }
    }

    @Test fun appearanceToggleChangesDarkBackgroundWithoutHidingControls() {
        val controller = WorkspaceController(false) { null }
        var surface = Color.Unspecified
        try {
            compose.setContent {
                var enabled by remember { mutableStateOf(false) }
                StatForgeTheme(pureBlack = enabled, dark = true) {
                    val current = MaterialTheme.colorScheme.surface
                    SideEffect { surface = current }
                    StatForgeScreen(WorkspaceState(connection = Connection.Missing), controller, false, enabled) { enabled = it }
                }
            }
            var original = Color.Unspecified
            compose.runOnIdle { original = surface }
            compose.onNodeWithTag("appearance_settings").performClick()
            compose.onNodeWithTag("appearance_pure_black").assertIsOff().performClick().assertIsOn()
            compose.runOnIdle { assertEquals(Color.Black, surface) }
            compose.onNodeWithTag("appearance_pure_black").performClick().assertIsOff()
            compose.runOnIdle { assertEquals(original, surface) }
        } finally { compose.runOnIdle { controller.close() } }
    }

    @Test fun chartPngContainsBoundedRasterAndRejectsUnsupportedData() {
        val chart = Json.parseToJsonElement("""{"title":"Effect","series":[{"name":"Series","kind":"line","x":[1,2],"y":[2,3],"lo":[1,2],"hi":[3,4]}]}""").jsonObject
        assertTrue(canExportChartPng(chart))
        val bytes = chartToPng(chart)
        assertNotNull(bytes)
        val data = requireNotNull(bytes)
        assertTrue(data.take(8).toByteArray().contentEquals(byteArrayOf(0x89.toByte(), 0x50, 0x4e, 0x47, 0x0d, 0x0a, 0x1a, 0x0a)))
        val bitmap = requireNotNull(BitmapFactory.decodeByteArray(data, 0, data.size))
        try {
            assertEquals(1920, bitmap.width)
            assertEquals(1200, bitmap.height)
            assertTrue(bitmap.getPixel(220, 300) != android.graphics.Color.WHITE)
        } finally { bitmap.recycle() }
        val annotated = Json.parseToJsonElement("""{"series":[{"kind":"points","x":[1],"y":[2]}],"annotations":[{"label":"event"}]}""").jsonObject
        assertFalse(canExportChartPng(annotated))
        val denseValues = (1..5001).joinToString(",")
        val dense = Json.parseToJsonElement("""{"series":[{"kind":"points","x":[$denseValues],"y":[$denseValues]}]}""").jsonObject
        assertFalse(canExportChartPng(dense))
    }

    @Test fun chartPointsCanBeInspectedWithoutTouchingThePlot() {
        val block = Json.parseToJsonElement("""{"series":[{"name":"Effect","kind":"line","x":[1,2],"y":[1.234567890123456789,3],"lo":[1,2],"hi":[2,4]}]}""").jsonObject
        compose.setContent { StatForgeTheme { Column(Modifier.verticalScroll(rememberScrollState())) { ResultChart(block) } } }
        compose.onNodeWithTag("chart_previous_point").assertIsNotEnabled()
        compose.onNodeWithTag("chart_next_point").performScrollTo().performClick()
        compose.onNodeWithTag("chart_selected_point").assertTextContains("y=1.234567890123456789", substring = true)
        compose.onNodeWithTag("chart_selected_point").assertTextContains("lo=1", substring = true)
        compose.onNodeWithTag("chart_next_point").performClick()
        compose.onNodeWithTag("chart_selected_point").assertTextContains("x=2", substring = true)
        compose.onNodeWithTag("chart_next_point").assertIsNotEnabled()
        compose.onNodeWithTag("chart_previous_point").performClick()
        compose.onNodeWithTag("chart_selected_point").assertTextContains("x=1", substring = true)
    }

    @Test fun invalidDistributionIsExplainedInsteadOfDrawn() {
        val context = InstrumentationRegistry.getInstrumentation().targetContext
        val column = DatasetColumn(0, "score", "Score", "f64", "scale", emptyMap(), emptyList(), 0)
        val profile = parseColumnProfile("""{"sparkline_bins":[1,null,2]}""")
        compose.setContent { StatForgeTheme { ColumnInspector(column, profile, onDismiss = {}) } }
        compose.onNodeWithText(context.getString(id.statforge.feature.data.studio.R.string.distribution_unsupported)).assertExists()
        compose.onNodeWithContentDescription(context.getString(id.statforge.feature.data.studio.R.string.distribution_description)).assertDoesNotExist()
    }

    @Test fun unknownProfileStatisticsAreNotSilentlyOmitted() {
        val context = InstrumentationRegistry.getInstrumentation().targetContext
        val column = DatasetColumn(0, "score", "Score", "f64", "scale", emptyMap(), emptyList(), 0)
        val profile = parseColumnProfile("""{"stats":{"mean":2.5,"future":{"value":3}}}""")
        compose.setContent { StatForgeTheme { ColumnInspector(column, profile, onDismiss = {}) } }
        compose.onNodeWithText(context.getString(id.statforge.feature.data.studio.R.string.statistics_unsupported)).performScrollTo().assertExists()
        compose.onNodeWithText("mean: 2.5").performScrollTo().assertExists()
    }

    @Test fun denseDistributionExplainsTextAlternative() {
        val context = InstrumentationRegistry.getInstrumentation().targetContext
        val column = DatasetColumn(0, "score", "Score", "f64", "scale", emptyMap(), emptyList(), 0)
        val bins = (1..501).joinToString(",")
        val profile = parseColumnProfile("""{"sparkline_bins":[$bins]}""")
        compose.setContent { StatForgeTheme { ColumnInspector(column, profile, onDismiss = {}) } }
        compose.onNodeWithText(context.getString(id.statforge.feature.data.studio.R.string.distribution_too_dense)).performScrollTo().assertExists()
        compose.onNodeWithContentDescription(context.getString(id.statforge.feature.data.studio.R.string.distribution_description)).assertDoesNotExist()
        compose.onNodeWithText(context.getString(id.statforge.feature.data.studio.R.string.show_distribution_values)).performScrollTo().performClick()
        compose.onNodeWithText(context.getString(id.statforge.feature.data.studio.R.string.distribution_bin_value, 1, "1")).performScrollTo().assertExists()
    }

    @Test fun inspectorShowsPagedLabelsAndUnknownMissingDefinitions() {
        val context = InstrumentationRegistry.getInstrumentation().targetContext
        val labels = (0..25).associate { it.toString() to "Label $it" }
        val column = DatasetColumn(0, "score", "Score", "f64", "scale", labels,
            listOf(JsonPrimitive(999), buildJsonObject { put("future_range", 1) }), 0)
        val profile = parseColumnProfile("{}")
        compose.setContent { StatForgeTheme { ColumnInspector(column, profile, onDismiss = {}) } }
        compose.onNodeWithText(context.getString(id.statforge.feature.data.studio.R.string.show_value_labels, 26)).performScrollTo().performClick()
        compose.onNodeWithText("0: Label 0").performScrollTo().assertExists()
        compose.onNodeWithTag("metadata_page_actions").performScrollTo()
        compose.onNodeWithText(context.getString(id.statforge.feature.data.studio.R.string.next_metadata)).performScrollTo().performClick()
        compose.onNodeWithText("25: Label 25").performScrollTo().assertExists()
        compose.onNodeWithText(context.getString(id.statforge.feature.data.studio.R.string.show_user_missing, 2)).performScrollTo().performClick()
        compose.onNodeWithText("999").performScrollTo().assertExists()
        compose.onNodeWithText(context.getString(id.statforge.feature.data.studio.R.string.missing_definition_unsupported)).performScrollTo().assertExists()
    }

    @Test fun distributionValuesHaveAccessiblePagedText() {
        val context = InstrumentationRegistry.getInstrumentation().targetContext
        val column = DatasetColumn(0, "score", "Score", "f64", "scale", emptyMap(), emptyList(), 0)
        val bins = (1..26).joinToString(",")
        val profile = parseColumnProfile("""{"sparkline_bins":[$bins]}""")
        compose.setContent { StatForgeTheme { ColumnInspector(column, profile, onDismiss = {}) } }
        compose.onNodeWithText(context.getString(id.statforge.feature.data.studio.R.string.show_distribution_values)).performClick()
        compose.onNodeWithText(context.getString(id.statforge.feature.data.studio.R.string.distribution_bin_value, 1, "1")).performScrollTo().assertExists()
        compose.onNodeWithTag("bin_page_actions").performScrollTo()
        compose.onNodeWithText(context.getString(id.statforge.feature.data.studio.R.string.next_bins)).performScrollTo().performClick()
        compose.onNodeWithText(context.getString(id.statforge.feature.data.studio.R.string.distribution_bin_value, 26, "26")).performScrollTo().assertExists()
    }

    @Test fun longErrorKeepsWorkspaceAndDismissReachableAtDoubleFontScale() {
        val controller = WorkspaceController(false) { null }
        try {
            compose.setContent {
                val density = LocalDensity.current
                CompositionLocalProvider(LocalDensity provides Density(density.density, fontScale = 2f)) {
                    StatForgeTheme {
                        StatForgeScreen(WorkspaceState(connection = Connection.Ready, error = "Long error ".repeat(80),
                            errorActions = List(10) { "Suggested action $it" }), controller, false)
                    }
                }
            }
            compose.onNodeWithTag("dismiss_error").assertIsDisplayed().assertIsEnabled()
            compose.onNodeWithTag("error_content").assert(SemanticsMatcher.expectValue(SemanticsProperties.LiveRegion, LiveRegionMode.Polite))
            compose.onNodeWithTag("data_list").assertIsDisplayed()
            compose.onNodeWithText("• Suggested action 9").performScrollTo().assertIsDisplayed()
        } finally { compose.runOnIdle { controller.close() } }
    }

    @Test fun inspectorMissingCodeReviewRemainsReachableAtDoubleFontScale() {
        val column = DatasetColumn(0, "score", "Score", "f64", "scale", emptyMap(), emptyList(), 0)
        var reviewed: String? = null
        compose.setContent {
            val density = LocalDensity.current
            CompositionLocalProvider(LocalDensity provides Density(density.density, fontScale = 2f)) {
                StatForgeTheme {
                    ColumnInspector(column, parseColumnProfile("{}"), onDismiss = {}, onAddMissingCode = { reviewed = it })
                }
            }
        }
        compose.onNodeWithTag("column_edit_tools").performScrollTo().performClick()
        compose.onNodeWithTag("add_missing_options").performScrollTo().performClick()
        compose.onNodeWithTag("missing_code_input").performScrollTo().performTextInput("99")
        compose.onNodeWithTag("missing_code_input").performImeAction()
        compose.onNodeWithTag("missing_code_input").assertIsNotFocused()
        compose.onNodeWithTag("review_missing_code").performScrollTo().assertIsDisplayed().assertIsEnabled().performClick()
        compose.runOnIdle { assertEquals("99", reviewed) }
    }

    @Test fun missingEngineOffersRetry() {
        val controller = WorkspaceController(false) { null }
        try {
            compose.setContent {
                val state by controller.state.collectAsState()
                StatForgeTheme { StatForgeScreen(state, controller, false) }
            }
            compose.runOnIdle { controller.start() }
            compose.waitUntil(10_000) { controller.state.value.connection == Connection.Missing && !controller.state.value.busy }
            compose.onNodeWithTag("engine_missing").assertExists()
            compose.onNodeWithTag("retry_engine").assertIsEnabled().performClick()
            compose.waitUntil(10_000) { controller.state.value.connection == Connection.Missing && !controller.state.value.busy }
        } finally { compose.runOnIdle { controller.close() } }
    }

    @Test fun cancelIsVisibleBeforeFirstJobProgress() {
        val controller = WorkspaceController(false) { FakeEngineGateway() }
        try {
            compose.setContent {
                StatForgeTheme { StatForgeScreen(WorkspaceState(connection = Connection.Ready, busy = true, jobActive = true, progress = null), controller, false) }
            }
            compose.onNodeWithTag("cancel_run").assertExists()
        } finally { controller.close() }
    }

    @Test fun gridPinsHeaderAndRowIdAcrossScroll() {
        val controller = WorkspaceController(false) { FakeEngineGateway() }
        val columns = (0 until 5).joinToString(",") { i -> """{"index":$i,"name":"v$i","dtype":"i64","measure":"scale","n_missing":0}""" }
        val dataset = ContractJson.dataset("""{"dataset_id":"d","name":"D","n_rows":50,"n_cols":5,"revision":1,"can_undo":false,"can_redo":false,"filter_active":false,"split_cols":[],"columns":[$columns]}""")
        val windowColumns = (0 until 5).joinToString(",") { i ->
            val values = (0 until 50).joinToString(",") { "$it" }
            val flags = (0 until 50).joinToString(",") { "false" }
            """{"index":$i,"name":"v$i","values":[$values],"user_missing_flags":[$flags]}"""
        }
        val rows = ContractJson.rows("""{"dataset_id":"d","revision":1,"offset":0,"row_count":50,"columns":[$windowColumns]}""")
        try {
            compose.setContent { StatForgeTheme { StatForgeScreen(WorkspaceState(connection = Connection.Ready, dataset = dataset, rows = rows), controller, false) } }
            compose.onNodeWithTag("data_list").performScrollToNode(hasTestTag("data_cell_0_49"))
            compose.onNodeWithTag("data_grid_header").assertIsDisplayed()
            compose.onNodeWithTag("data_row_id_49").assertIsDisplayed()
            compose.onNodeWithTag("data_row_values_49").performTouchInput { swipeLeft() }
            compose.onNodeWithTag("data_row_id_49").assertIsDisplayed()
            compose.onNodeWithTag("data_grid_header").assertIsDisplayed()
        } finally { compose.runOnIdle { controller.close() } }
    }

    @Test fun jumpToLargeDatasetRowShowsRequestedRowWithBoundedWindow() {
        val fake = FakeEngineGateway()
        val requests = java.util.concurrent.CopyOnWriteArrayList<Triple<Long, Int, Int>>()
        val columns = (0 until 30).joinToString(",") { i ->
            """{"index":$i,"name":"v$i","dtype":"f64","measure":"scale","n_missing":0}"""
        }
        val session = object : EngineSession by fake.session {
            override fun loadSampleDataset(sampleId: String) =
                """{"dataset_id":"large","name":"Large","n_rows":100001,"n_cols":30,"revision":1,"can_undo":false,"can_redo":false,"filter_active":false,"split_cols":[],"columns":[$columns]}"""
            override fun datasetRows(datasetId: String, offset: Long, limit: Int, cols: IntArray): String {
                requests.add(Triple(offset, limit, cols.size))
                val count = minOf(limit.toLong(), 100001L - offset).toInt()
                val values = (0 until count).joinToString(",") { (offset + it).toString() }
                val flags = List(count) { "false" }.joinToString(",")
                val result = cols.joinToString(",") { i ->
                    """{"index":$i,"name":"v$i","values":[$values],"user_missing_flags":[$flags]}"""
                }
                return """{"dataset_id":"large","revision":1,"offset":$offset,"row_count":$count,"columns":[$result]}"""
            }
        }
        val controller = WorkspaceController(false) { object : EngineGateway by fake { override fun newSession() = session } }
        try {
            compose.setContent {
                val state by controller.state.collectAsState()
                StatForgeTheme { StatForgeScreen(state, controller, false) }
            }
            compose.runOnIdle { controller.start() }
            compose.waitUntil(10_000) { controller.state.value.connection == Connection.Ready && !controller.state.value.busy }
            compose.runOnIdle { controller.loadSample("sample.test") }
            compose.waitUntil(10_000) { controller.state.value.rows != null && !controller.state.value.busy }
            compose.onNodeWithTag("data_list").performScrollToNode(hasTestTag("jump_row_input"))
            compose.onNodeWithTag("jump_row_input").performTextInput("99999")
            compose.onNodeWithTag("jump_row_go").performClick()
            compose.waitUntil(10_000) { controller.state.value.rows?.offset == 99950L && !controller.state.value.busy }
            compose.onNodeWithTag("data_row_id_99998").assertIsDisplayed()
            compose.runOnIdle {
                assertTrue(requests.any { it.first == 99950L })
                assertTrue(requests.all { it.second == 50 && it.third == 10 })
            }
        } finally { compose.runOnIdle { controller.close() } }
    }

    @Test fun changingAndRemovingValueLabelsRequireConfirmation() {
        val controller = WorkspaceController(false) { FakeEngineGateway() }
        val dataset = ContractJson.dataset("""{"dataset_id":"d","name":"D","n_rows":0,"n_cols":1,"revision":1,"can_undo":false,"can_redo":false,"filter_active":false,"split_cols":[],"columns":[{"index":0,"name":"score","dtype":"f64","measure":"scale","n_missing":0,"value_labels":{"1":"One"}}]}""")
        val context = InstrumentationRegistry.getInstrumentation().targetContext
        try {
            compose.setContent {
                StatForgeTheme { StatForgeScreen(WorkspaceState(connection = Connection.Ready, dataset = dataset,
                    inspectedColumn = InspectedColumn(dataset.columns.first(), parseColumnProfile("{}"))), controller, false) }
            }
            compose.onNodeWithTag("column_edit_tools").performScrollTo().performClick()
            compose.onNodeWithText(context.getString(id.statforge.feature.data.studio.R.string.show_value_labels, 1)).performScrollTo().performClick()
            compose.onNodeWithTag("value_label_actions_0").performScrollTo()
            compose.onNodeWithTag("edit_value_label_0").performScrollTo().performClick()
            compose.onNodeWithTag("edit_value_label_input").performScrollTo().performTextReplacement("First")
            compose.onNodeWithTag("edit_value_label_input").performImeAction()
            compose.onNodeWithTag("edit_value_label_input").assertIsNotFocused()
            compose.onNodeWithTag("review_value_label_change").performScrollTo().performClick()
            compose.onNodeWithTag("confirm_label_change").assertExists()
            compose.onNodeWithTag("cancel_label_change").performClick()
            compose.onNodeWithTag("value_label_actions_0").performScrollTo()
            compose.onNodeWithTag("remove_value_label_0").performScrollTo().performClick()
            compose.onNodeWithTag("confirm_label_change").assertExists()
            compose.onNodeWithTag("cancel_label_change").performClick()
            compose.onNodeWithTag("confirm_label_change").assertDoesNotExist()
        } finally { compose.runOnIdle { controller.close() } }
    }

    @Test fun removingMissingCodeCanBeCancelled() {
        val controller = WorkspaceController(false) { FakeEngineGateway() }
        val dataset = ContractJson.dataset("""{"dataset_id":"d","name":"D","n_rows":0,"n_cols":1,"revision":1,"can_undo":false,"can_redo":false,"filter_active":false,"split_cols":[],"columns":[{"index":0,"name":"score","dtype":"f64","measure":"scale","n_missing":0,"user_missing":[99,-1]}]}""")
        val context = InstrumentationRegistry.getInstrumentation().targetContext
        try {
            compose.setContent {
                StatForgeTheme { StatForgeScreen(WorkspaceState(connection = Connection.Ready, dataset = dataset,
                    inspectedColumn = InspectedColumn(dataset.columns.first(), parseColumnProfile("{}"))), controller, false) }
            }
            compose.onNodeWithTag("column_edit_tools").performScrollTo().performClick()
            compose.onNodeWithText(context.getString(id.statforge.feature.data.studio.R.string.show_user_missing, 2)).performScrollTo().performClick()
            compose.onNodeWithTag("remove_missing_0").performScrollTo().performClick()
            compose.onNodeWithTag("confirm_missing_removal").assertExists()
            compose.onNodeWithTag("cancel_missing_removal").performClick()
            compose.onNodeWithTag("confirm_missing_removal").assertDoesNotExist()
        } finally { compose.runOnIdle { controller.close() } }
    }

    @Test fun addingValueLabelCanBeCancelledBeforeMutation() {
        val fake = FakeEngineGateway()
        val controller = WorkspaceController(false) { fake }
        try {
            compose.setContent {
                val state by controller.state.collectAsState()
                StatForgeTheme { StatForgeScreen(state, controller, false) }
            }
            compose.runOnIdle { controller.start() }
            compose.waitUntil(10_000) { controller.state.value.connection == Connection.Ready && !controller.state.value.busy }
            compose.onNodeWithTag("sample_sample.test").performClick()
            compose.waitUntil(10_000) { controller.state.value.rows != null && !controller.state.value.busy }
            compose.onNodeWithTag("column_header_0").performScrollTo().performClick()
            compose.waitUntil(10_000) { controller.state.value.inspectedColumn != null && !controller.state.value.busy }
            compose.onNodeWithTag("column_edit_tools").performScrollTo().performClick()
            compose.onNodeWithTag("add_label_options").performScrollTo().performClick()
            compose.onNodeWithTag("value_label_code").performScrollTo().performTextInput("1")
            compose.onNodeWithTag("value_label_text").performScrollTo().performTextInput("One")
            compose.onNodeWithTag("review_value_label").performScrollTo().performClick()
            compose.onNodeWithTag("confirm_value_label").assertExists()
            compose.onNodeWithTag("cancel_value_label").performClick()
            compose.onNodeWithTag("confirm_value_label").assertDoesNotExist()
            compose.runOnIdle { assertEquals(emptyMap<String, String>(), controller.state.value.dataset?.columns?.single()?.valueLabels) }
        } finally { compose.runOnIdle { controller.close() } }
    }

    @Test fun addingMissingCodeCanBeCancelledBeforeMutation() {
        val fake = FakeEngineGateway()
        val controller = WorkspaceController(false) { fake }
        try {
            compose.setContent {
                val state by controller.state.collectAsState()
                StatForgeTheme { StatForgeScreen(state, controller, false) }
            }
            compose.runOnIdle { controller.start() }
            compose.waitUntil(10_000) { controller.state.value.connection == Connection.Ready && !controller.state.value.busy }
            compose.onNodeWithTag("sample_sample.test").performClick()
            compose.waitUntil(10_000) { controller.state.value.rows != null && !controller.state.value.busy }
            compose.onNodeWithTag("column_header_0").performScrollTo().performClick()
            compose.waitUntil(10_000) { controller.state.value.inspectedColumn != null && !controller.state.value.busy }
            compose.onNodeWithTag("column_edit_tools").performScrollTo().performClick()
            compose.onNodeWithTag("add_missing_options").performScrollTo().performClick()
            compose.onNodeWithTag("missing_code_input").performScrollTo().performTextInput("99")
            compose.onNodeWithTag("missing_code_input").performImeAction()
            compose.onNodeWithTag("review_missing_code").performScrollTo().assertIsDisplayed().assertIsEnabled().performClick()
            compose.waitUntil(10_000) { compose.onAllNodes(hasTestTag("confirm_missing_code")).fetchSemanticsNodes().isNotEmpty() }
            compose.onNodeWithTag("cancel_missing_code").performClick()
            compose.onNodeWithTag("confirm_missing_code").assertDoesNotExist()
            compose.runOnIdle { assertEquals(emptyList<kotlinx.serialization.json.JsonElement>(), controller.state.value.dataset?.columns?.single()?.userMissing) }
        } finally { compose.runOnIdle { controller.close() } }
    }

    @Test fun sortCanBeCancelledBeforeChangingTheDataset() {
        val fake = FakeEngineGateway()
        val controller = WorkspaceController(false) { fake }
        try {
            compose.setContent {
                val state by controller.state.collectAsState()
                StatForgeTheme { StatForgeScreen(state, controller, false) }
            }
            compose.runOnIdle { controller.start() }
            compose.waitUntil(10_000) { controller.state.value.connection == Connection.Ready && !controller.state.value.busy }
            compose.onNodeWithTag("sample_sample.test").performClick()
            compose.waitUntil(10_000) { controller.state.value.rows != null && !controller.state.value.busy }
            compose.onNodeWithTag("column_header_0").performScrollTo().performClick()
            compose.waitUntil(10_000) { controller.state.value.inspectedColumn != null && !controller.state.value.busy }
            compose.onNodeWithTag("column_edit_tools").performScrollTo().performClick()
            compose.onNodeWithTag("sort_options").performScrollTo().performClick()
            compose.onNodeWithTag("sort_asc").performScrollTo().performClick()
            compose.onNodeWithTag("confirm_sort").assertExists()
            compose.onNodeWithTag("cancel_sort").performClick()
            compose.onNodeWithTag("confirm_sort").assertDoesNotExist()
            compose.runOnIdle { assertEquals(1L, controller.state.value.dataset?.revision) }
        } finally { compose.runOnIdle { controller.close() } }
    }

    @Test fun columnRemovalRequiresConfirmationAndCanBeCancelled() {
        val controller = WorkspaceController(false) { FakeEngineGateway() }
        val dataset = ContractJson.dataset("""{"dataset_id":"d","name":"D","n_rows":0,"n_cols":2,"revision":1,"can_undo":false,"can_redo":false,"filter_active":false,"split_cols":[],"columns":[{"index":0,"name":"a","dtype":"i64","measure":"scale","n_missing":0},{"index":1,"name":"b","dtype":"i64","measure":"scale","n_missing":0}]}""")
        try {
            compose.setContent {
                StatForgeTheme { StatForgeScreen(WorkspaceState(connection = Connection.Ready, dataset = dataset,
                    inspectedColumn = InspectedColumn(dataset.columns.first(), parseColumnProfile("{}"))), controller, false) }
            }
            compose.onNodeWithTag("column_edit_tools").performScrollTo().performClick()
            compose.onNodeWithTag("drop_column").performScrollTo().performClick()
            compose.onNodeWithTag("confirm_drop_column").assertExists()
            compose.onNodeWithTag("cancel_drop_column").performClick()
            compose.onNodeWithTag("confirm_drop_column").assertDoesNotExist()
        } finally { compose.runOnIdle { controller.close() } }
    }

    @Test fun lastColumnCannotBeRemovedFromInspector() {
        val fake = FakeEngineGateway()
        val controller = WorkspaceController(false) { fake }
        try {
            compose.setContent {
                val state by controller.state.collectAsState()
                StatForgeTheme { StatForgeScreen(state, controller, false) }
            }
            compose.runOnIdle { controller.start() }
            compose.waitUntil(10_000) { controller.state.value.connection == Connection.Ready && !controller.state.value.busy }
            compose.onNodeWithTag("sample_sample.test").performClick()
            compose.waitUntil(10_000) { controller.state.value.rows != null && !controller.state.value.busy }
            compose.onNodeWithTag("column_header_0").performScrollTo().performClick()
            compose.waitUntil(10_000) { controller.state.value.inspectedColumn != null && !controller.state.value.busy }
            compose.onNodeWithTag("column_edit_tools").performScrollTo().performClick()
            compose.onNodeWithTag("drop_column").performScrollTo().assertIsNotEnabled()
        } finally { compose.runOnIdle { controller.close() } }
    }

    @Test fun cellEditCanBeReviewedAndCancelled() {
        val fake = FakeEngineGateway()
        val controller = WorkspaceController(false) { fake }
        try {
            compose.setContent {
                val state by controller.state.collectAsState()
                StatForgeTheme { StatForgeScreen(state, controller, false) }
            }
            compose.runOnIdle { controller.start() }
            compose.waitUntil(10_000) { controller.state.value.connection == Connection.Ready && !controller.state.value.busy }
            compose.onNodeWithTag("sample_sample.test").performClick()
            compose.waitUntil(10_000) { controller.state.value.rows != null && !controller.state.value.busy }
            compose.onNodeWithTag("data_list").performScrollToNode(hasTestTag("data_cell_0_0"))
            compose.onNodeWithTag("data_cell_0_0").performClick()
            compose.onNodeWithTag("edit_cell").performClick()
            compose.onNodeWithTag("cell_edit_input").performTextReplacement("7.5")
            compose.onNodeWithTag("review_cell_edit").performClick()
            compose.onNodeWithTag("confirm_cell_edit").assertExists()
            compose.onNodeWithTag("cancel_cell_edit").performClick()
            compose.onNodeWithTag("confirm_cell_edit").assertDoesNotExist()
            compose.runOnIdle { assertEquals(1L, controller.state.value.dataset?.revision) }
        } finally { compose.runOnIdle { controller.close() } }
    }

    @Test fun renameColumnCanBeCancelledWithoutMutation() {
        val fake = FakeEngineGateway()
        val controller = WorkspaceController(false) { fake }
        try {
            compose.setContent {
                val state by controller.state.collectAsState()
                StatForgeTheme { StatForgeScreen(state, controller, false) }
            }
            compose.runOnIdle { controller.start() }
            compose.waitUntil(10_000) { controller.state.value.connection == Connection.Ready && !controller.state.value.busy }
            compose.onNodeWithTag("sample_sample.test").performClick()
            compose.waitUntil(10_000) { controller.state.value.rows != null && !controller.state.value.busy }
            compose.onNodeWithTag("column_header_0").performScrollTo().performClick()
            compose.waitUntil(10_000) { controller.state.value.inspectedColumn != null && !controller.state.value.busy }
            compose.onNodeWithTag("column_edit_tools").performScrollTo().performClick()
            compose.onNodeWithTag("rename_options").performScrollTo().performClick()
            compose.onNodeWithTag("rename_input").performScrollTo().performTextReplacement("new score")
            compose.onNodeWithTag("rename_review").performScrollTo().performClick()
            compose.onNodeWithTag("confirm_rename").assertExists()
            compose.onNodeWithTag("cancel_rename").performClick()
            compose.onNodeWithTag("confirm_rename").assertDoesNotExist()
            compose.runOnIdle { assertEquals("score", controller.state.value.dataset?.columns?.single()?.name) }
        } finally { compose.runOnIdle { controller.close() } }
    }

    @Test fun measurementChangeRequiresConfirmationAndCancelPreservesData() {
        val fake = FakeEngineGateway()
        val controller = WorkspaceController(false) { fake }
        try {
            compose.setContent {
                val state by controller.state.collectAsState()
                StatForgeTheme { StatForgeScreen(state, controller, false) }
            }
            compose.runOnIdle { controller.start() }
            compose.waitUntil(10_000) { controller.state.value.connection == Connection.Ready && !controller.state.value.busy }
            compose.onNodeWithTag("sample_sample.test").performClick()
            compose.waitUntil(10_000) { controller.state.value.rows != null && !controller.state.value.busy }
            compose.onNodeWithTag("column_header_0").performScrollTo().performClick()
            compose.waitUntil(10_000) { controller.state.value.inspectedColumn != null && !controller.state.value.busy }
            compose.onNodeWithTag("column_edit_tools").performScrollTo().performClick()
            compose.onNodeWithTag("measure_options").performScrollTo().performClick()
            compose.onNodeWithTag("measure_ordinal").performScrollTo().performClick()
            compose.onNodeWithTag("confirm_measure").assertExists()
            compose.onNodeWithTag("cancel_measure").performClick()
            compose.onNodeWithTag("confirm_measure").assertDoesNotExist()
            compose.runOnIdle { assertEquals("scale", controller.state.value.dataset?.columns?.single()?.measure) }
        } finally { compose.runOnIdle { controller.close() } }
    }

    @Test fun catalogSearchFindsMethodByIdentifierWithinTierAndFamily() {
        val controller = WorkspaceController(false) { FakeEngineGateway() }
        try {
            compose.setContent {
                val state by controller.state.collectAsState()
                StatForgeTheme { StatForgeScreen(state, controller, false) }
            }
            compose.runOnIdle { controller.start() }
            compose.waitUntil(10_000) { controller.state.value.connection == Connection.Ready && !controller.state.value.busy }
            compose.runOnIdle { controller.loadSample("sample.test") }
            compose.waitUntil(10_000) { controller.state.value.dataset != null && !controller.state.value.busy }
            compose.runOnIdle { controller.navigate(Workspace.Analyze) }
            compose.onNodeWithTag("method_search").performTextInput("GENERAL.EXAMPLE")
            compose.onNodeWithText("general / example").assertExists()
            compose.onNodeWithTag("method_general.example.summary").assertExists().performClick()
            compose.runOnIdle { assertEquals("general.example.summary", controller.state.value.form?.method?.id) }
        } finally { compose.runOnIdle { controller.close() } }
    }

    @Test fun guidedModeHidesAdvancedOptionsUntilExpertModeIsEnabled() {
        val fake = FakeEngineGateway()
        val gateway = object : EngineGateway by fake {
            override fun listMethods() = fake.listMethods().replace(
                "\"options\":[]",
                "\"options\":[{\"key\":\"advanced_iterations\",\"type\":\"int\",\"default\":10,\"advanced\":true,\"label_id\":\"Iterasi lanjutan\",\"label_en\":\"Advanced iterations\"}]",
            )
        }
        val controller = WorkspaceController(false) { gateway }
        try {
            compose.setContent {
                val state by controller.state.collectAsState()
                StatForgeTheme { StatForgeScreen(state, controller, false) }
            }
            compose.runOnIdle { controller.start() }
            compose.waitUntil(10_000) { controller.state.value.connection == Connection.Ready && !controller.state.value.busy }
            compose.runOnIdle { controller.loadSample("sample.test") }
            compose.waitUntil(10_000) { controller.state.value.dataset != null && !controller.state.value.busy }
            compose.runOnIdle { controller.navigate(Workspace.Analyze) }
            compose.onNodeWithTag("method_general.example.summary").performScrollTo().performClick()
            compose.waitUntil(5_000) { controller.state.value.form != null }

            compose.onNodeWithTag("expert_mode_switch").assertIsOff()
            compose.onNodeWithText("Advanced iterations").assertDoesNotExist()
            compose.onNodeWithTag("expert_mode_switch").performClick().assertIsOn()
            compose.onNodeWithText("Advanced iterations").assertExists()
        } finally { compose.runOnIdle { controller.close() } }
    }

    @Test fun profileSelectionUsesExpressiveButtonGroupAndUpdatesTheForm() {
        val base = FakeEngineGateway()
        val gateway = object : EngineGateway by base {
            override fun listMethods() = base.listMethods().replace(
                "\"profiles_supported\":[\"neutral\"]",
                "\"profiles_supported\":[\"neutral\",\"spss\",\"stata\",\"eviews\"]",
            )
        }
        val controller = WorkspaceController(false) { gateway }
        try {
            compose.setContent {
                val state by controller.state.collectAsState()
                StatForgeTheme {
                    Box(Modifier.requiredWidth(360.dp).fillMaxHeight()) {
                        StatForgeScreen(state, controller, false)
                    }
                }
            }
            compose.runOnIdle { controller.start() }
            compose.waitUntil(10_000) { controller.state.value.connection == Connection.Ready && !controller.state.value.busy }
            compose.runOnIdle { controller.loadSample("sample.test") }
            compose.waitUntil(10_000) { controller.state.value.dataset != null && !controller.state.value.busy }
            compose.runOnIdle { controller.navigate(Workspace.Analyze) }
            compose.onNodeWithTag("method_general.example.summary").performScrollTo().performClick()
            compose.waitUntil(5_000) { controller.state.value.form != null }
            compose.onNodeWithTag("profile_group").assertExists()
            compose.onNodeWithText("spss").performClick()
            compose.waitUntil(5_000) { controller.state.value.form?.profile == "spss" }
        } finally { compose.runOnIdle { controller.close() } }
    }

    @Test fun sampleTemplateIsReviewableAndDoesNotRunAutomatically() {
        val fake = FakeEngineGateway()
        val gateway = object : EngineGateway by fake {
            override fun listSampleDatasets() = """[{"id":"sample.test","title_id":"Contoh","title_en":"Example","description_id":"","description_en":"","suitable_for":["general.example.summary"],"quick_templates":[{"sample_id":"sample.test","template_id":"sample.test.summary.v1","template_version":1,"method_id":"general.example.summary","profile":"neutral","roles":{"variables":["score"]},"options":{}}]}]"""
        }
        val controller = WorkspaceController(false) { gateway }
        try {
            compose.setContent {
                val state by controller.state.collectAsState()
                StatForgeTheme { StatForgeScreen(state, controller, false) }
            }
            compose.runOnIdle { controller.start() }
            compose.waitUntil(10_000) { controller.state.value.connection == Connection.Ready && !controller.state.value.busy }
            compose.onNodeWithTag("sample_sample.test").performClick()
            compose.waitUntil(10_000) { controller.state.value.dataset != null && !controller.state.value.busy }
            compose.onNodeWithTag("sample_method_general.example.summary").performScrollTo().assertTextContains("prefill for review", substring = true).performClick()
            compose.waitUntil(10_000) { controller.state.value.validation?.ok == true && !controller.state.value.validating }
            compose.runOnIdle {
                assertEquals(listOf("score"), controller.state.value.form?.roles?.get("variables"))
                assertEquals(0, fake.session.runCount)
            }
        } finally { compose.runOnIdle { controller.close() } }
    }

    @Test fun sampleQuickTemplateReachesFirstResultInThreeTaps() {
        val fake = FakeEngineGateway()
        val gateway = object : EngineGateway by fake {
            override fun listSampleDatasets() = """[{"id":"sample.test","title_id":"Contoh","title_en":"Example","description_id":"Test","description_en":"Test","suitable_for":["general.example.summary"],"quick_templates":[{"sample_id":"sample.test","template_id":"sample.test.summary.v1","template_version":1,"method_id":"general.example.summary","profile":"neutral","roles":{"variables":["score"]},"options":{}}]}]"""
        }
        val controller = WorkspaceController(indonesian = false) { gateway }
        try {
            compose.setContent {
                val state by controller.state.collectAsState()
                StatForgeTheme { StatForgeScreen(state, controller, indonesian = false) }
            }
            compose.runOnIdle { controller.start() }
            compose.waitUntil(10_000) { controller.state.value.connection == Connection.Ready && !controller.state.value.busy }

            // Tap 1: load the built-in sample.
            compose.onNodeWithTag("sample_sample.test").performClick()
            compose.waitUntil(10_000) { controller.state.value.dataset != null && !controller.state.value.busy }
            // Tap 2: choose the sample's typed template; it fills a reviewable form, not a run.
            compose.onNodeWithTag("sample_method_general.example.summary").performScrollTo()
                .assertTextContains("prefill for review", substring = true).performClick()
            compose.waitUntil(10_000) { controller.state.value.validation?.ok == true && !controller.state.value.validating }
            compose.runOnIdle {
                assertEquals(listOf("score"), controller.state.value.form?.roles?.get("variables"))
                assertEquals(0, fake.session.runCount)
            }
            // Tap 3: explicitly run the already reviewed, validated template.
            compose.onNodeWithTag("analysis_actions").performScrollTo()
            compose.onNodeWithTag("run_analysis").performScrollTo().assertIsEnabled().performClick()
            compose.waitUntil(10_000) { controller.state.value.workspace == Workspace.Output && controller.state.value.result != null && !controller.state.value.busy }
            compose.runOnIdle {
                assertEquals(1, fake.session.runCount)
                assertEquals("general.example.summary", controller.state.value.result?.methodId)
            }
            compose.onNodeWithTag("result_block_summary").assertExists()
            compose.onNodeWithTag("result_table_content_summary").assertExists()
        } finally { compose.runOnIdle { controller.close() } }
    }

    @Test fun importReplacementCanBeCancelledBeforeOpeningPicker() {
        val controller = WorkspaceController(false) { FakeEngineGateway() }
        try {
            compose.setContent {
                val state by controller.state.collectAsState()
                StatForgeTheme { StatForgeScreen(state, controller, false) }
            }
            compose.runOnIdle { controller.start() }
            compose.waitUntil(5000) { controller.state.value.connection == Connection.Ready && !controller.state.value.busy }
            compose.onNodeWithTag("sample_sample.test").performClick()
            compose.waitUntil(5000) { controller.state.value.dataset != null && !controller.state.value.busy }
            compose.onNodeWithTag("import_data").performClick()
            compose.onNodeWithTag("confirm_import").assertExists()
            compose.onNodeWithTag("cancel_import").performClick()
            compose.onNodeWithTag("confirm_import").assertDoesNotExist()
            compose.runOnIdle { assertEquals("test-dataset", controller.state.value.dataset?.datasetId) }
        } finally { compose.runOnIdle { controller.close() } }
    }

    @Test fun sampleCanBeChangedOnlyAfterConfirmation() {
        val gateway = FakeEngineGateway()
        val controller = WorkspaceController(false) { gateway }
        val context = InstrumentationRegistry.getInstrumentation().targetContext
        try {
            compose.setContent {
                val state by controller.state.collectAsState()
                StatForgeTheme { StatForgeScreen(state, controller, false) }
            }
            compose.runOnIdle { controller.start() }
            compose.waitUntil(10_000) { controller.state.value.connection == Connection.Ready && !controller.state.value.busy }
            compose.onNodeWithTag("sample_sample.test").performClick()
            compose.waitUntil(10_000) { controller.state.value.dataset != null && !controller.state.value.busy }
            compose.onNodeWithTag("toggle_samples").performScrollTo().performClick()
            compose.onNodeWithTag("sample_sample.test").performScrollTo().performClick()
            compose.onNodeWithTag("confirm_switch_sample").assertExists()
            compose.onNodeWithText(context.getString(R.string.cancel)).performClick()
            compose.runOnIdle { check(controller.state.value.dataset?.datasetId == "test-dataset") }
            compose.onNodeWithTag("sample_sample.test").performScrollTo().performClick()
            compose.onNodeWithTag("confirm_switch_sample").performClick()
            compose.waitUntil(10_000) { controller.state.value.dataset?.datasetId == "test-dataset" && !controller.state.value.busy }
            compose.onNodeWithTag("sample_sample.test").assertDoesNotExist()
        } finally { compose.runOnIdle { controller.close() } }
    }

    @Test fun sampleToResultAndAllWorkspaces() {
        clearCanvasDraftPreferences()
        val context = InstrumentationRegistry.getInstrumentation().targetContext
        val fake = FakeEngineGateway()
        val gateway = object : EngineGateway by fake {
            override fun listSampleDatasets() = """[{"id":"sample.test","title_id":"Contoh","title_en":"Example","description_id":"Test","description_en":"Test","suitable_for":["general.example.summary"],"quick_templates":[{"sample_id":"sample.test","template_id":"sample.test.summary.v1","template_version":1,"method_id":"general.example.summary","profile":"neutral","roles":{"variables":["score"]},"options":{}}]}]"""
        }
        val controller = WorkspaceController(indonesian = false) { gateway }
        try {
            compose.setContent {
                val state by controller.state.collectAsState()
                StatForgeTheme { StatForgeScreen(state, controller, indonesian = false) }
            }
            compose.runOnIdle { controller.start() }
            compose.waitUntil(10_000) { controller.state.value.connection == Connection.Ready && !controller.state.value.busy }

            // Each destination must render its own functional surface, not only a selected nav item.
            listOf(Workspace.Data, Workspace.Analyze, Workspace.Canvas, Workspace.Output).forEach { workspace ->
                compose.onNodeWithTag("workspace_${workspace.name}").performClick()
                compose.waitUntil(5_000) { controller.state.value.workspace == workspace }
                when (workspace) {
                    Workspace.Data -> compose.onNodeWithTag("sample_sample.test").assertExists()
                    Workspace.Analyze -> compose.onNodeWithText(context.getString(R.string.select_data_first)).assertExists()
                    Workspace.Canvas -> {
                        compose.onNodeWithTag("construct_name_input").performTextInput("Outcome")
                        compose.onNodeWithTag("add_construct").performClick()
                        compose.onNodeWithText("1. Outcome").performScrollTo().assertExists()
                        compose.onNodeWithTag("sketch_node_0").assertExists()
                        compose.onNodeWithTag("sketch_diagram").assertExists()
                    }
                    Workspace.Output -> compose.onNodeWithText(context.getString(R.string.no_output)).assertExists()
                }
            }

            compose.onNodeWithTag("workspace_Data").performClick()
            compose.onNodeWithTag("sample_sample.test").performClick()
            compose.waitUntil(10_000) {
                controller.state.value.dataset != null && controller.state.value.rows != null && !controller.state.value.busy
            }

            // A loaded dataset enables the real method catalog and typed sample template.
            compose.onNodeWithTag("workspace_Analyze").performClick()
            compose.onNodeWithTag("method_search").assertExists()
            compose.onNodeWithTag("method_general.example.summary").performScrollTo().assertExists()
            compose.onNodeWithTag("workspace_Data").performClick()
            compose.onNodeWithTag("sample_method_general.example.summary").performScrollTo()
                .assertTextContains("prefill for review", substring = true).performClick()
            compose.waitUntil(10_000) { controller.state.value.validation?.ok == true && !controller.state.value.validating }
            compose.runOnIdle { assertEquals(listOf("score"), controller.state.value.form?.roles?.get("variables")) }

            // One tap loads the sample, one selects its reviewable template, one explicitly runs it.
            compose.onNodeWithTag("analysis_actions").performScrollTo()
            compose.onNodeWithTag("run_analysis").performScrollTo().assertIsEnabled().performClick()
            compose.waitUntil(10_000) { controller.state.value.workspace == Workspace.Output && controller.state.value.result != null && !controller.state.value.busy }
            compose.runOnIdle { assertEquals(1, fake.session.runCount) }

            // Verify real, retained content in Data, Analyze, Canvas and Output after the fake run.
            listOf(Workspace.Data, Workspace.Analyze, Workspace.Canvas, Workspace.Output).forEach { workspace ->
                compose.onNodeWithTag("workspace_${workspace.name}").performClick()
                compose.waitUntil(5_000) { controller.state.value.workspace == workspace }
                when (workspace) {
                    Workspace.Data -> {
                        compose.onNodeWithTag("data_list").performScrollToNode(hasTestTag("data_cell_0_0"))
                        compose.onNodeWithTag("data_cell_0_0").assertExists()
                    }
                    Workspace.Analyze -> compose.onNodeWithTag("run_analysis").assertExists()
                    Workspace.Canvas -> {
                        compose.onNodeWithTag("sketch_node_0").assertTextContains("Outcome")
                        compose.onNodeWithTag("sketch_diagram").assertExists()
                    }
                    Workspace.Output -> {
                        compose.onNodeWithTag("result_block_summary").assertExists()
                        compose.onNodeWithTag("result_table_content_summary").assertExists()
                    }
                }
            }
            compose.onNodeWithTag("result_toggle_summary").performClick()
            compose.onNodeWithTag("result_table_content_summary").assertDoesNotExist()
            compose.onNodeWithTag("result_toggle_summary").performClick()
            compose.onNodeWithTag("result_table_content_summary").assertExists()
        } finally {
            compose.runOnIdle { controller.close() }
            compose.waitUntil(10_000) { fake.session.closed }
            clearCanvasDraftPreferences()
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
    @Test fun implementedMethodWithoutProfileIsNotADeadButton() {
        val controller = WorkspaceController(false) { null }
        val context = InstrumentationRegistry.getInstrumentation().targetContext
        val method = ContractJson.methods(FakeEngineGateway().listMethods()).methods.single().copy(profilesSupported = emptyList())
        val dataset = DatasetInfo("d", "Data", 0, 0, 1, false, false, false, splitColumns = emptyList(), columns = emptyList())
        try {
            compose.setContent { StatForgeTheme { StatForgeScreen(WorkspaceState(connection = Connection.Ready, workspace = Workspace.Analyze, dataset = dataset, methods = listOf(method)), controller, false) } }
            compose.onNodeWithTag("method_${method.id}").assertIsNotEnabled()
            compose.onNodeWithText(method.titleEn + " · " + context.getString(R.string.method_no_profile)).assertExists()
            compose.onNodeWithText(method.descriptionEn).assertExists()
        } finally { compose.runOnIdle { controller.close() } }
    }

    @Test fun wideSlotPickerSearchAndPaginationPreserveSelection() {
        val fake = FakeEngineGateway()
        val columns = (0..60).joinToString(",") { """{"index":$it,"name":"c$it","label":"Column $it","dtype":"f64","measure":"scale","value_labels":{},"user_missing":[],"n_missing":0}""" }
        val session = object : EngineSession by fake.session {
            override fun loadSampleDataset(sampleId: String) = """{"dataset_id":"wide","name":"Wide","n_rows":1,"n_cols":61,"revision":1,"can_undo":false,"can_redo":false,"filter_active":false,"split_cols":[],"columns":[$columns]}"""
            override fun datasetRows(datasetId: String, offset: Long, limit: Int, cols: IntArray): String {
                val window = cols.joinToString(",") { """{"index":$it,"name":"c$it","values":[1],"user_missing_flags":[false]}""" }
                return """{"dataset_id":"wide","revision":1,"offset":0,"row_count":1,"columns":[$window]}"""
            }
        }
        val gateway = object : EngineGateway by fake {
            override fun newSession() = session
        }
        val controller = WorkspaceController(false) { gateway }
        try {
            compose.setContent {
                val state by controller.state.collectAsState()
                StatForgeTheme { StatForgeScreen(state, controller, false) }
            }
            compose.runOnIdle { controller.start() }
            compose.waitUntil(10_000) { controller.state.value.connection == Connection.Ready && !controller.state.value.busy }
            compose.runOnIdle { controller.loadSample("sample.test") }
            compose.waitUntil(10_000) { controller.state.value.dataset != null && !controller.state.value.busy }
            compose.runOnIdle { controller.chooseMethod(controller.state.value.methods.single()) }
            compose.onNodeWithTag("slot_open_variables").performScrollTo().performClick()
            compose.onNodeWithTag("slot_variables_0").performScrollTo().performClick()
            compose.onNodeWithTag("slot_page_actions_variables").performScrollTo()
            compose.onNodeWithTag("slot_next_variables").performScrollTo().performClick()
            compose.onNodeWithTag("slot_variables_30").performScrollTo().assertIsNotEnabled()
            compose.onNodeWithTag("slot_search_variables").performScrollTo().performTextInput("Column 60")
            compose.onNodeWithTag("slot_search_variables").performImeAction()
            compose.onNodeWithTag("slot_search_variables").assertIsNotFocused()
            compose.onNodeWithTag("slot_variables_60").performScrollTo().assertExists().assertIsNotEnabled()
            compose.runOnIdle { check(controller.state.value.form?.roles?.get("variables") == listOf("c0")) }
            compose.onNodeWithTag("slot_remove_variables_0").performScrollTo().assertTextContains("c0", substring = true).performClick()
            compose.runOnIdle { check(controller.state.value.form?.roles?.get("variables").orEmpty().isEmpty()) }
            compose.onNodeWithTag("slot_variables_60").performScrollTo().assertIsEnabled()
            compose.onNodeWithTag("slot_search_variables").performScrollTo().performTextReplacement("")
            compose.onNodeWithTag("slot_variables_0").performScrollTo().assertIsOff()
        } finally { compose.runOnIdle { controller.close() } }
    }

    @Test fun staleOutputExportErrorIsVisible() {
        val controller = WorkspaceController(false) { null }
        try {
            compose.setContent {
                val state by controller.state.collectAsState()
                StatForgeTheme { StatForgeScreen(state.copy(connection = Connection.Ready), controller, false) }
            }
            compose.runOnIdle { controller.reportStaleOutputExport() }
            compose.onNodeWithText("The result changed; start the export again.").assertExists()
        } finally { compose.runOnIdle { controller.close() } }
    }

    @Test fun denseChartOffersExactValuesWithoutDrawing() {
        val context = InstrumentationRegistry.getInstrumentation().targetContext
        val numbers = (1..5001).joinToString(",")
        val block = Json.parseToJsonElement("""{"series":[{"kind":"points","x":[$numbers],"y":[$numbers]}]}""").jsonObject
        compose.setContent { StatForgeTheme { ResultChart(block) } }
        compose.onNodeWithText(context.getString(id.statforge.feature.output.R.string.chart_too_dense)).assertExists()
        compose.onNodeWithContentDescription(context.getString(id.statforge.feature.output.R.string.chart_description)).assertDoesNotExist()
        compose.onNodeWithText(context.getString(id.statforge.feature.output.R.string.show_chart_values)).performClick()
        compose.onNodeWithText("x=1 · y=1").assertExists()
    }

    @Test fun fiveThousandPointChartRendersAtBoundAndRetainsAccessibleValues() {
        val context = InstrumentationRegistry.getInstrumentation().targetContext
        val numbers = (1..5_000).joinToString(",")
        val block = Json.parseToJsonElement("""{"series":[{"kind":"points","x":[$numbers],"y":[$numbers]}]}""").jsonObject
        compose.setContent { StatForgeTheme { ResultChart(block) } }
        compose.onNodeWithContentDescription(context.getString(id.statforge.feature.output.R.string.chart_description)).assertIsDisplayed()
        compose.onNodeWithText(context.getString(id.statforge.feature.output.R.string.chart_too_dense)).assertDoesNotExist()
        compose.onNodeWithText(context.getString(id.statforge.feature.output.R.string.show_chart_values)).performClick()
        compose.onNodeWithText("x=1 · y=1").assertExists()
    }

    @Test fun unscalableChartStillOffersExactValues() {
        val context = InstrumentationRegistry.getInstrumentation().targetContext
        val block = Json.parseToJsonElement("""{"series":[{"kind":"points","x":[-1e308,1e308],"y":[0,1]}]}""").jsonObject
        compose.setContent { StatForgeTheme { Column(Modifier.verticalScroll(rememberScrollState())) { ResultChart(block) } } }
        compose.onNodeWithText(context.getString(id.statforge.feature.output.R.string.chart_unavailable)).assertExists()
        compose.onNodeWithContentDescription(context.getString(id.statforge.feature.output.R.string.chart_description)).assertDoesNotExist()
        compose.onNodeWithText(context.getString(id.statforge.feature.output.R.string.show_chart_values)).performScrollTo().performClick()
        compose.onNodeWithText("x=-1e308 · y=0").performScrollTo().assertExists()
        compose.onNodeWithText("x=1e308 · y=1").performScrollTo().assertExists()
    }

    @Test fun chartDisclosesInvalidConfidenceBounds() {
        val context = InstrumentationRegistry.getInstrumentation().targetContext
        val block = Json.parseToJsonElement("""{"type":"chart","series":[{"kind":"line","x":[1],"y":[3],"lo":[5],"hi":[2]}]}""").jsonObject
        compose.setContent { StatForgeTheme { ResultChart(block) } }
        compose.onNodeWithText(context.getString(id.statforge.feature.output.R.string.chart_invalid_coordinates)).assertExists()
    }

    @Test fun chartDisclosesMalformedFieldsEvenWithoutDisplayablePoints() {
        val context = InstrumentationRegistry.getInstrumentation().targetContext
        val block = Json.parseToJsonElement("""{"type":"chart","series":[{"kind":"line","x":["invalid"],"y":[3]}]}""").jsonObject
        compose.setContent { StatForgeTheme { ResultChart(block) } }
        compose.onNodeWithText(context.getString(id.statforge.feature.output.R.string.chart_invalid_coordinates)).assertExists()
        compose.onNodeWithText(context.getString(id.statforge.feature.output.R.string.chart_unavailable)).assertExists()
    }

    @Test fun resultTableExplainsUnsupportedShapesAndValues() {
        val controller = WorkspaceController(false) { null }
        val context = InstrumentationRegistry.getInstrumentation().targetContext
        val result = ContractJson.result("""{"contract":"1.0","method_id":"test","profile":"neutral","seed":0,"engine_version":"test","options_effective":{},"warnings":[],"blocks":[{"type":"table","id":"bad","columns":[{"key":"v","label":"Value","format":"num"}],"rows":[[{"unknown":1}],[]],"notes":[]}],"references":[]}""")
        try {
            compose.setContent { StatForgeTheme { StatForgeScreen(WorkspaceState(connection = Connection.Ready, workspace = Workspace.Output, result = result), controller, false) } }
            compose.onNodeWithText(context.getString(R.string.table_shape_unsupported)).performScrollTo().assertExists()
            compose.onNodeWithText(context.getString(R.string.result_cell_unsupported)).performScrollTo().assertExists()
        } finally { compose.runOnIdle { controller.close() } }
    }

    @Test fun recodeMissingTargetAndDuplicateNumericKeyAreExplicit() {
        val dataset = ContractJson.dataset("""{"dataset_id":"d","name":"D","n_rows":0,"n_cols":1,"revision":1,"can_undo":false,"can_redo":false,"filter_active":false,"split_cols":[],"columns":[{"index":0,"name":"x","dtype":"f64","measure":"scale","n_missing":0}]}""")
        var count = 0
        compose.setContent { StatForgeTheme { RecodeColumnDialog(dataset, dataset.columns.first(), false,
            onDismiss = {}, onReview = { _, _, rules, _ -> count = rules.size }) } }
        compose.onNodeWithTag("recode_output").performScrollTo().performTextInput("coded")
        compose.onNodeWithTag("recode_output").performImeAction()
        compose.onNodeWithTag("recode_from").performScrollTo().performTextInput("0")
        compose.onNodeWithTag("recode_from").performImeAction()
        compose.onNodeWithTag("recode_to_missing").performScrollTo().performClick()
        compose.onNodeWithTag("recode_to").assertDoesNotExist()
        compose.onNodeWithTag("recode_add").performScrollTo().assertIsEnabled().performClick()
        compose.onNodeWithTag("recode_from").performScrollTo().performTextReplacement("-0.0")
        compose.onNodeWithTag("recode_from").performImeAction()
        compose.onNodeWithTag("recode_to_missing").performScrollTo().performClick()
        compose.onNodeWithTag("recode_add").performScrollTo().assertIsNotEnabled()
        compose.onNodeWithTag("recode_review").assertIsNotEnabled()
        compose.onNodeWithTag("recode_discard_draft").performScrollTo().performClick()
        compose.onNodeWithTag("recode_review").assertIsEnabled().performClick()
        compose.runOnIdle { assertEquals(1, count) }
    }

    @Test fun filterSecondConditionRequiresValidValueAndReview() {
        val column = ContractJson.dataset("""{"dataset_id":"d","name":"D","n_rows":0,"n_cols":1,"revision":1,"can_undo":false,"can_redo":false,"filter_active":false,"split_cols":[],"columns":[{"index":0,"name":"score","dtype":"i64","measure":"scale","n_missing":0}]}""").columns.first()
        var result: List<String>? = null
        compose.setContent { StatForgeTheme { CaseFilterDialog(column, false, false, onDismiss = {},
            onReview = { op, value, _, second, value2, logic -> result = listOf(op, value, second.orEmpty(), value2, logic) }) } }
        compose.onNodeWithTag("filter_value").performScrollTo().performTextInput("1")
        compose.onNodeWithTag("filter_value").performImeAction()
        compose.onNodeWithTag("filter_second_toggle").performScrollTo().performClick()
        val context = InstrumentationRegistry.getInstrumentation().targetContext
        compose.onNodeWithTag("filter_second_op_eq").assertContentDescriptionEquals(
            context.getString(R.string.filter_condition_accessible, 2, context.getString(R.string.filter_eq)))
        compose.onNodeWithTag("filter_review").assertIsNotEnabled()
        compose.onNodeWithTag("filter_logic_or").performScrollTo().performClick()
        compose.onNodeWithTag("filter_second_value").performScrollTo().performTextInput("5")
        compose.onNodeWithTag("filter_second_value").performImeAction()
        compose.onNodeWithTag("filter_review").assertIsEnabled().performClick()
        compose.runOnIdle { assertEquals(listOf("eq", "1", "eq", "5", "or"), result) }
    }

    @Test fun recodeTypeCannotChangeWhileRulesWouldBeLost() {
        val dataset = ContractJson.dataset("""{"dataset_id":"d","name":"D","n_rows":0,"n_cols":1,"revision":1,"can_undo":false,"can_redo":false,"filter_active":false,"split_cols":[],"columns":[{"index":0,"name":"x","dtype":"str","measure":"nominal","n_missing":0}]}""")
        compose.setContent { StatForgeTheme { RecodeColumnDialog(dataset, dataset.columns.first(), false,
            onDismiss = {}, onReview = { _, _, _, _ -> }) } }
        compose.onNodeWithTag("recode_output").performScrollTo().performTextInput("coded")
        compose.onNodeWithTag("recode_output").performImeAction()
        compose.onNodeWithTag("recode_add").performScrollTo().assertIsEnabled().performClick()
        compose.onNodeWithTag("recode_type_i64").assertIsNotEnabled()
        compose.onNodeWithTag("recode_remove_0").performScrollTo().performClick()
        compose.onNodeWithTag("recode_type_i64").assertIsEnabled()
    }

    @Test fun recodeTypedRuleRequiresReviewAndCanBeCancelled() {
        val controller = WorkspaceController(false) { null }
        val context = InstrumentationRegistry.getInstrumentation().targetContext
        val dataset = ContractJson.dataset("""{"dataset_id":"d","name":"D","n_rows":0,"n_cols":1,"revision":1,"can_undo":false,"can_redo":false,"filter_active":false,"split_cols":[],"columns":[{"index":0,"name":"group","dtype":"str","measure":"nominal","n_missing":0}]}""")
        try {
            compose.setContent { StatForgeTheme { StatForgeScreen(WorkspaceState(connection = Connection.Ready, dataset = dataset,
                inspectedColumn = InspectedColumn(dataset.columns.first(), parseColumnProfile("{}"))), controller, false) } }
            compose.onNodeWithTag("column_edit_tools").performScrollTo().performClick()
            compose.onNodeWithTag("recode_column").performScrollTo().performClick()
            compose.onNodeWithTag("recode_output").performScrollTo().performTextInput("coded")
            compose.onNodeWithTag("recode_output").performImeAction()
            compose.onNodeWithTag("recode_type_i64").performScrollTo().performClick()
            compose.onNodeWithTag("recode_from").performScrollTo().performTextInput("A")
            compose.onNodeWithTag("recode_to").performScrollTo().performTextInput("1")
            compose.onNodeWithTag("recode_to").performImeAction()
            compose.onNodeWithTag("recode_to").assertIsNotFocused()
            compose.onNodeWithTag("recode_add").performScrollTo().assertIsEnabled().performClick()
            compose.onNodeWithTag("recode_review").performClick()
            compose.onNodeWithText(context.getString(R.string.recode_review_rule, 1, "\"A\"", "1")).assertExists()
            compose.onNodeWithTag("confirm_recode").assertExists()
            compose.onNodeWithTag("cancel_recode").performClick()
            compose.onNodeWithTag("confirm_recode").assertDoesNotExist()
        } finally { compose.runOnIdle { controller.close() } }
    }

    @Test fun dummyColumnsExplainReferenceAndRequireConfirmation() {
        val controller = WorkspaceController(false) { null }
        val context = InstrumentationRegistry.getInstrumentation().targetContext
        val dataset = ContractJson.dataset("""{"dataset_id":"d","name":"D","n_rows":0,"n_cols":1,"revision":1,"can_undo":false,"can_redo":false,"filter_active":false,"split_cols":[],"columns":[{"index":0,"name":"group","dtype":"str","measure":"nominal","n_missing":0}]}""")
        try {
            compose.setContent { StatForgeTheme { StatForgeScreen(WorkspaceState(connection = Connection.Ready, dataset = dataset,
                inspectedColumn = InspectedColumn(dataset.columns.first(), parseColumnProfile("{}"))), controller, false) } }
            compose.onNodeWithTag("column_edit_tools").performScrollTo().performClick()
            compose.onNodeWithTag("dummy_column").performScrollTo().performClick()
            compose.onNodeWithTag("dummy_review").assertIsNotEnabled()
            compose.onNodeWithTag("dummy_prefix").performScrollTo().performTextInput("g")
            compose.onNodeWithTag("dummy_prefix").performImeAction()
            compose.onNodeWithTag("dummy_prefix").assertIsNotFocused()
            compose.onNodeWithTag("dummy_drop_first").performScrollTo().assertIsOff().performClick().assertIsOn()
            compose.onNodeWithTag("dummy_include_missing").performScrollTo().assertIsOff().performClick().assertIsOn()
            compose.onNodeWithTag("dummy_review").performClick()
            compose.onNodeWithText(context.getString(R.string.dummy_review_drop)).assertExists()
            compose.onNodeWithText(context.getString(R.string.dummy_review_missing)).assertExists()
            compose.onNodeWithTag("confirm_dummy").assertExists()
            compose.onNodeWithTag("cancel_dummy").performClick()
            compose.onNodeWithTag("confirm_dummy").assertDoesNotExist()
        } finally { compose.runOnIdle { controller.close() } }
    }

    @Test fun computedColumnRequiresReviewAndCanBeCancelled() {
        val controller = WorkspaceController(false) { null }
        val dataset = ContractJson.dataset("""{"dataset_id":"d","name":"D","n_rows":0,"n_cols":1,"revision":1,"can_undo":false,"can_redo":false,"filter_active":false,"split_cols":[],"columns":[{"index":0,"name":"x","dtype":"f64","measure":"scale","n_missing":0}]}""")
        try {
            compose.setContent { StatForgeTheme { StatForgeScreen(WorkspaceState(connection = Connection.Ready, dataset = dataset), controller, false) } }
            compose.onNodeWithTag("compute_column").performScrollTo().performClick()
            compose.onNodeWithTag("compute_review").assertIsNotEnabled()
            compose.onNodeWithTag("compute_name").performTextInput("new")
            compose.onNodeWithTag("compute_expression").performTextInput("lag(x)")
            compose.onNodeWithTag("compute_expression").performImeAction()
            compose.onNodeWithTag("compute_expression").assertIsNotFocused()
            compose.onNodeWithTag("compute_review").performClick()
            compose.onNodeWithTag("compute_review_expression").assertTextContains("lag(x)")
            compose.onNodeWithTag("confirm_compute").assertExists()
            compose.onNodeWithTag("cancel_compute").performClick()
            compose.onNodeWithTag("confirm_compute").assertDoesNotExist()
        } finally { compose.runOnIdle { controller.close() } }
    }

    @Test fun missingCaseFilterNeedsNoValue() {
        val column = DatasetColumn(0, "score", dtype = "i64", measure = "scale", missingCount = 0)
        var reviewed: Pair<String, String>? = null
        compose.setContent { StatForgeTheme { CaseFilterDialog(column, true, false, onDismiss = {}, onReview = { op, input, _, _, _, _ -> reviewed = op to input }) } }
        compose.onNodeWithTag("filter_op_is_missing").performScrollTo().performClick()
        compose.onNodeWithTag("filter_value").assertDoesNotExist()
        compose.onNodeWithTag("filter_review").assertIsEnabled().performClick()
        compose.runOnIdle { assertEquals("is_missing" to "", reviewed) }
    }

    @Test fun filterSecondColumnSearchFindsItemsBeyondFirstTwenty() {
        val columns = (0..24).map { DatasetColumn(it, "column$it", dtype = "i64", measure = "scale", missingCount = 0) }
        val dataset = DatasetInfo("d", "D", 0, columns.size, 1, false, false, false, null, emptyList(), columns)
        var selected: String? = null
        compose.setContent { StatForgeTheme { CaseFilterDialog(columns.first(), false, false, onDismiss = {},
            onReview = { _, _, column, _, _, _ -> selected = column?.name }, dataset = dataset) } }
        compose.onNodeWithTag("filter_value").performScrollTo().performTextInput("1")
        compose.onNodeWithTag("filter_value").performImeAction()
        compose.onNodeWithTag("filter_second_toggle").performScrollTo().performClick()
        compose.onNodeWithTag("filter_second_choose_column").performScrollTo().performClick()
        compose.onNodeWithTag("filter_second_column_24").assertDoesNotExist()
        compose.onNodeWithTag("filter_second_search").performScrollTo().performTextInput("column24")
        compose.onNodeWithTag("filter_second_search").performImeAction()
        compose.onNodeWithTag("filter_second_column_24").performScrollTo().performClick()
        compose.onNodeWithTag("filter_second_value").performScrollTo().performTextInput("2")
        compose.onNodeWithTag("filter_second_value").performImeAction()
        compose.onNodeWithTag("filter_review").performClick()
        compose.runOnIdle { assertEquals("column24", selected) }
    }

    @Test fun pairedFilterSelectsAnotherTypedColumnAndShowsItInReview() {
        val controller = WorkspaceController(false) { null }
        val context = InstrumentationRegistry.getInstrumentation().targetContext
        val dataset = ContractJson.dataset("""{"dataset_id":"d","name":"D","n_rows":0,"n_cols":2,"revision":1,"can_undo":false,"can_redo":false,"filter_active":true,"split_cols":[],"columns":[{"index":0,"name":"score","dtype":"i64","measure":"scale","n_missing":0},{"index":1,"name":"eligible","dtype":"bool","measure":"nominal","n_missing":0}]}""")
        try {
            compose.setContent { StatForgeTheme { StatForgeScreen(WorkspaceState(connection = Connection.Ready, dataset = dataset,
                inspectedColumn = InspectedColumn(dataset.columns.first(), parseColumnProfile("{}"))), controller, false) } }
            compose.onNodeWithTag("column_edit_tools").performScrollTo().performClick()
            compose.onNodeWithTag("filter_column").performScrollTo().performClick()
            compose.onNodeWithTag("filter_value").performScrollTo().performTextInput("12")
            compose.onNodeWithTag("filter_value").performImeAction()
            compose.onNodeWithTag("filter_second_toggle").performScrollTo().performClick()
            compose.onNodeWithTag("filter_second_choose_column").performScrollTo().performClick()
            compose.onNodeWithTag("filter_review").assertIsNotEnabled()
            compose.onNodeWithTag("filter_second_search").performScrollTo().performTextInput("eligible")
            compose.onNodeWithTag("filter_second_search").performImeAction()
            compose.onNodeWithTag("filter_second_column_1").performScrollTo().performClick()
            compose.onNodeWithTag("filter_second_bool_true").performScrollTo().performClick()
            compose.onNodeWithTag("filter_review").assertIsEnabled().performClick()
            compose.onNodeWithText(context.getString(R.string.filter_confirm_set, "eligible", context.getString(R.string.filter_eq))).assertExists()
            compose.onNodeWithText("true").assertExists()
            compose.onNodeWithTag("cancel_filter").performClick()
            compose.onNodeWithTag("confirm_filter").assertDoesNotExist()
        } finally { compose.runOnIdle { controller.close() } }
    }

    @Test fun pairedFilterSendsDifferentColumnAndTypedBooleanToGateway() {
        val fake = FakeEngineGateway()
        val sent = java.util.concurrent.atomic.AtomicReference<String?>(null)
        val source = """{"dataset_id":"d","name":"D","n_rows":0,"n_cols":2,"revision":1,"can_undo":false,"can_redo":false,"filter_active":false,"split_cols":[],"columns":[{"index":0,"name":"score","dtype":"i64","measure":"scale","n_missing":0},{"index":1,"name":"eligible","dtype":"bool","measure":"nominal","n_missing":0}]}"""
        val session = object : EngineSession by fake.session {
            override fun loadSampleDataset(sampleId: String) = source
            override fun datasetColumnProfile(datasetId: String, col: Int) = "{}"
            override fun datasetApply(datasetId: String, opJson: String): String {
                sent.set(opJson)
                return source.replace("\"revision\":1", "\"revision\":2").replace("\"filter_active\":false", "\"filter_active\":true")
            }
        }
        val controller = WorkspaceController(false) { object : EngineGateway by fake { override fun newSession() = session } }
        try {
            compose.setContent { val state by controller.state.collectAsState(); StatForgeTheme { StatForgeScreen(state, controller, false) } }
            compose.runOnIdle { controller.start() }
            compose.waitUntil(10_000) { controller.state.value.connection == Connection.Ready && !controller.state.value.busy }
            compose.runOnIdle { controller.loadSample("sample.test") }
            compose.waitUntil(10_000) { controller.state.value.dataset != null && !controller.state.value.busy }
            compose.runOnIdle { controller.inspectColumn(0) }
            compose.waitUntil(10_000) { controller.state.value.inspectedColumn != null && !controller.state.value.busy }
            compose.onNodeWithTag("column_edit_tools").performScrollTo().performClick()
            compose.onNodeWithTag("filter_column").performScrollTo().performClick()
            compose.onNodeWithTag("filter_value").performScrollTo().performTextInput("12")
            compose.onNodeWithTag("filter_value").performImeAction()
            compose.onNodeWithTag("filter_second_toggle").performScrollTo().performClick()
            compose.onNodeWithTag("filter_second_choose_column").performScrollTo().performClick()
            compose.onNodeWithTag("filter_second_column_1").performScrollTo().performClick()
            compose.onNodeWithTag("filter_second_bool_true").performScrollTo().performClick()
            compose.onNodeWithTag("filter_review").performClick()
            compose.onNodeWithTag("confirm_filter").performClick()
            compose.waitUntil(10_000) { controller.state.value.dataset?.revision == 2L && !controller.state.value.busy }
            compose.runOnIdle {
                assertEquals("""{"op":"filter_group","logic":"and","conditions":[{"column":"score","comparison":"eq","value":12},{"column":"eligible","comparison":"eq","value":true}]}""", sent.get())
                assertTrue(controller.state.value.dataset!!.filterActive)
            }
        } finally { compose.runOnIdle { controller.close() } }
    }

    @Test fun pairedFilterConfirmationSendsReviewedConditionsToGateway() {
        val fake = FakeEngineGateway()
        val sent = java.util.concurrent.atomic.AtomicReference<String?>(null)
        val session = object : EngineSession by fake.session {
            override fun datasetApply(datasetId: String, opJson: String): String {
                sent.set(opJson)
                return fake.session.loadSampleDataset("sample.test").replace("\"revision\":1", "\"revision\":2")
                    .replace("\"filter_active\":false", "\"filter_active\":true")
            }
            override fun datasetRows(datasetId: String, offset: Long, limit: Int, cols: IntArray): String {
                val rows = fake.session.datasetRows(datasetId, offset, limit, cols)
                return if (sent.get() != null) rows.replace("\"revision\":1", "\"revision\":2") else rows
            }
        }
        val controller = WorkspaceController(false) { object : EngineGateway by fake { override fun newSession() = session } }
        try {
            compose.setContent { val state by controller.state.collectAsState(); StatForgeTheme { StatForgeScreen(state, controller, false) } }
            compose.runOnIdle { controller.start() }
            compose.waitUntil(10_000) { controller.state.value.connection == Connection.Ready && !controller.state.value.busy }
            compose.runOnIdle { controller.loadSample("sample.test") }
            compose.waitUntil(10_000) { controller.state.value.rows != null && !controller.state.value.busy }
            compose.runOnIdle { controller.inspectColumn(0) }
            compose.waitUntil(10_000) { controller.state.value.inspectedColumn != null && !controller.state.value.busy }
            compose.onNodeWithTag("column_edit_tools").performScrollTo().performClick()
            compose.onNodeWithTag("filter_column").performScrollTo().performClick()
            compose.onNodeWithTag("filter_value").performScrollTo().performTextInput("1")
            compose.onNodeWithTag("filter_value").performImeAction()
            compose.onNodeWithTag("filter_second_toggle").performScrollTo().performClick()
            compose.onNodeWithTag("filter_logic_or").performScrollTo().performClick()
            compose.onNodeWithTag("filter_second_value").performScrollTo().performTextInput("3")
            compose.onNodeWithTag("filter_second_value").performImeAction()
            compose.onNodeWithTag("filter_review").performClick()
            compose.onNodeWithTag("confirm_filter").performClick()
            compose.waitUntil(10_000) { controller.state.value.dataset?.revision == 2L && !controller.state.value.busy }
            compose.runOnIdle {
                assertEquals("""{"op":"filter_group","logic":"or","conditions":[{"column":"score","comparison":"eq","value":1},{"column":"score","comparison":"eq","value":3}]}""", sent.get())
                assertTrue(controller.state.value.dataset!!.filterActive)
            }
        } finally { compose.runOnIdle { controller.close() } }
    }

    @Test fun pairedCaseFilterReviewShowsBothValuesAndCanBeCancelled() {
        val controller = WorkspaceController(false) { null }
        val context = InstrumentationRegistry.getInstrumentation().targetContext
        val dataset = ContractJson.dataset("""{"dataset_id":"d","name":"D","n_rows":0,"n_cols":1,"revision":1,"can_undo":false,"can_redo":false,"filter_active":false,"split_cols":[],"columns":[{"index":0,"name":"score","dtype":"i64","measure":"scale","n_missing":0}]}""")
        try {
            compose.setContent { StatForgeTheme { StatForgeScreen(WorkspaceState(connection = Connection.Ready, dataset = dataset,
                inspectedColumn = InspectedColumn(dataset.columns.first(), parseColumnProfile("{}"))), controller, false) } }
            compose.onNodeWithTag("column_edit_tools").performScrollTo().performClick()
            compose.onNodeWithTag("filter_column").performScrollTo().performClick()
            compose.onNodeWithTag("filter_value").performScrollTo().performTextInput("12")
            compose.onNodeWithTag("filter_value").performImeAction()
            compose.onNodeWithTag("filter_second_toggle").performScrollTo().performClick()
            compose.onNodeWithTag("filter_logic_or").performScrollTo().performClick()
            compose.onNodeWithTag("filter_second_value").performScrollTo().performTextInput("20")
            compose.onNodeWithTag("filter_second_value").performImeAction()
            compose.onNodeWithTag("filter_review").performClick()
            compose.onNodeWithText("12").assertExists()
            compose.onNodeWithText("20").assertExists()
            compose.onNodeWithText(context.getString(R.string.filter_logic_or)).assertExists()
            compose.onNodeWithTag("confirm_filter").assertExists()
            compose.onNodeWithTag("cancel_filter").performClick()
            compose.onNodeWithTag("confirm_filter").assertDoesNotExist()
        } finally { compose.runOnIdle { controller.close() } }
    }

    @Test fun typedCaseFilterRequiresReviewAndCanBeCancelled() {
        val controller = WorkspaceController(false) { null }
        val dataset = ContractJson.dataset("""{"dataset_id":"d","name":"D","n_rows":0,"n_cols":1,"revision":1,"can_undo":false,"can_redo":false,"filter_active":false,"split_cols":[],"columns":[{"index":0,"name":"score","dtype":"i64","measure":"scale","n_missing":0}]}""")
        try {
            compose.setContent { StatForgeTheme { StatForgeScreen(WorkspaceState(connection = Connection.Ready, dataset = dataset,
                inspectedColumn = InspectedColumn(dataset.columns.first(), parseColumnProfile("{}"))), controller, false) } }
            compose.onNodeWithTag("column_edit_tools").performScrollTo().performClick()
            compose.onNodeWithTag("filter_column").performScrollTo().performClick()
            compose.onNodeWithTag("filter_value").performTextInput("12")
            compose.onNodeWithTag("filter_value").performImeAction()
            compose.onNodeWithTag("filter_value").assertIsNotFocused()
            compose.onNodeWithTag("filter_review").performClick()
            compose.onNodeWithTag("confirm_filter").assertExists()
            compose.onNodeWithText("12").assertExists()
            compose.onNodeWithTag("cancel_filter").performClick()
            compose.onNodeWithTag("confirm_filter").assertDoesNotExist()
        } finally { compose.runOnIdle { controller.close() } }
    }

    @Test fun splitSearchPreservesSelectionsAndClearsKeyboardFocus() {
        val columns = (0..24).map { DatasetColumn(it, "column$it", dtype = "i64", measure = "scale", missingCount = 0) }
        val dataset = DatasetInfo("d", "D", 0, columns.size, 1, false, false, false, null, emptyList(), columns)
        var reviewed: List<String>? = null
        compose.setContent { StatForgeTheme { SplitGroupDialog(dataset, false, onDismiss = {}, onReview = { reviewed = it }) } }
        compose.onNodeWithTag("split_column_0").performScrollTo().performClick()
        compose.onNodeWithTag("split_search").performScrollTo().performTextInput("column24")
        compose.onNodeWithTag("split_search").performImeAction()
        compose.onNodeWithTag("split_search").assertIsNotFocused()
        compose.onNodeWithTag("split_column_24").performScrollTo().performClick()
        compose.onNodeWithTag("split_review").performClick()
        compose.runOnIdle { assertEquals(listOf("column0", "column24"), reviewed) }
    }

    @Test fun splitGroupsPreserveSelectionOrderAndCanBeCancelled() {
        val controller = WorkspaceController(false) { null }
        val context = InstrumentationRegistry.getInstrumentation().targetContext
        val dataset = ContractJson.dataset("""{"dataset_id":"d","name":"D","n_rows":0,"n_cols":2,"revision":1,"can_undo":false,"can_redo":false,"filter_active":false,"split_cols":[],"columns":[{"index":0,"name":"region","dtype":"str","measure":"nominal","n_missing":0},{"index":1,"name":"year","dtype":"i64","measure":"scale","n_missing":0}]}""")
        try {
            compose.setContent { StatForgeTheme { StatForgeScreen(WorkspaceState(connection = Connection.Ready, dataset = dataset), controller, false) } }
            compose.onNodeWithTag("configure_split").performScrollTo().performClick()
            compose.onNodeWithTag("split_column_1").performScrollTo().performClick()
            compose.onNodeWithTag("split_column_0").performScrollTo().performClick()
            compose.onNodeWithText(context.getString(R.string.split_remove_selected, 1, "year")).assertExists()
            compose.onNodeWithText(context.getString(R.string.split_remove_selected, 2, "region")).assertExists()
            compose.onNodeWithTag("split_review").performClick()
            compose.onNodeWithTag("confirm_split").assertExists()
            compose.onNodeWithText("1. year").assertExists()
            compose.onNodeWithText("2. region").assertExists()
            compose.onNodeWithTag("cancel_split").performClick()
            compose.onNodeWithTag("confirm_split").assertDoesNotExist()
        } finally { compose.runOnIdle { controller.close() } }
    }

    @Test fun numericColumnWeightSelectionRequiresReview() {
        val controller = WorkspaceController(false) { null }
        val context = InstrumentationRegistry.getInstrumentation().targetContext
        val dataset = ContractJson.dataset("""{"dataset_id":"d","name":"D","n_rows":0,"n_cols":1,"revision":1,"can_undo":false,"can_redo":false,"filter_active":false,"split_cols":[],"columns":[{"index":0,"name":"freq","dtype":"i64","measure":"scale","n_missing":0}]}""")
        try {
            compose.setContent { StatForgeTheme { StatForgeScreen(WorkspaceState(connection = Connection.Ready, dataset = dataset,
                inspectedColumn = InspectedColumn(dataset.columns.first(), parseColumnProfile("{}"))), controller, false) } }
            compose.onNodeWithTag("column_edit_tools").performScrollTo().performClick()
            compose.onNodeWithTag("review_weight_column").performScrollTo().performClick()
            compose.onNodeWithText(context.getString(R.string.weight_set_confirmation, "freq")).assertExists()
            compose.onNodeWithTag("cancel_weight").performClick()
            compose.onNodeWithTag("confirm_weight").assertDoesNotExist()
        } finally { compose.runOnIdle { controller.close() } }
    }

    @Test fun frequencyWeightCanBeReviewedAndCancelled() {
        val controller = WorkspaceController(false) { null }
        val context = InstrumentationRegistry.getInstrumentation().targetContext
        val dataset = ContractJson.dataset("""{"dataset_id":"d","name":"D","n_rows":0,"n_cols":1,"revision":1,"can_undo":false,"can_redo":false,"filter_active":false,"weight_col":0,"split_cols":[],"columns":[{"index":0,"name":"freq","dtype":"i64","measure":"scale","n_missing":0}]}""")
        try {
            compose.setContent { StatForgeTheme { StatForgeScreen(WorkspaceState(connection = Connection.Ready, workspace = Workspace.Data, dataset = dataset), controller, false) } }
            compose.onNodeWithTag("clear_weight").performScrollTo().performClick()
            compose.onNodeWithText(context.getString(R.string.weight_clear_confirmation)).assertExists()
            compose.onNodeWithTag("cancel_weight").performClick()
            compose.onNodeWithTag("clear_weight").assertExists()
            compose.onNodeWithTag("confirm_weight").assertDoesNotExist()
        } finally { compose.runOnIdle { controller.close() } }
    }

    @Test fun datasetScopeWarnsThatAnalysisAndGridDiffer() {
        val controller = WorkspaceController(false) { null }
        val context = InstrumentationRegistry.getInstrumentation().targetContext
        val dataset = ContractJson.dataset("""{"dataset_id":"d","name":"D","n_rows":2,"n_cols":2,"revision":1,"can_undo":false,"can_redo":false,"filter_active":true,"weight_col":1,"split_cols":[0],"columns":[{"index":0,"name":"region","dtype":"str","measure":"nominal","n_missing":0},{"index":1,"name":"freq","dtype":"i64","measure":"scale","n_missing":0}]}""")
        try {
            compose.setContent { StatForgeTheme { StatForgeScreen(WorkspaceState(connection = Connection.Ready, workspace = Workspace.Data, dataset = dataset), controller, false) } }
            compose.onNodeWithTag("dataset_scope_notice").performScrollTo().assertExists()
            compose.onNodeWithText(context.getString(R.string.dataset_scope_filter)).assertExists()
            compose.onNodeWithText(context.getString(R.string.dataset_scope_weight, "\"freq\"")).assertExists()
            compose.onNodeWithText("\"region\"").assertExists()
            compose.onNodeWithText(context.getString(R.string.dataset_scope_raw)).assertExists()
        } finally { compose.runOnIdle { controller.close() } }
    }

    @Test fun groupedResultShowsIdentityAndBlocksContextLosingExport() {
        val controller = WorkspaceController(false) { null }
        val context = InstrumentationRegistry.getInstrumentation().targetContext
        val result = ContractJson.result("""{"contract":"1.0","method_id":"test","profile":"neutral","seed":0,"engine_version":"test","options_effective":{},"warnings":[{"code":"W","message_id":"Peringatan","message_en":"Grouped warning","split_group":{"index":1,"keys":{"region":"A"}}}],"blocks":[{"type":"table","id":"grouped","split_group":{"index":2,"keys":{"region":"B","missing":null}},"columns":[{"key":"v"}],"rows":[[1]],"notes":[]}],"references":[]}""")
        try {
            compose.setContent { StatForgeTheme { StatForgeScreen(WorkspaceState(connection = Connection.Ready, workspace = Workspace.Output, result = result), controller, false) } }
            compose.onNodeWithText(context.getString(R.string.split_group_index, 1)).performScrollTo().assertExists()
            compose.onNodeWithText("\"region\" = \"A\"").assertExists()
            compose.onNodeWithText(context.getString(R.string.split_group_index, 2)).performScrollTo().assertExists()
            compose.onNodeWithText("\"region\" = \"B\"").assertExists()
            compose.onNodeWithText("\"missing\" = null").assertExists()
            compose.onNodeWithText(context.getString(R.string.split_group_export_unavailable)).performScrollTo().assertExists()
            compose.onNodeWithText(context.getString(R.string.export_table_csv)).performScrollTo().assertIsNotEnabled()
            compose.onNodeWithTag("result_toggle_grouped").performScrollTo().performClick()
            compose.onNodeWithText(context.getString(R.string.split_group_index, 2)).assertExists()
        } finally { compose.runOnIdle { controller.close() } }
    }

    @Test fun unsupportedNestedTableCannotBeExportedSilently() {
        val controller = WorkspaceController(false) { null }
        val context = InstrumentationRegistry.getInstrumentation().targetContext
        val result = ContractJson.result("""{"contract":"1.0","method_id":"test","profile":"neutral","seed":0,"engine_version":"test","options_effective":{},"warnings":[],"blocks":[{"type":"table","id":"nested","columns":[{"key":"v"}],"rows":[[{"future":1}]],"notes":[]}],"references":[]}""")
        try {
            compose.setContent { StatForgeTheme { StatForgeScreen(WorkspaceState(connection = Connection.Ready, workspace = Workspace.Output, result = result), controller, false) } }
            compose.onNodeWithText("v").performScrollTo().assertExists()
            compose.onNodeWithText(context.getString(R.string.table_export_unavailable)).performScrollTo().assertExists()
            compose.onNodeWithText(context.getString(R.string.export_table_csv)).performScrollTo().assertIsNotEnabled()
        } finally { compose.runOnIdle { controller.close() } }
    }

    @Test fun tableCsvWarningCanBeCancelledBeforeOpeningPicker() {
        val controller = WorkspaceController(false) { null }
        val context = InstrumentationRegistry.getInstrumentation().targetContext
        val result = ContractJson.result("""{"contract":"1.0","method_id":"test","profile":"neutral","seed":0,"engine_version":"test","options_effective":{},"warnings":[],"blocks":[{"type":"table","id":"formula","columns":[{"key":"v","label":"Value"}],"rows":[["=1+1"]],"notes":[]}],"references":[]}""")
        try {
            compose.setContent { StatForgeTheme { StatForgeScreen(WorkspaceState(connection = Connection.Ready, workspace = Workspace.Output, result = result), controller, false) } }
            compose.onNodeWithText(context.getString(R.string.export_table_csv)).performScrollTo().performClick()
            compose.onNodeWithTag("confirm_table_csv").assertExists()
            compose.onNodeWithTag("cancel_table_csv").performClick()
            compose.onNodeWithTag("confirm_table_csv").assertDoesNotExist()
        } finally { compose.runOnIdle { controller.close() } }
    }

    @Test fun tableCsvConfirmationRefusesChangedResult() {
        val controller = WorkspaceController(false) { null }
        val context = InstrumentationRegistry.getInstrumentation().targetContext
        fun result(value: Int) = ContractJson.result("""{"contract":"1.0","method_id":"test","profile":"neutral","seed":0,"engine_version":"test","options_effective":{},"warnings":[],"blocks":[{"type":"table","id":"a","columns":[{"key":"v"}],"rows":[[$value]],"notes":[]}],"references":[]}""")
        var state by mutableStateOf(WorkspaceState(connection = Connection.Ready, workspace = Workspace.Output, result = result(1)))
        try {
            compose.setContent { StatForgeTheme { StatForgeScreen(state, controller, false) } }
            compose.onNodeWithText(context.getString(R.string.export_table_csv)).performScrollTo().performClick()
            compose.runOnIdle { state = state.copy(result = result(2)) }
            compose.onNodeWithTag("confirm_table_csv").performClick()
            compose.runOnIdle { assertEquals("The result changed; start the export again.", controller.state.value.error) }
        } finally { compose.runOnIdle { controller.close() } }
    }

    @Test fun datasetCsvWarningCanBeCancelledBeforeOpeningPicker() {
        val controller = WorkspaceController(false) { FakeEngineGateway() }
        try {
            compose.setContent {
                val state by controller.state.collectAsState()
                StatForgeTheme { StatForgeScreen(state, controller, false) }
            }
            compose.runOnIdle { controller.start() }
            compose.waitUntil(10_000) { controller.state.value.connection == Connection.Ready && !controller.state.value.busy }
            compose.runOnIdle { controller.loadSample("sample.test") }
            compose.waitUntil(10_000) { controller.state.value.dataset != null && !controller.state.value.busy }
            compose.onNodeWithTag("export_dataset_csv").performClick()
            compose.onNodeWithTag("confirm_dataset_csv").assertExists()
            compose.onNodeWithTag("cancel_dataset_csv").performClick()
            compose.onNodeWithTag("confirm_dataset_csv").assertDoesNotExist()
            compose.runOnIdle { assertEquals("test-dataset", controller.state.value.dataset?.datasetId) }
        } finally { compose.runOnIdle { controller.close() } }
    }

    @Test fun resultTablePagesWithoutLosingRows() {
        val controller = WorkspaceController(indonesian = false) { null }
        val rows = (1..60).joinToString(",") { "[$it]" }
        val result = ContractJson.result("""{"contract":"1.0","method_id":"test","profile":"neutral","seed":0,"engine_version":"test","options_effective":{},"warnings":[],"blocks":[{"type":"table","id":"many","title":"Values","columns":[{"key":"value","label":"Value","align":"right","format":"int","decimals":0}],"rows":[$rows],"notes":[]}],"references":[]}""")
        try {
            compose.setContent {
                StatForgeTheme { StatForgeScreen(WorkspaceState(connection = Connection.Ready, workspace = Workspace.Output, result = result), controller, indonesian = false) }
            }
            val context = InstrumentationRegistry.getInstrumentation().targetContext
            compose.onNodeWithContentDescription(context.getString(R.string.result_table_cell, 1, "Value", "1")).performScrollTo().assertExists()
            compose.onNodeWithTag("result_row_range_many").performScrollTo().assertTextContains("50", substring = true)
            compose.onNodeWithTag("result_page_actions_many").performScrollTo()
            compose.onNodeWithTag("result_next_many").performScrollTo().performClick()
            compose.onNodeWithContentDescription(context.getString(R.string.result_table_cell, 51, "Value", "51")).performScrollTo().assertExists()
            compose.onNodeWithTag("result_row_range_many").performScrollTo().assertTextContains("51", substring = true).assertTextContains("60", substring = true)
            compose.onNodeWithTag("result_page_actions_many").performScrollTo()
            compose.onNodeWithTag("result_previous_many").performScrollTo().performClick()
            compose.onNodeWithTag("result_row_range_many").performScrollTo().assertTextContains("50", substring = true)
        } finally { compose.runOnIdle { controller.close() } }
    }

    @Test fun canvasRenamesConstructAndKeepsLocalDraft() {
        val preferences = InstrumentationRegistry.getInstrumentation().targetContext
            .getSharedPreferences("statforge_canvas_draft", android.content.Context.MODE_PRIVATE)
        preferences.edit().clear().commit()
        try {
            compose.setContent { StatForgeTheme { ModelSketch() } }
            compose.onNodeWithTag("construct_name_input").performTextInput("A")
            compose.onNodeWithTag("add_construct").performClick()
            compose.onNodeWithTag("construct_actions_0").performScrollTo()
            compose.onNodeWithTag("rename_construct_0").performScrollTo().performClick()
            compose.onNodeWithTag("rename_construct_input").performTextReplacement("Alpha")
            compose.onNodeWithTag("rename_construct_save").performClick()
            compose.onNodeWithText("1. Alpha").performScrollTo().assertExists()
            compose.waitUntil(5_000) { preferences.getString("draft", null)?.let { it.contains("QWxwaGE") } == true }
        } finally { preferences.edit().clear().commit() }
    }

    @Test fun variableDraftScreenObservesExternalPreferenceChanges() {
        val prefs = InstrumentationRegistry.getInstrumentation().targetContext
            .getSharedPreferences("statforge_variable_draft", android.content.Context.MODE_PRIVATE)
        prefs.edit().clear().commit()
        val controller = WorkspaceController(false) { FakeEngineGateway() }
        try {
            compose.setContent {
                val state by controller.state.collectAsState()
                StatForgeTheme { StatForgeScreen(state, controller, false) }
            }
            compose.runOnIdle { controller.start() }
            compose.waitUntil(10_000) { controller.state.value.connection == Connection.Ready && !controller.state.value.busy }
            compose.runOnIdle { controller.loadSample("sample.test") }
            compose.waitUntil(10_000) { controller.state.value.dataset != null && !controller.state.value.busy }
            compose.runOnIdle { controller.chooseMethod(controller.state.value.methods.single()) }
            compose.onNodeWithTag("discard_variable_draft").assertDoesNotExist()
            compose.runOnIdle { prefs.edit().putString("latest", "invalid future draft").commit() }
            compose.onNodeWithTag("discard_variable_draft").performScrollTo().assertExists()
            compose.runOnIdle { prefs.edit().remove("latest").commit() }
            compose.onNodeWithTag("discard_variable_draft").assertDoesNotExist()
        } finally { compose.runOnIdle { controller.close() }; prefs.edit().clear().commit() }
    }

    @Test fun discardConfirmationCannotDeleteAChangedVariableDraft() {
        val prefs = InstrumentationRegistry.getInstrumentation().targetContext
            .getSharedPreferences("statforge_variable_draft", android.content.Context.MODE_PRIVATE)
        prefs.edit().putString("latest", "first unreadable draft").commit()
        val controller = WorkspaceController(false) { FakeEngineGateway() }
        try {
            compose.setContent {
                val state by controller.state.collectAsState()
                StatForgeTheme { StatForgeScreen(state, controller, false) }
            }
            compose.runOnIdle { controller.start() }
            compose.waitUntil(10_000) { controller.state.value.connection == Connection.Ready && !controller.state.value.busy }
            compose.runOnIdle { controller.loadSample("sample.test") }
            compose.waitUntil(10_000) { controller.state.value.dataset != null && !controller.state.value.busy }
            compose.runOnIdle { controller.chooseMethod(controller.state.value.methods.single()) }
            compose.onNodeWithTag("discard_variable_draft").performScrollTo().performClick()
            compose.runOnIdle { prefs.edit().putString("latest", "new unreadable draft").commit() }
            compose.onNodeWithTag("confirm_discard_variable_draft").performClick()
            compose.runOnIdle { assertEquals("new unreadable draft", prefs.getString("latest", null)) }
        } finally { compose.runOnIdle { controller.close() }; prefs.edit().clear().commit() }
    }

    @Test fun unreadableVariableDraftIsPreservedUntilExplicitDiscard() {
        val prefs = InstrumentationRegistry.getInstrumentation().targetContext
            .getSharedPreferences("statforge_variable_draft", android.content.Context.MODE_PRIVATE)
        val original = "unknown future format"
        prefs.edit().putString("latest", original).commit()
        val controller = WorkspaceController(false) { FakeEngineGateway() }
        try {
            compose.setContent {
                val state by controller.state.collectAsState()
                StatForgeTheme { StatForgeScreen(state, controller, false) }
            }
            compose.runOnIdle { controller.start() }
            compose.waitUntil(10_000) { controller.state.value.connection == Connection.Ready && !controller.state.value.busy }
            compose.runOnIdle { controller.loadSample("sample.test") }
            compose.waitUntil(10_000) { controller.state.value.dataset != null && !controller.state.value.busy }
            compose.runOnIdle { controller.chooseMethod(controller.state.value.methods.single()) }
            compose.onNodeWithTag("slot_open_variables").performScrollTo().performClick()
            compose.onNodeWithTag("slot_variables_0").performScrollTo().performClick()
            compose.runOnIdle { assertEquals(original, prefs.getString("latest", null)) }
            compose.onNodeWithTag("slot_done_variables").performScrollTo().performClick()
            compose.onNodeWithTag("discard_variable_draft").performScrollTo().performClick()
            compose.onNodeWithTag("confirm_discard_variable_draft").performClick()
            compose.runOnIdle { assertEquals(null, prefs.getString("latest", null)) }
        } finally { compose.runOnIdle { controller.close() }; prefs.edit().clear().commit() }
    }

    @Test fun variableSelectionDraftRequiresReviewAndNeverRunsAutomatically() {
        val prefs = InstrumentationRegistry.getInstrumentation().targetContext
            .getSharedPreferences("statforge_variable_draft", android.content.Context.MODE_PRIVATE)
        prefs.edit().clear().commit()
        val fake = FakeEngineGateway()
        val controller = WorkspaceController(false) { fake }
        try {
            compose.setContent {
                val state by controller.state.collectAsState()
                StatForgeTheme { StatForgeScreen(state, controller, false) }
            }
            compose.runOnIdle { controller.start() }
            compose.waitUntil(10_000) { controller.state.value.connection == Connection.Ready && !controller.state.value.busy }
            compose.runOnIdle { controller.loadSample("sample.test") }
            compose.waitUntil(10_000) { controller.state.value.dataset != null && !controller.state.value.busy }
            compose.runOnIdle { controller.chooseMethod(controller.state.value.methods.single()) }
            compose.onNodeWithTag("slot_open_variables").performScrollTo().performClick()
            compose.onNodeWithTag("slot_variables_0").performScrollTo().performClick()
            compose.onNodeWithTag("slot_done_variables").performScrollTo().performClick()
            compose.runOnIdle { assertNotNull(prefs.getString("latest", null)); controller.chooseMethod(controller.state.value.methods.single()) }
            compose.onNodeWithTag("restore_variable_draft").performScrollTo().performClick()
            compose.onNodeWithTag("confirm_variable_restore").assertExists().performClick()
            compose.waitUntil(10_000) { controller.state.value.form?.roles?.get("variables") == listOf("score") && controller.state.value.validation?.ok == true }
            compose.runOnIdle { assertEquals(0, fake.session.runCount); assertEquals(null, controller.state.value.result) }
        } finally { compose.runOnIdle { controller.close() }; prefs.edit().clear().commit() }
    }

    @Test fun oversizedScriptEditIsDisclosedAndBlocksRunAcrossRestorationAndLanguageSwitch() {
        val fake = FakeEngineGateway()
        val controller = WorkspaceController(false) { fake }
        val methods = ContractJson.methods(fake.listMethods().replace("general.example.summary", "script.run.stata")).methods
        val restoration = StateRestorationTester(compose)
        try {
            restoration.setContent {
                StatForgeTheme { StatForgeScreen(WorkspaceState(connection = Connection.Ready, workspace = Workspace.Analyze, methods = methods), controller, false) }
            }
            compose.onNodeWithTag("open_script_console").performClick()
            compose.onNodeWithTag("script_source").performScrollTo().performTextInput("describe")
            compose.onNodeWithTag("run_script").performScrollTo().assertIsEnabled()
            compose.onNodeWithTag("script_source").performScrollTo().performTextReplacement("x".repeat(MAX_SCRIPT_CHARS + 1))
            compose.onNodeWithTag("script_edit_too_long").assertExists("after rejected paste")
            compose.onNodeWithTag("script_source").assertTextContains("describe")
            compose.onNodeWithTag("run_script").performScrollTo().assertIsNotEnabled()
            restoration.emulateSavedInstanceStateRestore()
            compose.onNodeWithTag("script_edit_too_long").assertExists("after saved state restoration")
            compose.onNodeWithTag("script_language_actions").performScrollTo()
            compose.onNodeWithTag("script_language_spss").performScrollTo().performClick()
            compose.onNodeWithTag("script_edit_too_long").assertDoesNotExist()
            compose.onNodeWithTag("script_language_stata").performScrollTo().performClick()
            compose.onNodeWithTag("script_edit_too_long").assertExists("after switching back to Stata")
            compose.onNodeWithTag("script_source").performScrollTo().performTextReplacement("summarize")
            compose.onNodeWithTag("script_edit_too_long").assertDoesNotExist()
            compose.onNodeWithTag("run_script").performScrollTo().assertIsEnabled()
            compose.runOnIdle { assertEquals(0, fake.session.runCount) }
        } finally { compose.runOnIdle { controller.close() } }
    }

    @Test fun importingOverScriptRequiresConfirmationAndCancelKeepsText() {
        val controller = WorkspaceController(false) { null }
        try {
            compose.setContent { StatForgeTheme { StatForgeScreen(WorkspaceState(connection = Connection.Ready, workspace = Workspace.Analyze), controller, false) } }
            compose.onNodeWithTag("open_script_console").performClick()
            compose.onNodeWithTag("script_source").performScrollTo().performTextInput("describe")
            compose.onNodeWithTag("import_script").performScrollTo().performClick()
            compose.onNodeWithTag("confirm_script_import").assertExists()
            compose.onNodeWithTag("cancel_script_import").performClick()
            compose.onNodeWithTag("script_source").performScrollTo().assertTextContains("describe", substring = true)
        } finally { compose.runOnIdle { controller.close() } }
    }

    @Test fun canvasProtectsChangesFromAnotherScreenUntilExplicitReload() {
        val context = InstrumentationRegistry.getInstrumentation().targetContext
        val prefs = context.getSharedPreferences("statforge_canvas_draft", android.content.Context.MODE_PRIVATE)
        prefs.edit().clear().commit()
        val replacement = "statforge-sketch-2\nN:Qg\nM:0:0.125:0.25"
        try {
            compose.setContent { StatForgeTheme { ModelSketch() } }
            compose.onNodeWithTag("construct_name_input").performTextInput("A")
            compose.onNodeWithTag("add_construct").performClick()
            compose.runOnIdle { prefs.edit().putString("draft", replacement).commit() }
            compose.onNodeWithTag("reload_canvas_draft").assertExists()
            compose.onNodeWithTag("construct_name_input").performTextInput("C")
            compose.onNodeWithTag("add_construct").assertIsNotEnabled()
            compose.runOnIdle { assertEquals(replacement, prefs.getString("draft", null)) }
            compose.onNodeWithTag("reload_canvas_draft").performClick()
            compose.onNodeWithTag("sketch_node_0").performScrollTo().assertTextContains("B", substring = true)
            compose.onNodeWithTag("add_construct").performScrollTo().assertIsEnabled().performClick()
            compose.onNodeWithTag("sketch_node_1").performScrollTo().assertTextContains("C", substring = true)
        } finally { prefs.edit().clear().commit() }
    }

    @Test fun canvasDoesNotReplaceANewerDraftFromAnOldConfirmation() {
        val context = InstrumentationRegistry.getInstrumentation().targetContext
        val prefs = context.getSharedPreferences("statforge_canvas_draft", android.content.Context.MODE_PRIVATE)
        prefs.edit().putString("draft", "old unknown version").commit()
        val replacement = "statforge-sketch-2\nN:Qg\nM:0:0.125:0.25"
        try {
            compose.setContent { StatForgeTheme { ModelSketch() } }
            compose.onNodeWithTag("replace_unreadable_draft").performClick()
            compose.onNodeWithTag("confirm_replace_draft").assertExists()
            compose.runOnIdle { prefs.edit().putString("draft", replacement).commit() }
            compose.onNodeWithTag("confirm_replace_draft").assertDoesNotExist()
            compose.onNodeWithTag("reload_canvas_draft").assertExists().performClick()
            compose.onNodeWithTag("sketch_node_0").performScrollTo().assertTextContains("B", substring = true)
            compose.runOnIdle { assertEquals(replacement, prefs.getString("draft", null)) }
        } finally { prefs.edit().clear().commit() }
    }

    @Test fun canvasPathStatusDescribesOnlyIncomingConnections() {
        val context = InstrumentationRegistry.getInstrumentation().targetContext
        val prefs = context.getSharedPreferences("statforge_canvas_draft", android.content.Context.MODE_PRIVATE)
        prefs.edit().clear().commit()
        try {
            compose.setContent { StatForgeTheme { ModelSketch() } }
            compose.onNodeWithTag("construct_name_input").performTextInput("A")
            compose.onNodeWithTag("add_construct").performClick()
            compose.onNodeWithTag("construct_name_input").performTextInput("B")
            compose.onNodeWithTag("add_construct").performClick()
            compose.onNodeWithTag("sketch_node_0").performScrollTo().performClick()
            compose.onNodeWithTag("sketch_node_1").performScrollTo().performClick()
            compose.onNodeWithTag("sketch_path_status_0").performScrollTo().assertTextContains(context.getString(id.statforge.canvas.R.string.sketch_no_incoming))
            compose.onNodeWithTag("sketch_path_status_1").performScrollTo().assertTextContains(context.getString(id.statforge.canvas.R.string.sketch_has_incoming))
        } finally { prefs.edit().clear().commit() }
    }

    @Test fun canvasZoomCanBeAdjustedAndResetWithoutChangingDraft() {
        val context = InstrumentationRegistry.getInstrumentation().targetContext
        val prefs = context.getSharedPreferences("statforge_canvas_draft", android.content.Context.MODE_PRIVATE)
        prefs.edit().clear().commit()
        try {
            compose.setContent { StatForgeTheme { ModelSketch() } }
            compose.onNodeWithTag("construct_name_input").performTextInput("A")
            compose.onNodeWithTag("add_construct").performClick()
            val original = prefs.getString("draft", null)
            compose.onNodeWithTag("sketch_zoom").performScrollTo().performSemanticsAction(SemanticsActions.SetProgress) { it(1.5f) }
            compose.onNodeWithTag("sketch_zoom_value").performScrollTo().assertTextContains("150", substring = true)
            compose.onNodeWithTag("sketch_zoom_reset").performScrollTo().performClick()
            compose.onNodeWithTag("sketch_zoom_value").performScrollTo().assertTextContains("100", substring = true)
            compose.runOnIdle { check(prefs.getString("draft", null) == original) }
        } finally { prefs.edit().clear().commit() }
    }

    @Test fun canvasPositionControlsPersistAndAutoLayoutCanBeUndone() {
        val context = InstrumentationRegistry.getInstrumentation().targetContext
        val prefs = context.getSharedPreferences("statforge_canvas_draft", android.content.Context.MODE_PRIVATE)
        prefs.edit().clear().commit()
        try {
            compose.setContent { StatForgeTheme { ModelSketch() } }
            compose.onNodeWithTag("construct_name_input").performTextInput("A")
            compose.onNodeWithTag("add_construct").performClick()
            val original = prefs.getString("draft", null)
            compose.onNodeWithTag("construct_actions_0").performScrollTo()
            compose.onNodeWithTag("move_construct_0").performScrollTo().performClick()
            compose.onNodeWithTag("sketch_move_actions_0").performScrollTo()
            compose.onNodeWithTag("sketch_move_0_1").performScrollTo().performClick()
            val moved = prefs.getString("draft", null)
            check(moved != original && moved?.startsWith("statforge-sketch-2") == true)
            compose.onNodeWithTag("sketch_history_actions").performScrollTo()
            compose.onNodeWithTag("sketch_auto_layout").performScrollTo().assertIsEnabled().performClick()
            compose.runOnIdle { check(prefs.getString("draft", null) == original) }
            compose.onNodeWithTag("sketch_history_actions").performScrollTo()
            compose.onNodeWithText(context.getString(id.statforge.canvas.R.string.undo)).performScrollTo().performClick()
            compose.runOnIdle { check(prefs.getString("draft", null) == moved) }
        } finally { prefs.edit().clear().commit() }
    }

    @Test fun unreadableSketchIsNotReplacedWithoutConfirmation() {
        val context = InstrumentationRegistry.getInstrumentation().targetContext
        val prefs = context.getSharedPreferences("statforge_canvas_draft", android.content.Context.MODE_PRIVATE)
        val original = "unknown-future-version"
        prefs.edit().putString("draft", original).commit()
        try {
            compose.setContent { StatForgeTheme { ModelSketch() } }
            compose.onNodeWithTag("replace_unreadable_draft").performClick()
            compose.onNodeWithTag("confirm_replace_draft").assertExists()
            compose.runOnIdle { check(prefs.getString("draft", null) == original) }
            compose.onNodeWithText(context.getString(id.statforge.canvas.R.string.cancel)).performClick()
            compose.runOnIdle { check(prefs.getString("draft", null) == original) }
            compose.onNodeWithTag("replace_unreadable_draft").performClick()
            compose.onNodeWithTag("confirm_replace_draft").performClick()
            compose.waitUntil(5_000) { prefs.getString("draft", null) == "statforge-sketch-2" }
        } finally { prefs.edit().clear().commit() }
    }

    @Test fun removingConstructRequiresConfirmationAndCanBeUndone() {
        val context = InstrumentationRegistry.getInstrumentation().targetContext
        val prefs = context.getSharedPreferences("statforge_canvas_draft", android.content.Context.MODE_PRIVATE)
        prefs.edit().clear().commit()
        try {
            compose.setContent { StatForgeTheme { ModelSketch() } }
            compose.onNodeWithTag("construct_name_input").performTextInput("A")
            compose.onNodeWithTag("add_construct").performClick()
            compose.onNodeWithTag("construct_actions_0").performScrollTo()
            compose.onNodeWithTag("remove_construct_0").performScrollTo().performClick()
            compose.onNodeWithText(context.getString(id.statforge.canvas.R.string.cancel)).performClick()
            compose.onNodeWithText("1. A").performScrollTo().assertExists()
            compose.onNodeWithTag("construct_actions_0").performScrollTo()
            compose.onNodeWithTag("remove_construct_0").performScrollTo().performClick()
            compose.onNodeWithTag("confirm_remove_construct").performClick()
            compose.onNodeWithText("1. A").assertDoesNotExist()
            compose.onNodeWithText(context.getString(id.statforge.canvas.R.string.undo)).performScrollTo().performClick()
            compose.onNodeWithText("1. A").performScrollTo().assertExists()
        } finally { prefs.edit().clear().commit() }
    }

    @Test fun canvasReportsStructuralObservationsWithoutClaimingValidation() {
        val context = InstrumentationRegistry.getInstrumentation().targetContext
        val prefs = context.getSharedPreferences("statforge_canvas_draft", android.content.Context.MODE_PRIVATE)
        prefs.edit().clear().commit()
        try {
            compose.setContent { StatForgeTheme { ModelSketch() } }
            compose.onNodeWithTag("construct_name_input").performTextInput("A")
            compose.onNodeWithTag("add_construct").performClick()
            compose.onNodeWithTag("construct_name_input").performTextInput("a")
            compose.onNodeWithTag("add_construct").performClick()
            compose.onNodeWithTag("sketch_duplicate_names").performScrollTo().assertExists()
            compose.onNodeWithTag("sketch_isolated").performScrollTo().assertExists()
            compose.onNodeWithText(context.getString(id.statforge.canvas.R.string.sketch_summary_notice)).performScrollTo().assertExists()
        } finally { prefs.edit().clear().commit() }
    }

    @Test fun dataGridDistinguishesUserAndSystemMissing() {
        val context = InstrumentationRegistry.getInstrumentation().targetContext
        val controller = WorkspaceController(indonesian = false) { null }
        val column = DatasetColumn(0, "score", null, "f64", "scale", missingCount = 2)
        val dataset = DatasetInfo("d", "Data", 3, 1, 1, false, false, false, splitColumns = emptyList(), columns = listOf(column))
        val rows = RowsWindow("d", 1, 0, 3, listOf(WindowColumn(0, "score", listOf(JsonPrimitive(99), JsonNull, buildJsonObject { put("unexpected", 1) }), listOf(true, false, false))))
        try {
            compose.setContent { StatForgeTheme { StatForgeScreen(WorkspaceState(connection = Connection.Ready, dataset = dataset, rows = rows), controller, indonesian = false) } }
            compose.onNodeWithContentDescription(context.getString(R.string.user_missing_cell, "score", 1L, "99")).performScrollTo().assertExists()
            // Explicitly materialize row two in the lazy grid before querying its accessible cell.
            compose.onNodeWithTag("data_list").performScrollToNode(hasTestTag("data_cell_0_1"))
            compose.onNodeWithContentDescription(context.getString(R.string.system_missing_cell, "score", 2L)).assertExists()
            compose.onNodeWithTag("data_list").performScrollToNode(hasTestTag("data_cell_0_0"))
            compose.onNodeWithTag("data_cell_0_0").performClick()
            compose.onNodeWithTag("cell_detail_value").assertTextContains("99", substring = true)
            compose.onNodeWithText(context.getString(R.string.cell_user_missing)).assertExists()
            compose.onNodeWithTag("cell_detail_close").performClick()
            compose.onNodeWithTag("data_list").performScrollToNode(hasTestTag("data_cell_0_2"))
            compose.onNodeWithContentDescription(context.getString(R.string.data_cell, "score", 3L, context.getString(R.string.cell_unsupported))).assertExists()
        } finally { compose.runOnIdle { controller.close() } }
    }

    @Test fun unknownResultBlocksAreNotSilentlyDiscarded() {
        val controller = WorkspaceController(indonesian = false) { null }
        val context = InstrumentationRegistry.getInstrumentation().targetContext
        val result = ContractJson.result("""{"contract":"1.0","method_id":"test","profile":"neutral","seed":0,"engine_version":"test","options_effective":{},"warnings":[],"blocks":[{"type":"future_kind","id":"future"},{"type":"text","id":"known","markdown":"Known output"}],"references":[]}""")
        try {
            compose.setContent { StatForgeTheme { StatForgeScreen(WorkspaceState(connection = Connection.Ready, workspace = Workspace.Output, result = result), controller, indonesian = false) } }
            compose.onNodeWithTag("result_block_future").performScrollTo().assertExists()
            compose.onNodeWithText(context.getString(R.string.block_unavailable)).performScrollTo().assertExists()
            compose.onNodeWithText("Known output").performScrollTo().assertExists()
        } finally { compose.runOnIdle { controller.close() } }
    }

    @Test fun modelResultShowsScalarsAndPagesWithoutInventingStatistics() {
        val controller = WorkspaceController(indonesian = false) { null }
        val nodes = (1..51).joinToString(",") { "\"c$it\":{\"r2\":$it}" }
        val result = ContractJson.result("""{"contract":"1.0","method_id":"sem","profile":"neutral","seed":0,"engine_version":"test","options_effective":{},"warnings":[],"blocks":[{"type":"model_result","id":"sem1","node_stats":{$nodes},"edge_stats":{},"flags":{}}],"references":[]}""")
        try {
            compose.setContent { StatForgeTheme { StatForgeScreen(WorkspaceState(connection = Connection.Ready, workspace = Workspace.Output, result = result), controller, indonesian = false) } }
            compose.onNodeWithTag("model_row_sem1_0").performScrollTo().assertExists()
            compose.onNodeWithTag("model_range_sem1").performScrollTo().assertTextContains("50", substring = true)
            compose.onNodeWithTag("model_page_actions_sem1").performScrollTo()
            compose.onNodeWithTag("model_next_sem1").performScrollTo().performClick()
            compose.onNodeWithTag("model_row_sem1_50").performScrollTo().assertExists()
            compose.onNodeWithTag("model_range_sem1").performScrollTo().assertTextContains("51", substring = true)
            compose.onNodeWithTag("model_page_actions_sem1").performScrollTo()
            compose.onNodeWithTag("model_previous_sem1").performScrollTo().performClick()
            compose.onNodeWithTag("model_row_sem1_0").performScrollTo().assertExists()
        } finally { compose.runOnIdle { controller.close() } }
    }

    @Test fun scriptOutputDisplaysCommandProvenance() {
        val controller = WorkspaceController(indonesian = false) { null }
        val context = InstrumentationRegistry.getInstrumentation().targetContext
        val result = ContractJson.result("""{"contract":"1.0","method_id":"script.run.stata","profile":"neutral","seed":0,"engine_version":"test","options_effective":{},"warnings":[],"blocks":[{"type":"text","id":"script_command_2_summary","markdown":"Summary","command_index":2,"source_line":4,"method_id":"general.descriptives.summary"}],"references":[]}""")
        val label = listOf(context.getString(R.string.source_command, 2), context.getString(R.string.source_line, 4), context.getString(R.string.source_method, "general.descriptives.summary")).joinToString(" · ")
        try {
            compose.setContent { StatForgeTheme { StatForgeScreen(WorkspaceState(connection = Connection.Ready, workspace = Workspace.Output, result = result), controller, indonesian = false) } }
            compose.onNodeWithText(label).performScrollTo().assertExists()
        } finally { compose.runOnIdle { controller.close() } }
    }

    @Test fun outputShowsEngineMetadataAndEffectiveOptions() {
        val controller = WorkspaceController(indonesian = false) { null }
        val context = InstrumentationRegistry.getInstrumentation().targetContext
        val result = ContractJson.result("""{"contract":"1.0","method_id":"test.method","profile":"neutral","seed":18446744073709551615,"engine_version":"test-version","options_effective":{"alpha":0.05,"complex":{"x":1}},"warnings":[],"blocks":[],"references":[]}""")
        try {
            compose.setContent { StatForgeTheme { StatForgeScreen(WorkspaceState(connection = Connection.Ready, workspace = Workspace.Output, result = result), controller, indonesian = false) } }
            compose.onNodeWithText(context.getString(R.string.result_seed, "18446744073709551615")).performScrollTo().assertExists()
            compose.onNodeWithText(context.getString(R.string.result_engine_version, "test-version")).performScrollTo().assertExists()
            compose.onNodeWithTag("result_options_toggle").performScrollTo().performClick()
            compose.onNodeWithText("/alpha").performScrollTo().assertExists()
            compose.onNodeWithText("0.05").performScrollTo().assertExists()
            compose.onNodeWithText("/complex/x").performScrollTo().assertExists()
            compose.onNodeWithText("1").performScrollTo().assertExists()
        } finally { compose.runOnIdle { controller.close() } }
    }

    @Test fun datasetImportAndExportUseTheSelectedSafDocuments() {
        // Use the target app cache: the debug-only provider runs in this package and can access it.
        val context = InstrumentationRegistry.getInstrumentation().targetContext
        val cacheDir = context.cacheDir
        check((cacheDir.isDirectory || cacheDir.mkdirs()) && cacheDir.canWrite()) {
            "Target app cache is not writable: path=${cacheDir.absolutePath}, exists=${cacheDir.exists()}, directory=${cacheDir.isDirectory}, writable=${cacheDir.canWrite()}"
        }
        val token = java.util.UUID.randomUUID().toString()
        val source = File(cacheDir, "saf-roundtrip-$token-source.csv").apply { writeText("score\n42\n") }
        val output = File(cacheDir, "saf-roundtrip-$token-result.csv")
        val authority = "id.statforge.test.documents"
        val resolver = context.contentResolver
        val inputUri = Uri.parse("content://$authority/${source.name}")
        val outputUri = Uri.parse("content://$authority/${output.name}")
        val fake = FakeEngineGateway()
        val importedPath = java.util.concurrent.atomic.AtomicReference<String?>(null)
        val importedBytes = java.util.concurrent.atomic.AtomicReference<String?>(null)
        val session = object : EngineSession by fake.session {
            override fun datasetOpen(path: String, format: String, optionsJson: String): String {
                importedPath.set(path)
                importedBytes.set(File(path).readText())
                assertEquals("csv", format)
                assertEquals("{}", optionsJson)
                return """{"dataset_id":"imported","name":"Imported","n_rows":1,"n_cols":1,"revision":1,"can_undo":false,"can_redo":false,"filter_active":false,"split_cols":[],"columns":[{"index":0,"name":"score","dtype":"i64","measure":"scale","n_missing":0}]}"""
            }
            override fun datasetRows(datasetId: String, offset: Long, limit: Int, cols: IntArray) =
                """{"dataset_id":"imported","revision":1,"offset":$offset,"row_count":1,"columns":[{"index":0,"name":"score","values":[42],"user_missing_flags":[false]}]}"""
            override fun datasetSave(datasetId: String, path: String, format: String): String {
                assertEquals("imported", datasetId)
                assertEquals("csv", format)
                File(path).writeText("score\n42\n")
                return "{}"
            }
        }
        val controller = WorkspaceController(false) { object : EngineGateway by fake { override fun newSession() = session } }
        try {
            compose.setContent { val state by controller.state.collectAsState(); StatForgeTheme { StatForgeScreen(state, controller, false) } }
            compose.runOnIdle { controller.start() }
            compose.waitUntil(10_000) { controller.state.value.connection == Connection.Ready && !controller.state.value.busy }
            compose.runOnIdle { controller.openDocument(resolver, inputUri, cacheDir, null, null) }
            compose.waitUntil(10_000) {
                val state = controller.state.value
                !state.busy && (state.dataset?.datasetId == "imported" || state.error != null)
            }
            assertEquals("SAF import failed: ${controller.state.value.error}", "imported", controller.state.value.dataset?.datasetId)
            compose.runOnIdle {
                assertEquals("score\n42\n", importedBytes.get())
                assertTrue(File(requireNotNull(importedPath.get())).isFile)
            }
            compose.runOnIdle { controller.exportCsv(resolver, outputUri, cacheDir, "imported", 1L) }
            compose.waitUntil(10_000) {
                val state = controller.state.value
                !state.busy && (state.notice == "Dataset exported." || state.error != null)
            }
            assertEquals("SAF export failed: ${controller.state.value.error}", "Dataset exported.", controller.state.value.notice)
            assertEquals("score\n42\n", output.readText())
        } finally {
            compose.runOnIdle { controller.close() }
            compose.waitUntil(5_000) { fake.session.closed }
            source.delete()
            output.delete()
        }
    }
}
