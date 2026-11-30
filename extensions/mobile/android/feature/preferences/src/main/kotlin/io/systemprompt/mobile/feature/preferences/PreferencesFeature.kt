package io.systemprompt.mobile.feature.preferences

import android.content.ClipData
import android.content.ClipboardManager
import androidx.compose.runtime.Composable
import androidx.compose.runtime.getValue
import androidx.compose.runtime.remember
import androidx.compose.ui.platform.LocalContext
import androidx.compose.ui.platform.LocalUriHandler
import androidx.compose.ui.res.stringResource
import androidx.lifecycle.compose.collectAsStateWithLifecycle
import androidx.lifecycle.viewmodel.compose.viewModel
import io.systemprompt.mobile.design.AppIcons
import io.systemprompt.mobile.design.LoadingSkeleton
import io.systemprompt.mobile.feature.api.FeatureContext
import io.systemprompt.mobile.feature.api.FeatureDestination
import io.systemprompt.mobile.feature.api.FeatureEntry
import io.systemprompt.mobile.feature.api.Placement
import io.systemprompt.mobile.feature.api.Routes
import uniffi.systemprompt_mobile.Feature
import uniffi.systemprompt_mobile.MobileException

/** The preferences feature's entry: what the shell registers. One screen, the settings. */
object PreferencesFeature : FeatureEntry {
    override val feature = Feature.PREFERENCES
    override val title = R.string.preferences_title
    override val icon = AppIcons.Preferences
    override val placement = Placement.TopBar
    override val destinations = listOf(
        FeatureDestination(Routes.PREFERENCES) { SettingsDestination(it) }
    )
}

@Composable
private fun SettingsDestination(context: FeatureContext) {
    val host = context.host
    val platform = LocalContext.current.applicationContext
    val preferences = remember(host.app) {
        try {
            host.app.preferences(DeviceSettingsStore(platform.filesDir))
        } catch (_: MobileException) {
            null
        }
    }
    if (preferences == null) {
        LoadingSkeleton()
        return
    }
    val account = remember(host.app) {
        try {
            host.app.session().state().let { accountOf(it.user, it.instance.displayName, it.appearance) }
        } catch (_: MobileException) {
            null
        }
    }
    val model: PreferencesViewModel = viewModel(
        key = PreferencesViewModel.KEY,
        factory = PreferencesViewModel.factory({ preferences }) { applyTheme(platform, it) }
    )
    val state by model.state.collectAsStateWithLifecycle()
    val links = LocalUriHandler.current
    val clipLabel = stringResource(R.string.preferences_diagnostics)
    SettingsScreen(
        state = state,
        context = SettingsContext(account, remember { appVersionOf(platform) }, appThemeSupported),
        actions = SettingsActions(
            onTheme = model::setTheme,
            onNotifications = model::setNotifications,
            onSignOut = model::signOut,
            onCopyDiagnostics = { text ->
                platform.getSystemService(ClipboardManager::class.java)
                    ?.setPrimaryClip(ClipData.newPlainText(clipLabel, text))
            },
            // Why: a link the device has no app for is not an error of the instance's; nothing more to show.
            onOpenLink = { runCatching { links.openUri(it) } },
            onBack = if (host.canGoBack) host::back else null
        )
    )
}
