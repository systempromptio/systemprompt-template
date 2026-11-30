package io.systemprompt.mobile.feature.preferences

import androidx.annotation.StringRes
import androidx.compose.runtime.Composable
import androidx.compose.ui.res.stringResource
import uniffi.systemprompt_mobile.Feature
import uniffi.systemprompt_mobile.FeatureFault
import uniffi.systemprompt_mobile.InstanceThemeMode
import uniffi.systemprompt_mobile.ThemeChoice
import uniffi.systemprompt_mobile.TransportFailure

/** What the copied diagnostics read: one labelled fact per line, no secret (the library's support facts). */
fun diagnosticsText(facts: List<Pair<String, String>>): String =
    facts.joinToString(separator = "\n") { (label, value) -> "$label: $value" }

@StringRes
internal fun ThemeChoice.label(): Int = when (this) {
    ThemeChoice.SYSTEM -> R.string.preferences_theme_system
    ThemeChoice.LIGHT -> R.string.preferences_theme_light
    ThemeChoice.DARK -> R.string.preferences_theme_dark
}

@StringRes
internal fun InstanceThemeMode.label(): Int = when (this) {
    InstanceThemeMode.SYSTEM -> R.string.preferences_theme_system
    InstanceThemeMode.LIGHT -> R.string.preferences_theme_light
    InstanceThemeMode.DARK -> R.string.preferences_theme_dark
}

@StringRes
internal fun Feature.label(): Int = when (this) {
    Feature.CHAT -> R.string.preferences_feature_chat
    Feature.RUNS -> R.string.preferences_feature_runs
    Feature.APPROVALS -> R.string.preferences_feature_approvals
    Feature.INBOX -> R.string.preferences_feature_inbox
    Feature.DOCUMENTS -> R.string.preferences_feature_documents
    Feature.PREFERENCES -> R.string.preferences_feature_preferences
}

/** The message a fault is drawn as. */
@Composable
internal fun faultText(fault: FeatureFault): String = when (fault) {
    FeatureFault.CredentialRefused -> stringResource(R.string.preferences_fault_credential)

    is FeatureFault.Forbidden, FeatureFault.PolicyDenied -> stringResource(R.string.preferences_fault_forbidden)

    is FeatureFault.NotFound, is FeatureFault.Limit -> stringResource(R.string.preferences_fault_refused)

    FeatureFault.BelowMinimumVersion -> stringResource(R.string.preferences_fault_below_minimum)

    is FeatureFault.Network -> if (fault.failure is TransportFailure.Certificate) {
        stringResource(R.string.preferences_fault_certificate)
    } else {
        stringResource(R.string.preferences_fault_network)
    }

    is FeatureFault.Protocol -> stringResource(R.string.preferences_fault_protocol)
}
