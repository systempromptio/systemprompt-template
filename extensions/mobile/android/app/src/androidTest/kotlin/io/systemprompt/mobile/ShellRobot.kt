package io.systemprompt.mobile

import android.content.Intent
import androidx.compose.ui.test.SemanticsNodeInteraction
import androidx.compose.ui.test.junit4.ComposeTestRule
import androidx.compose.ui.test.onAllNodesWithTag
import androidx.compose.ui.test.onNodeWithTag
import androidx.compose.ui.test.performClick
import androidx.compose.ui.test.performScrollTo
import androidx.test.core.app.ActivityScenario
import androidx.test.platform.app.InstrumentationRegistry
import io.systemprompt.mobile.feature.home.HomeTags
import io.systemprompt.mobile.feature.signin.SignInTags

/** Starts the app the way the screenshot tour does, and drives it by the tags its screens publish. */
class ShellRobot(private val compose: ComposeTestRule) {
    private var scenario: ActivityScenario<MainActivity>? = null

    /** A cold start with these debug launch arguments (LaunchArguments) and intent extras. */
    fun launch(vararg extras: Pair<String, String>) {
        val context = InstrumentationRegistry.getInstrumentation().targetContext
        val intent = Intent(context, MainActivity::class.java).addFlags(Intent.FLAG_ACTIVITY_NEW_TASK)
        extras.forEach { (name, value) -> intent.putExtra(name, value) }
        scenario = ActivityScenario.launch(intent)
    }

    fun signInWith(code: String) =
        launch(LaunchArguments.INSTANCE to TestInstance.address, LaunchArguments.PAIRING_CODE to code)

    /** Waits for the node tagged [tag] and returns it. */
    fun await(tag: String, timeoutMillis: Long = TIMEOUT_MILLIS): SemanticsNodeInteraction {
        compose.waitUntil(timeoutMillis) {
            compose.onAllNodesWithTag(tag, useUnmergedTree = true).fetchSemanticsNodes().isNotEmpty()
        }
        return compose.onNodeWithTag(tag, useUnmergedTree = true)
    }

    fun shows(tag: String): Boolean =
        compose.onAllNodesWithTag(tag, useUnmergedTree = true).fetchSemanticsNodes().isNotEmpty()

    fun tap(tag: String) {
        val node = await(tag)
        // Why: a node outside a scrolling container has nothing to scroll to.
        runCatching { node.performScrollTo() }
        node.performClick()
    }

    /** Signs in by pairing code, trusts the key and waits for home. */
    fun signedIn(code: String) {
        signInWith(code)
        await(SignInTags.KEY_PROMPT)
        tap(SignInTags.KEY_TRUST)
        await(HomeTags.SCREEN)
    }

    fun close() {
        scenario?.close()
    }

    companion object {
        const val TIMEOUT_MILLIS = 30_000L
    }
}
