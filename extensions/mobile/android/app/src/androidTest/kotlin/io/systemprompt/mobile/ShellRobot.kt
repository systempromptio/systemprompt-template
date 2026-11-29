package io.systemprompt.mobile

import android.content.Intent
import androidx.compose.ui.test.SemanticsNodeInteraction
import androidx.compose.ui.test.junit4.ComposeTestRule
import androidx.compose.ui.test.onAllNodesWithTag
import androidx.compose.ui.test.onNodeWithTag
import androidx.compose.ui.test.onRoot
import androidx.compose.ui.test.performClick
import androidx.compose.ui.test.performScrollTo
import androidx.compose.ui.test.printToLog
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
        waitFor("the node $tag", timeoutMillis) {
            compose.onAllNodesWithTag(tag, useUnmergedTree = true).fetchSemanticsNodes().isNotEmpty()
        }
        return compose.onNodeWithTag(tag, useUnmergedTree = true)
    }

    /** Waits for [done]; on a timeout the screen's semantics are logged, so the failure says what was drawn. */
    fun waitFor(what: String, timeoutMillis: Long = TIMEOUT_MILLIS, done: () -> Boolean) {
        try {
            compose.waitUntil(timeoutMillis) { done() }
        } catch (timeout: androidx.compose.ui.test.ComposeTimeoutException) {
            val window = InstrumentationRegistry.getInstrumentation().uiAutomation.rootInActiveWindow
            TestInstance.log(
                "timed out waiting for $what; the active window is ${window?.packageName} ${window?.className}"
            )
            runCatching { compose.onRoot(useUnmergedTree = true).printToLog(TestInstance.TAG) }
            throw timeout
        }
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
        waitFor("the key prompt or home") { shows(SignInTags.KEY_PROMPT) || shows(HomeTags.SCREEN) }
        if (shows(SignInTags.KEY_PROMPT)) tap(SignInTags.KEY_TRUST)
        await(HomeTags.SCREEN)
    }

    fun close() {
        scenario?.close()
    }

    companion object {
        const val TIMEOUT_MILLIS = 30_000L
    }
}
