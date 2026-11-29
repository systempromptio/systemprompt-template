package io.systemprompt.mobile

import android.app.Activity
import androidx.compose.ui.geometry.Rect
import androidx.compose.ui.test.junit4.v2.createEmptyComposeRule
import androidx.compose.ui.test.onRoot
import androidx.core.graphics.Insets
import androidx.core.view.ViewCompat
import androidx.core.view.WindowInsetsCompat
import androidx.test.ext.junit.runners.AndroidJUnit4
import androidx.test.platform.app.InstrumentationRegistry
import androidx.test.runner.lifecycle.ActivityLifecycleMonitorRegistry
import androidx.test.runner.lifecycle.Stage
import io.systemprompt.mobile.feature.home.HomeTags
import io.systemprompt.mobile.feature.signin.InstanceScreenTags
import org.junit.After
import org.junit.Assert.assertTrue
import org.junit.Rule
import org.junit.Test
import org.junit.rules.RuleChain
import org.junit.runner.RunWith

/**
 * The app is edge to edge and keeps its content out of the system bars. The test image draws no bars, so the
 * test hands the window a status bar, a navigation bar and a cutout of its own and checks every control
 * stays inside what is left.
 */
@RunWith(AndroidJUnit4::class)
class InsetsTest {
    private val compose = createEmptyComposeRule()
    private val robot = ShellRobot(compose)

    @get:Rule
    val rules: RuleChain = RuleChain.outerRule(CleanSlate()).around(compose)

    @After
    fun close() = robot.close()

    private fun applyFakeInsets(ime: Int = 0) {
        val instrumentation = InstrumentationRegistry.getInstrumentation()
        instrumentation.runOnMainSync {
            val activity = ActivityLifecycleMonitorRegistry.getInstance()
                .getActivitiesInStage(Stage.RESUMED)
                .first() as Activity
            val insets = WindowInsetsCompat.Builder()
                .setInsets(WindowInsetsCompat.Type.statusBars(), Insets.of(0, TOP, 0, 0))
                .setInsets(WindowInsetsCompat.Type.displayCutout(), Insets.of(0, TOP, 0, 0))
                .setInsets(WindowInsetsCompat.Type.navigationBars(), Insets.of(0, 0, 0, BOTTOM))
                .setInsets(WindowInsetsCompat.Type.ime(), Insets.of(0, 0, 0, ime))
                .setVisible(WindowInsetsCompat.Type.ime(), ime > 0)
                .build()
            ViewCompat.dispatchApplyWindowInsets(activity.window.decorView, insets)
        }
        compose.waitForIdle()
    }

    private fun bounds(tag: String): Rect = robot.await(tag).fetchSemanticsNode().boundsInRoot

    private fun assertInside(tag: String, bottom: Int = BOTTOM) {
        val height = compose.onRoot().fetchSemanticsNode().boundsInRoot.height
        val node = bounds(tag)
        assertTrue("$tag starts under the status bar: $node", node.top >= TOP)
        assertTrue("$tag ends under the bottom inset $bottom: $node (root $height)", node.bottom <= height - bottom)
    }

    @Test
    fun theInstanceFieldStaysAboveTheKeyboard() {
        robot.launch()
        robot.await(InstanceScreenTags.TITLE)
        applyFakeInsets(ime = IME)
        assertInside(InstanceScreenTags.ADDRESS, bottom = IME)
        assertInside(InstanceScreenTags.DISCOVER, bottom = IME)
    }

    @Test
    fun theSignInScreensKeepTheirContentOutOfTheBars() {
        robot.launch()
        robot.await(InstanceScreenTags.TITLE)
        applyFakeInsets()
        assertInside(InstanceScreenTags.TITLE)
        assertInside(InstanceScreenTags.DISCOVER)
        assertInside(InstanceScreenTags.CORE_VERSION)
    }

    @Test
    fun theShellKeepsItsBarsContentOutOfTheSystemBars() {
        robot.signedIn("PAIR-SHELL-10")
        applyFakeInsets()
        assertInside(HomeTags.SIGN_OUT)
        assertInside(ShellTags.tab(io.systemprompt.mobile.feature.api.Routes.HOME))
        robot.tap(HomeTags.row("disabled.documents"))
        assertInside(HomeTags.FEATURE_DISABLED_BODY)
    }

    private companion object {
        const val TOP = 120
        const val BOTTOM = 160
        const val IME = 1000
    }
}
