package io.systemprompt.mobile

import androidx.compose.ui.test.junit4.v2.createEmptyComposeRule
import androidx.compose.ui.test.onNodeWithText
import androidx.compose.ui.test.performClick
import androidx.test.ext.junit.runners.AndroidJUnit4
import io.systemprompt.mobile.feature.api.Placement
import io.systemprompt.mobile.feature.api.Routes
import io.systemprompt.mobile.feature.home.HomeTags
import io.systemprompt.mobile.feature.home.routeName
import org.junit.After
import org.junit.Assert.assertEquals
import org.junit.Assert.assertTrue
import org.junit.Rule
import org.junit.Test
import org.junit.rules.RuleChain
import org.junit.runner.RunWith

/** Home and the navigation built from the feature admission, against the scripted instance (documents disabled). */
@RunWith(AndroidJUnit4::class)
class ShellNavigationTest {
    private val compose = createEmptyComposeRule()
    private val robot = ShellRobot(compose)

    @get:Rule
    val rules: RuleChain = RuleChain.outerRule(CleanSlate()).around(compose)

    @After
    fun close() = robot.close()

    @Test
    fun theAdmittedFeaturesAreTheTabsAndHomeTapsThrough() {
        robot.signedIn("PAIR-SHELL-07")
        val admission = checkNotNull(TestInstance.application.holder.admission())
        val context = TestInstance.application
        val tabs = includedFeatures.filter { it.placement == Placement.Tab }
        tabs.forEach { entry ->
            val offered = entry.feature in admission.admitted || entry.feature in admission.disabled
            val shown = compose.onAllNodesWithTextCount(context.getString(entry.title)) > 0
            assertEquals("tab ${entry.feature}", offered, shown)
        }
        robot.tap(HomeTags.row("7f1c2a4e-5b6d-4e8f-9a0b-1c2d3e4f5a6b"))
        robot.await("runs.placeholder")
        compose.onNodeWithText(context.getString(R.string.shell_home)).performClick()
        robot.await(HomeTags.SCREEN)
    }

    @Test
    fun aDisabledFeatureShowsTheDisabledState() {
        robot.signedIn("PAIR-SHELL-08")
        val admission = checkNotNull(TestInstance.application.holder.admission())
        assertTrue("the scripted instance disables a feature: $admission", admission.disabled.isNotEmpty())
        robot.tap(HomeTags.row("disabled." + admission.disabled.first().routeName()))
        robot.await(HomeTags.FEATURE_DISABLED)
    }

    @Test
    fun aNotificationsRouteOpensItsDestination() {
        robot.signedIn("PAIR-SHELL-09")
        robot.close()
        robot.launch(Routes.EXTRA_ROUTE to Routes.approval("call-approve-1"))
        robot.await(io.systemprompt.mobile.feature.approvals.ApprovalsTags.REQUEST)
    }

    private fun androidx.compose.ui.test.junit4.ComposeTestRule.onAllNodesWithTextCount(text: String): Int =
        onAllNodes(androidx.compose.ui.test.hasText(text)).fetchSemanticsNodes().size
}
