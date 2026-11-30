package io.systemprompt.mobile.feature.preferences

import uniffi.systemprompt_mobile.ThemeChoice

/** What preferences.settings can ask: change a setting, sign out, copy the diagnostics, open a link, go back. */
data class SettingsActions(
    val onTheme: (ThemeChoice) -> Unit,
    val onNotifications: (Boolean) -> Unit,
    val onSignOut: () -> Unit,
    val onCopyDiagnostics: (String) -> Unit,
    val onOpenLink: (String) -> Unit,
    val onBack: (() -> Unit)?
)

/** What the settings draw besides the library's snapshot: the session's account and this build's version. */
data class SettingsContext(val account: InstanceAccount?, val appVersion: String?, val appThemeSupported: Boolean)
