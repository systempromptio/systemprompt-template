package io.systemprompt.mobile.feature.preferences

import android.util.AtomicFile
import java.io.File
import java.io.IOException
import uniffi.systemprompt_mobile.Settings
import uniffi.systemprompt_mobile.SettingsStore
import uniffi.systemprompt_mobile.SettingsStoreException
import uniffi.systemprompt_mobile.ThemeChoice

/**
 * Where this device keeps the person's settings for the shared library: one small file under the app's own
 * files, replaced whole on every save, so a save that fails leaves the last one standing. No secret is kept here.
 */
internal class DeviceSettingsStore(directory: File) : SettingsStore {
    private val file = AtomicFile(File(directory, FILE_NAME))

    override fun load(): Settings? = try {
        decodeSettings(file.readFully().decodeToString())
    } catch (_: IOException) {
        null
    }

    override fun save(settings: Settings) {
        val stream = try {
            file.startWrite()
        } catch (_: IOException) {
            throw SettingsStoreException.Unwritable()
        }
        try {
            stream.write(encodeSettings(settings).encodeToByteArray())
            file.finishWrite(stream)
        } catch (_: IOException) {
            file.failWrite(stream)
            throw SettingsStoreException.Unwritable()
        }
    }

    private companion object {
        const val FILE_NAME = "preferences.settings"
    }
}

private const val THEME = "theme"
private const val NOTIFICATIONS = "notifications"

/** The settings as the file holds them: one key=value per line. */
internal fun encodeSettings(settings: Settings): String =
    "$THEME=${settings.theme.name}\n$NOTIFICATIONS=${settings.notifications}\n"

/** The settings a file holds, or null when it holds something else (the library then uses its defaults). */
internal fun decodeSettings(text: String): Settings? {
    val values = text.lines()
        .mapNotNull { line -> line.split('=', limit = 2).takeIf { it.size == 2 }?.let { it[0] to it[1] } }
        .toMap()
    val theme = ThemeChoice.entries.firstOrNull { it.name == values[THEME] }
    val notifications = values[NOTIFICATIONS]?.toBooleanStrictOrNull()
    return if (theme != null && notifications != null) Settings(theme, notifications) else null
}
