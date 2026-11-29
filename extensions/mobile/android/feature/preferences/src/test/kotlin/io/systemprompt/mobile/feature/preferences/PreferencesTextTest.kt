package io.systemprompt.mobile.feature.preferences

import org.junit.Assert.assertEquals
import org.junit.Assert.assertNull
import org.junit.Test
import uniffi.systemprompt_mobile.Appearance
import uniffi.systemprompt_mobile.AppearanceSource
import uniffi.systemprompt_mobile.Feature
import uniffi.systemprompt_mobile.InstanceThemeMode
import uniffi.systemprompt_mobile.SessionUser
import uniffi.systemprompt_mobile.Settings
import uniffi.systemprompt_mobile.ThemeChoice

class PreferencesTextTest {
    private fun appearance(name: String? = null, docs: String? = null, mode: InstanceThemeMode? = null) = Appearance(
        source = AppearanceSource.MANIFEST,
        displayName = name,
        signInHint = null,
        logoUrl = null,
        themeCssUrl = null,
        docsUrl = docs,
        contactEmail = "",
        theme = null,
        themeMode = mode
    )

    @Test
    fun theAccountNamesThePersonAndTheInstanceAsTheSessionReportsThem() {
        val named = accountOf(
            SessionUser(userId = "u1", displayName = "Scripted User", email = "user@example.com"),
            "Discovery Name",
            appearance("Signed Name", docs = "https://docs.example.com", mode = InstanceThemeMode.DARK)
        )
        assertEquals("Scripted User", named.user)
        assertEquals("user@example.com", named.email)
        assertEquals("Signed Name", named.instanceName)
        assertEquals("https://docs.example.com", named.docsUrl)
        assertNull("a blank contact is no contact", named.contactEmail)
        assertEquals(InstanceThemeMode.DARK, named.suggestedTheme)

        val emailOnly = accountOf(SessionUser(null, null, "user@example.com"), "Discovery Name", appearance())
        assertEquals("user@example.com", emailOnly.user)
        assertNull("the email is not repeated", emailOnly.email)
        assertEquals("Discovery Name", emailOnly.instanceName)
    }

    @Test
    fun theDiagnosticsAreOneLabelledFactPerLine() {
        assertEquals(
            "App version: 0.70.0\nLibrary version: 0.70.0",
            diagnosticsText(listOf("App version" to "0.70.0", "Library version" to "0.70.0"))
        )
    }

    @Test
    fun everyThemeAndFeatureHasItsOwnLabel() {
        assertEquals(ThemeChoice.entries.size, ThemeChoice.entries.map { it.label() }.toSet().size)
        assertEquals(Feature.entries.size, Feature.entries.map { it.label() }.toSet().size)
    }

    @Test
    fun theSettingsFileReadsBackWhatWasWrittenAndNothingElse() {
        val settings = Settings(ThemeChoice.DARK, notifications = false)
        assertEquals(settings, decodeSettings(encodeSettings(settings)))
        assertNull(decodeSettings(""))
        assertNull(decodeSettings("theme=SEPIA\nnotifications=true\n"))
        assertNull(decodeSettings("theme=LIGHT\nnotifications=maybe\n"))
    }
}
