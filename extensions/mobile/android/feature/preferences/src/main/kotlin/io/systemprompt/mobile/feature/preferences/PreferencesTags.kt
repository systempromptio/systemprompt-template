package io.systemprompt.mobile.feature.preferences

import uniffi.systemprompt_mobile.ThemeChoice

/** The ids the tests and the screenshot tour look for; the iOS app uses the same ones. */
object PreferencesTags {
    const val SCREEN = "preferences.settings"
    const val LOADING = "preferences.settings.loading"
    const val ERROR = "preferences.settings.error"
    const val CONTENT = "preferences.settings.content"
    const val SAVE_FAILED = "preferences.settings.save_failed"
    const val ACCOUNT = "preferences.settings.account"
    const val APPEARANCE = "preferences.settings.appearance"
    const val NOTIFICATIONS = "preferences.settings.notifications"
    const val NOTIFICATIONS_TOGGLE = "preferences.settings.notifications.toggle"
    const val FEATURES = "preferences.settings.features"
    const val HELP = "preferences.settings.help"
    const val OPEN_DOCS = "preferences.settings.help.docs"
    const val OPEN_CONTACT = "preferences.settings.help.contact"
    const val DIAGNOSTICS = "preferences.settings.diagnostics"
    const val COPY_DIAGNOSTICS = "preferences.settings.diagnostics.copy"
    const val COPIED = "preferences.settings.diagnostics.copied"
    const val LICENCES = "preferences.settings.licences"
    const val SIGN_OUT = "preferences.settings.sign_out"
    const val CONFIRM_SIGN_OUT = "preferences.settings.confirm_sign_out"
    const val SIGN_OUT_CONFIRM = "preferences.settings.sign_out.confirm"
    const val SIGN_OUT_CANCEL = "preferences.settings.sign_out.cancel"
    const val SIGNING_OUT = "preferences.settings.signing_out"

    fun theme(choice: ThemeChoice): String = "preferences.settings.theme.${choice.name.lowercase()}"
}
