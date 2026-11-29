package io.systemprompt.mobile

import androidx.compose.ui.test.assertIsFocused
import androidx.compose.ui.test.assertTextContains
import androidx.compose.ui.test.assertTextEquals
import androidx.compose.ui.test.hasSetTextAction
import androidx.compose.ui.test.junit4.v2.createEmptyComposeRule
import androidx.compose.ui.test.performTextInput
import androidx.test.ext.junit.runners.AndroidJUnit4
import io.systemprompt.mobile.feature.home.HomeTags
import io.systemprompt.mobile.feature.signin.InstanceScreenTags
import io.systemprompt.mobile.feature.signin.SignInTags
import kotlinx.coroutines.runBlocking
import org.junit.After
import org.junit.Assert.assertFalse
import org.junit.Assert.assertTrue
import org.junit.FixMethodOrder
import org.junit.Rule
import org.junit.Test
import org.junit.rules.RuleChain
import org.junit.runner.RunWith
import org.junit.runners.MethodSorters

/**
 * Every sign-in path of the app's UI against core's scripted instance, each test a process of its own (the
 * orchestrator). The restore pair runs in order: the first signs in, the second is a new process that must
 * reach home without drawing a sign-in screen.
 */
@RunWith(AndroidJUnit4::class)
@FixMethodOrder(MethodSorters.NAME_ASCENDING)
class SignInFlowTest {
    private val compose = createEmptyComposeRule()
    private val robot = ShellRobot(compose)

    @get:Rule
    val rules: RuleChain = RuleChain.outerRule(CleanSlateUnlessRestoring()).around(compose)

    @After
    fun close() = robot.close()

    @Test
    fun a_pairingHappyPathReachesHome() {
        robot.signInWith("PAIR-SHELL-01")
        robot.await(SignInTags.KEY_OFFERED).assertTextContains("sha256", substring = true)
        robot.tap(SignInTags.KEY_TRUST)
        robot.await(HomeTags.SCREEN)
        robot.await(HomeTags.row("call-approve-1"))
    }

    @Test
    fun b_aWrongCodeIsRefusedOnThePairingScreen() {
        robot.signInWith("PAIR-WRONG")
        robot.await(SignInTags.PAIRING_ERROR)
        assertTrue("a refused code returns to the pairing step", robot.shows(SignInTags.PAIRING_SCREEN))
    }

    @Test
    fun b1_aRefusedTypedCodeReturnsToTypedEntryWithTheFieldFocused() {
        robot.launch(
            LaunchArguments.INSTANCE to TestInstance.address,
            LaunchArguments.PATH to LaunchArguments.PATH_PAIRING
        )
        robot.tap(SignInTags.PAIRING_TYPE)
        robot.await(SignInTags.PAIRING_CODE).performTextInput("PAIR-WRONG")
        robot.tap(SignInTags.PAIRING_SUBMIT)
        robot.await(SignInTags.PAIRING_ERROR)
        robot.await(SignInTags.PAIRING_CODE).assertIsFocused().assertTextContains("PAIR-WRONG")
        assertFalse("the camera prompt is not drawn again", robot.shows(SignInTags.PAIRING_RATIONALE))
        assertFalse("the scanner is not opened again", robot.shows(SignInTags.PAIRING_SCANNER))
    }

    @Test
    fun b2_anExpiredCodeSaysSo() {
        robot.signInWith("PAIR-EXPIRED")
        robot.await(SignInTags.PAIRING_ERROR)
        val expired = TestInstance.application.getString(
            io.systemprompt.mobile.feature.signin.R.string.sign_in_error_code_expired
        )
        robot.await(SignInTags.PAIRING_ERROR)
        assertTrue(compose.onAllNodes(androidx.compose.ui.test.hasText(expired)).fetchSemanticsNodes().isNotEmpty())
    }

    @Test
    fun c_refusingAFirstUseKeySignsOut() {
        robot.signInWith("PAIR-SHELL-02")
        robot.await(SignInTags.KEY_PROMPT)
        robot.tap(SignInTags.KEY_REFUSE)
        robot.await(SignInTags.OPTIONS)
    }

    @Test
    fun d1_aSessionIsSignedInAndItsKeyPinned() {
        robot.signedIn("PAIR-SHELL-03")
    }

    @Test
    fun d2_aChangedKeyIsRefusedByDefault() {
        CleanSlate.pin(OTHER_KEY)
        robot.launch()
        robot.await(SignInTags.KEY_CHANGED)
        robot.await(SignInTags.KEY_PINNED).assertTextContains("sha256", substring = true)
        assertFalse("trusting the new key takes a second step", robot.shows(SignInTags.KEY_CONFIRM))
        robot.tap(SignInTags.KEY_REFUSE)
        robot.await(SignInTags.SIGNED_OUT)
    }

    @Test
    fun e_anUnreadablePinIsASyncError() {
        robot.signedIn("PAIR-SHELL-04")
        CleanSlate.pin("not a key")
        runBlocking { checkNotNull(TestInstance.application.holder.session()).sync() }
        robot.await(SignInTags.SYNC_ERROR)
        robot.await(SignInTags.SYNC_RETRY)
    }

    @Test
    fun f_belowTheMinimumVersionOffersTheUpdate() {
        robot.launch(LaunchArguments.INSTANCE to TestInstance.address, LaunchArguments.APP_VERSION to "0.0.1")
        robot.await(SignInTags.BELOW_MINIMUM)
        robot.await(SignInTags.UPDATE)
    }

    @Test
    fun g_aManagedLockFixesTheInstance() {
        robot.launch(LaunchArguments.LOCKED_INSTANCE to TestInstance.address)
        robot.await(InstanceScreenTags.LOCKED)
        robot.await(InstanceScreenTags.ADDRESS).assertTextEquals(TestInstance.address)
        assertTrue(
            "the address is text, not a field",
            compose.onAllNodes(hasSetTextAction()).fetchSemanticsNodes().isEmpty()
        )
        robot.tap(InstanceScreenTags.DISCOVER)
        robot.await(SignInTags.OPTIONS)
        assertFalse("a locked app offers no other instance", robot.shows(SignInTags.BACK))
    }

    @Test
    fun h_signOutReturnsToTheOptionsWithItsReason() {
        robot.signedIn("PAIR-SHELL-05")
        robot.tap(HomeTags.SIGN_OUT)
        robot.await(SignInTags.SIGNED_OUT)
    }

    @Test
    fun i_theBrowserPathSignsInThroughTheRedirect() {
        TestInstance.application.holder.redirectOverride = RedirectBrowser.REDIRECT
        TestInstance.application.holder.browserOverride = { url -> RedirectBrowser.open(url) }
        robot.launch(LaunchArguments.INSTANCE to TestInstance.address)
        robot.tap(SignInTags.BROWSER)
        robot.await(SignInTags.KEY_PROMPT, timeoutMillis = 2 * ShellRobot.TIMEOUT_MILLIS)
        robot.tap(SignInTags.KEY_TRUST)
        robot.await(HomeTags.SCREEN)
        val sync = checkNotNull(TestInstance.application.holder.session()).state().sync
        assertTrue("the browser sign-in synced: $sync", sync is uniffi.systemprompt_mobile.SyncState.Synced)
    }

    @Test
    fun r1_aSignedInSessionIsSealed() {
        robot.signedIn("PAIR-SHELL-06")
    }

    @Test
    fun r2_aNewProcessRestoresItWithoutASignInScreen() {
        robot.launch()
        val sawSignIn = mutableListOf<String>()
        compose.waitUntil(ShellRobot.TIMEOUT_MILLIS) {
            listOf(InstanceScreenTags.TITLE, SignInTags.OPTIONS, SignInTags.KEY_PROMPT)
                .filter { robot.shows(it) }
                .let { sawSignIn += it }
            robot.shows(HomeTags.SCREEN)
        }
        assertTrue("no sign-in screen was drawn during the restore: $sawSignIn", sawSignIn.isEmpty())
    }

    /**
     * Wipes the app's data before every test except the second of a pair (r2_, d2_), which needs what the
     * one before it kept.
     */
    private class CleanSlateUnlessRestoring : org.junit.rules.TestRule {
        override fun apply(base: org.junit.runners.model.Statement, description: org.junit.runner.Description) =
            object : org.junit.runners.model.Statement() {
                override fun evaluate() {
                    val continues = description.methodName?.let { it.startsWith("r2_") || it.startsWith("d2_") } == true
                    if (!continues) CleanSlate.wipe()
                    base.evaluate()
                }
            }
    }

    private companion object {
        /** A valid key that is not the scripted instance's: 32 zero bytes. */
        const val OTHER_KEY = "AAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAA="
    }
}
