package io.systemprompt.mobile.feature.preferences

import android.app.UiModeManager
import android.content.Context
import android.content.pm.PackageManager
import android.os.Build
import uniffi.systemprompt_mobile.ThemeChoice

/** Whether this version of Android lets an app choose its own light or dark theme (Android 12 and later). */
internal val appThemeSupported: Boolean get() = Build.VERSION.SDK_INT >= Build.VERSION_CODES.S

/**
 * Hands the person's theme to the platform, which keeps it for this app across launches and redraws every
 * screen in it. Before Android 12 the platform has no per-app choice: the setting is kept and the screen says so.
 */
internal fun applyTheme(context: Context, choice: ThemeChoice) {
    if (Build.VERSION.SDK_INT < Build.VERSION_CODES.S) return
    val modes = context.getSystemService(UiModeManager::class.java) ?: return
    modes.setApplicationNightMode(
        when (choice) {
            ThemeChoice.SYSTEM -> UiModeManager.MODE_NIGHT_AUTO
            ThemeChoice.LIGHT -> UiModeManager.MODE_NIGHT_NO
            ThemeChoice.DARK -> UiModeManager.MODE_NIGHT_YES
        }
    )
}

/** This build's version name, as the platform reports it for the installed package. */
internal fun appVersionOf(context: Context): String? = try {
    val info = if (Build.VERSION.SDK_INT >= Build.VERSION_CODES.TIRAMISU) {
        context.packageManager.getPackageInfo(context.packageName, PackageManager.PackageInfoFlags.of(0))
    } else {
        @Suppress("DEPRECATION")
        context.packageManager.getPackageInfo(context.packageName, 0)
    }
    info.versionName
} catch (_: PackageManager.NameNotFoundException) {
    null
}
