package io.systemprompt.mobile

import androidx.compose.ui.test.assertIsOff
import androidx.compose.ui.test.assertIsOn
import androidx.compose.ui.test.assertIsSelected
import androidx.compose.ui.test.junit4.v2.createEmptyComposeRule
import androidx.compose.ui.test.onAllNodesWithText
import androidx.test.ext.junit.runners.AndroidJUnit4
import androidx.test.platform.app.InstrumentationRegistry
import io.systemprompt.mobile.feature.api.Routes
import io.systemprompt.mobile.feature.preferences.PreferencesTags
import io.systemprompt.mobile.feature.signin.SignInTags
import org.junit.After
import org.junit.Assume.assumeTrue
import org.junit.Before
import org.junit.Rule
import org.junit.Test
import org.junit.rules.RuleChain
import org.junit.runner.RunWith
import uniffi.systemprompt_mobile.ThemeChoice

/**
 * preferences.settings against core's scripted instance serving shared/scripts/preferences-flow.json (an instance
 * that names its documentation and a contact, and suggests the dark theme). The runner argument `script` names
 * it; the suite skips against any other script. Each test signs in with a code of its own.
 */
@RunWith(AndroidJUnit4::class)
class PreferencesFlowTest {
    private val compose = createEmptyComposeRule()
    private val robot = ShellRobot(compose)

    @get:Rule
    val rules: RuleChain = RuleChain.outerRule(CleanSlate()).around(compose)

    @Before
    fun scripted() {
        val script = InstrumentationRegistry.getArguments().getString("script")
        assumeTrue("the scripted instance serves preferences-flow.json", script == SCRIPT)
    }

    @After
    fun close() = robot.close()

    @Test
    fun theSettingsNameTheAccountTheInstanceItsHelpAndTheVersions() {
        open("PREF-01")
        robot.await(PreferencesTags.ACCOUNT)
        robot.waitFor("the instance's name") { shows(TestInstance.DISPLAY_NAME) }
        robot.await(PreferencesTags.OPEN_DOCS)
        robot.await(PreferencesTags.OPEN_CONTACT)
        robot.await(PreferencesTags.FEATURES)
        robot.await(PreferencesTags.DIAGNOSTICS)
        robot.await(PreferencesTags.LICENCES)
        robot.tap(PreferencesTags.COPY_DIAGNOSTICS)
        robot.await(PreferencesTags.COPIED)
    }

    @Test
    fun theNotificationsChoiceIsKeptAcrossALaunch() {
        open("PREF-02")
        robot.await(PreferencesTags.NOTIFICATIONS_TOGGLE).assertIsOn()
        robot.tap(PreferencesTags.NOTIFICATIONS_TOGGLE)
        robot.await(PreferencesTags.NOTIFICATIONS_TOGGLE).assertIsOff()
        robot.close()
        robot.launch(Routes.EXTRA_ROUTE to Routes.PREFERENCES)
        robot.await(PreferencesTags.NOTIFICATIONS_TOGGLE).assertIsOff()
    }

    @Test
    fun aThemeChoiceIsKeptAndTheSystemsCanBeChosenAgain() {
        open("PREF-03")
        try {
            robot.tap(PreferencesTags.theme(ThemeChoice.DARK))
            robot.waitFor("the dark theme chosen") { selected(PreferencesTags.theme(ThemeChoice.DARK)) }
        } finally {
            robot.tap(PreferencesTags.theme(ThemeChoice.SYSTEM))
        }
        robot.await(PreferencesTags.theme(ThemeChoice.SYSTEM)).assertIsSelected()
    }

    @Test
    fun signOutAsksFirstAndThenSignsOut() {
        open("PREF-04")
        robot.tap(PreferencesTags.SIGN_OUT)
        robot.await(PreferencesTags.CONFIRM_SIGN_OUT)
        robot.tap(PreferencesTags.SIGN_OUT_CANCEL)
        robot.tap(PreferencesTags.SIGN_OUT)
        robot.tap(PreferencesTags.SIGN_OUT_CONFIRM)
        robot.waitFor("the sign-in screen") {
            robot.shows(SignInTags.INSTANCE_SCREEN) || robot.shows(SignInTags.OPTIONS)
        }
    }

    private fun shows(text: String): Boolean =
        compose.onAllNodesWithText(text, useUnmergedTree = true).fetchSemanticsNodes().isNotEmpty()

    private fun selected(tag: String): Boolean = runCatching {
        robot.await(tag).assertIsSelected()
    }.isSuccess

    /** Signs in with [code], then opens the settings from a cold start. */
    private fun open(code: String) {
        robot.signedIn(code)
        robot.close()
        robot.launch(Routes.EXTRA_ROUTE to Routes.PREFERENCES)
        robot.await(PreferencesTags.SCREEN)
    }

    private companion object {
        const val SCRIPT = "preferences-flow"
    }
}
