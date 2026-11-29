package io.systemprompt.mobile.feature.preferences

import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.heightIn
import androidx.compose.foundation.selection.toggleable
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.Switch
import androidx.compose.material3.SwitchDefaults
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.saveable.rememberSaveable
import androidx.compose.runtime.setValue
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.platform.testTag
import androidx.compose.ui.res.pluralStringResource
import androidx.compose.ui.res.stringResource
import androidx.compose.ui.semantics.LiveRegionMode
import androidx.compose.ui.semantics.Role
import androidx.compose.ui.semantics.liveRegion
import androidx.compose.ui.semantics.semantics
import io.systemprompt.mobile.design.AppButton
import io.systemprompt.mobile.design.AppCard
import io.systemprompt.mobile.design.AppIcons
import io.systemprompt.mobile.design.AppTheme
import io.systemprompt.mobile.design.ButtonOptions
import io.systemprompt.mobile.design.ButtonVariant
import io.systemprompt.mobile.design.LabelledValue
import io.systemprompt.mobile.design.ListRow
import io.systemprompt.mobile.design.Notice
import io.systemprompt.mobile.design.NoticeTone
import io.systemprompt.mobile.design.RowDetails
import io.systemprompt.mobile.design.SectionHeader
import io.systemprompt.mobile.design.SegmentedTabs
import uniffi.systemprompt_mobile.Feature
import uniffi.systemprompt_mobile.SupportFacts
import uniffi.systemprompt_mobile.ThemeChoice

/** A titled group of settings. */
@Composable
private fun Section(title: String, tag: String, content: @Composable () -> Unit) {
    Column(modifier = Modifier.testTag(tag)) {
        SectionHeader(title = title)
        AppCard {
            Column(verticalArrangement = Arrangement.spacedBy(AppTheme.spacing.x3)) { content() }
        }
    }
}

@Composable
private fun Note(text: String, modifier: Modifier = Modifier) {
    Text(
        text = text,
        style = MaterialTheme.typography.bodySmall,
        color = MaterialTheme.colorScheme.onSurfaceVariant,
        modifier = modifier
    )
}

@Composable
internal fun AccountSection(account: InstanceAccount?, address: String) {
    Section(stringResource(R.string.preferences_account), PreferencesTags.ACCOUNT) {
        LabelledValue(
            label = stringResource(R.string.preferences_signed_in_as),
            value = account?.user ?: stringResource(R.string.preferences_user_unknown)
        )
        account?.email?.let { LabelledValue(label = stringResource(R.string.preferences_email), value = it) }
        account?.instanceName?.let {
            LabelledValue(label = stringResource(R.string.preferences_instance), value = it)
        }
        LabelledValue(label = stringResource(R.string.preferences_address), value = address, monospace = true)
    }
}

@Composable
internal fun AppearanceSection(theme: ThemeChoice, context: SettingsContext, onTheme: (ThemeChoice) -> Unit) {
    val choices = ThemeChoice.entries
    Section(stringResource(R.string.preferences_appearance), PreferencesTags.APPEARANCE) {
        SegmentedTabs(
            labels = choices.map { stringResource(it.label()) },
            selected = choices.indexOf(theme),
            onSelect = { onTheme(choices[it]) },
            tags = choices.map { PreferencesTags.theme(it) }
        )
        context.account?.suggestedTheme?.let {
            Note(stringResource(R.string.preferences_theme_suggested, stringResource(it.label())))
        }
        if (!context.appThemeSupported) Note(stringResource(R.string.preferences_theme_unsupported))
    }
}

@Composable
internal fun NotificationsSection(on: Boolean, onChange: (Boolean) -> Unit) {
    Section(stringResource(R.string.preferences_notifications), PreferencesTags.NOTIFICATIONS) {
        Row(
            modifier = Modifier
                .fillMaxWidth()
                .heightIn(min = AppTheme.spacing.touchTarget)
                .toggleable(value = on, role = Role.Switch, onValueChange = onChange)
                .testTag(PreferencesTags.NOTIFICATIONS_TOGGLE),
            horizontalArrangement = Arrangement.spacedBy(AppTheme.spacing.x3),
            verticalAlignment = Alignment.CenterVertically
        ) {
            Column(modifier = Modifier.weight(1f)) {
                Text(
                    text = stringResource(R.string.preferences_notifications_toggle),
                    style = MaterialTheme.typography.bodyLarge
                )
                Text(
                    text = stringResource(if (on) R.string.preferences_on else R.string.preferences_off),
                    style = MaterialTheme.typography.bodySmall,
                    color = MaterialTheme.colorScheme.onSurfaceVariant
                )
            }
            Switch(
                checked = on,
                onCheckedChange = null,
                colors = SwitchDefaults.colors(
                    checkedTrackColor = MaterialTheme.colorScheme.primary,
                    checkedThumbColor = MaterialTheme.colorScheme.onPrimary
                )
            )
        }
        Note(stringResource(R.string.preferences_notifications_note))
    }
}

@Composable
internal fun FeaturesSection(admitted: List<Feature>) {
    Section(
        pluralStringResource(R.plurals.preferences_features, admitted.size, admitted.size),
        PreferencesTags.FEATURES
    ) {
        admitted.forEach { feature ->
            ListRow(title = stringResource(feature.label()), details = RowDetails(leadingIcon = AppIcons.Check))
        }
        Note(stringResource(R.string.preferences_features_note))
    }
}

@Composable
internal fun HelpSection(account: InstanceAccount, onOpen: (String) -> Unit) {
    val docs = account.docsUrl
    val contact = account.contactEmail
    if (docs == null && contact == null) return
    Section(stringResource(R.string.preferences_help), PreferencesTags.HELP) {
        docs?.let {
            AppButton(
                text = stringResource(R.string.preferences_help_docs),
                onClick = { onOpen(it) },
                variant = ButtonVariant.Secondary,
                options = ButtonOptions(leadingIcon = AppIcons.Browser),
                modifier = Modifier.fillMaxWidth().testTag(PreferencesTags.OPEN_DOCS)
            )
        }
        contact?.let {
            AppButton(
                text = stringResource(R.string.preferences_help_contact, it),
                onClick = { onOpen("mailto:$it") },
                variant = ButtonVariant.Secondary,
                modifier = Modifier.fillMaxWidth().testTag(PreferencesTags.OPEN_CONTACT)
            )
        }
    }
}

@Composable
internal fun DiagnosticsSection(support: SupportFacts, appVersion: String?, onCopy: (String) -> Unit) {
    val versions = listOfNotNull(
        appVersion?.let { stringResource(R.string.preferences_app_version) to it },
        stringResource(R.string.preferences_library_version) to support.harnessVersion
    )
    val facts = versions + listOf(
        stringResource(R.string.preferences_address) to support.instance,
        stringResource(R.string.preferences_admitted) to support.admitted.map { stringResource(it.label()) }
            .joinToString(", ")
    )
    var copied by rememberSaveable { mutableStateOf(false) }
    Section(stringResource(R.string.preferences_diagnostics), PreferencesTags.DIAGNOSTICS) {
        versions.forEach { (label, value) -> LabelledValue(label = label, value = value, monospace = true) }
        Note(stringResource(R.string.preferences_diagnostics_note))
        AppButton(
            text = stringResource(R.string.preferences_copy_diagnostics),
            onClick = {
                onCopy(diagnosticsText(facts))
                copied = true
            },
            variant = ButtonVariant.Secondary,
            modifier = Modifier.fillMaxWidth().testTag(PreferencesTags.COPY_DIAGNOSTICS)
        )
        if (copied) {
            Note(
                stringResource(R.string.preferences_copied),
                Modifier
                    .semantics { liveRegion = LiveRegionMode.Polite }
                    .testTag(PreferencesTags.COPIED)
            )
        }
    }
}

@Composable
internal fun LicencesSection() {
    Section(stringResource(R.string.preferences_licences), PreferencesTags.LICENCES) {
        LabelledValue(
            label = stringResource(R.string.preferences_licence_app),
            value = stringResource(R.string.preferences_licence_app_value)
        )
        LabelledValue(
            label = stringResource(R.string.preferences_licence_font),
            value = stringResource(R.string.preferences_licence_font_value)
        )
    }
}

/** Sign-out: one tap asks, a second confirms; while it runs the button shows it was received. */
@Composable
internal fun SignOutSection(signingOut: Boolean, instanceName: String?, onSignOut: () -> Unit) {
    var armed by rememberSaveable { mutableStateOf(false) }
    Column(verticalArrangement = Arrangement.spacedBy(AppTheme.spacing.x3)) {
        if (armed || signingOut) {
            Notice(
                tone = NoticeTone.Info,
                title = stringResource(R.string.preferences_sign_out_title),
                body = instanceName?.let { stringResource(R.string.preferences_sign_out_body_named, it) }
                    ?: stringResource(R.string.preferences_sign_out_body),
                modifier = Modifier.testTag(PreferencesTags.CONFIRM_SIGN_OUT)
            )
            AppButton(
                text = stringResource(
                    if (signingOut) R.string.preferences_signing_out else R.string.preferences_sign_out_confirm
                ),
                onClick = onSignOut,
                options = ButtonOptions(loading = signingOut, leadingIcon = AppIcons.SignOut),
                modifier = Modifier
                    .fillMaxWidth()
                    .testTag(if (signingOut) PreferencesTags.SIGNING_OUT else PreferencesTags.SIGN_OUT_CONFIRM)
            )
            if (!signingOut) {
                AppButton(
                    text = stringResource(R.string.preferences_sign_out_cancel),
                    onClick = { armed = false },
                    variant = ButtonVariant.Text,
                    modifier = Modifier.fillMaxWidth().testTag(PreferencesTags.SIGN_OUT_CANCEL)
                )
            }
        } else {
            AppButton(
                text = stringResource(R.string.preferences_sign_out),
                onClick = { armed = true },
                variant = ButtonVariant.Secondary,
                options = ButtonOptions(leadingIcon = AppIcons.SignOut),
                modifier = Modifier.fillMaxWidth().testTag(PreferencesTags.SIGN_OUT)
            )
        }
    }
}
