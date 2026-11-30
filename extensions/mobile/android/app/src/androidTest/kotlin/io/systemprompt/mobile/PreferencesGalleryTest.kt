package io.systemprompt.mobile

import android.graphics.Bitmap
import android.os.SystemClock
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.Surface
import androidx.compose.runtime.Composable
import androidx.compose.runtime.mutableStateOf
import androidx.compose.ui.Modifier
import androidx.compose.ui.semantics.semantics
import androidx.compose.ui.semantics.testTagsAsResourceId
import androidx.compose.ui.test.junit4.v2.createComposeRule
import androidx.compose.ui.test.onNodeWithTag
import androidx.test.ext.junit.runners.AndroidJUnit4
import androidx.test.platform.app.InstrumentationRegistry
import io.systemprompt.mobile.design.AppTheme
import io.systemprompt.mobile.feature.preferences.InstanceAccount
import io.systemprompt.mobile.feature.preferences.PreferencesTags
import io.systemprompt.mobile.feature.preferences.SettingsActions
import io.systemprompt.mobile.feature.preferences.SettingsContext
import io.systemprompt.mobile.feature.preferences.SettingsScreen
import java.io.File
import org.junit.Rule
import org.junit.Test
import org.junit.runner.RunWith
import uniffi.systemprompt_mobile.Feature
import uniffi.systemprompt_mobile.FeaturePhase
import uniffi.systemprompt_mobile.PreferencesSnapshot
import uniffi.systemprompt_mobile.Settings
import uniffi.systemprompt_mobile.SupportFacts
import uniffi.systemprompt_mobile.ThemeChoice

/**
 * The settings states the scripted instance cannot put the app in (a setting this device could not keep, a
 * sign-out in flight), drawn from the snapshot the library would report, in both themes. With the runner argument
 * `preferencesGallery` set, each is also captured (the screenshot tour's preferences part pulls them).
 */
@RunWith(AndroidJUnit4::class)
class PreferencesGalleryTest {
    @get:Rule
    val compose = createComposeRule()

    @Test
    fun settingsStatesTheInstanceCannotScript() = themes { theme ->
        settings(snapshot.copy(saveFailed = true))
        shows(PreferencesTags.SAVE_FAILED)
        capture("preferences.settings", "save_failed", theme)

        settings(snapshot.copy(phase = FeaturePhase.Waiting, signingOut = true))
        shows(PreferencesTags.SIGNING_OUT)
        capture("preferences.settings", "signing_out", theme)
    }

    private val content = mutableStateOf<@Composable () -> Unit>({})
    private val dark = mutableStateOf(false)

    private fun themes(body: (String) -> Unit) {
        compose.setContent {
            AppTheme(darkTheme = dark.value) {
                Surface(
                    modifier = Modifier
                        .fillMaxSize()
                        .semantics { testTagsAsResourceId = true },
                    color = MaterialTheme.colorScheme.surface
                ) { content.value() }
            }
        }
        // Why: the test's window is shown after setContent returns; the first capture of a run came back blank.
        compose.waitForIdle()
        SystemClock.sleep(WINDOW_SHOWN_MILLIS)
        listOf(false to "light", true to "dark").forEach { (isDark, theme) ->
            compose.runOnIdle { dark.value = isDark }
            body(theme)
        }
    }

    private fun settings(state: PreferencesSnapshot) = draw {
        SettingsScreen(
            state = state,
            context = SettingsContext(account, appVersion = "0.70.0", appThemeSupported = true),
            actions = SettingsActions({}, {}, {}, {}, {}, onBack = {})
        )
    }

    private fun draw(next: @Composable () -> Unit) {
        compose.runOnIdle { content.value = next }
        compose.waitForIdle()
    }

    private fun shows(tag: String) {
        compose.onNodeWithTag(tag, useUnmergedTree = true).assertExists()
    }

    private fun capture(screen: String, name: String, theme: String) {
        val out = InstrumentationRegistry.getArguments().getString("preferencesGallery") ?: return
        // Why: the window posts its first frame after the composition is idle; a screenshot taken before it is blank.
        compose.waitForIdle()
        SystemClock.sleep(FRAME_SETTLE_MILLIS)
        val shot = InstrumentationRegistry.getInstrumentation().uiAutomation.takeScreenshot() ?: return
        val directory = File(InstrumentationRegistry.getInstrumentation().targetContext.getExternalFilesDir(null), out)
        directory.mkdirs()
        File(directory, "$screen--$name--$theme.png").outputStream().use {
            shot.compress(Bitmap.CompressFormat.PNG, PNG_QUALITY, it)
        }
    }

    private companion object {
        const val PNG_QUALITY = 100
        const val FRAME_SETTLE_MILLIS = 500L
        const val WINDOW_SHOWN_MILLIS = 2_000L
        val account = InstanceAccount(
            user = "Scripted User",
            email = "user@example.com",
            instanceName = "Scripted Instance",
            docsUrl = null,
            contactEmail = null,
            suggestedTheme = null
        )
        val snapshot = PreferencesSnapshot(
            phase = FeaturePhase.Content,
            settings = Settings(ThemeChoice.SYSTEM, notifications = true),
            support = SupportFacts("0.70.0", "http://127.0.0.1:8772", listOf(Feature.DOCUMENTS, Feature.PREFERENCES)),
            saveFailed = false,
            signingOut = false
        )
    }
}
