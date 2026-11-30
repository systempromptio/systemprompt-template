package io.systemprompt.mobile.feature.preferences

import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.widthIn
import androidx.compose.foundation.rememberScrollState
import androidx.compose.foundation.verticalScroll
import androidx.compose.runtime.Composable
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.platform.testTag
import androidx.compose.ui.res.stringResource
import io.systemprompt.mobile.design.AppIcons
import io.systemprompt.mobile.design.AppTheme
import io.systemprompt.mobile.design.AppTopBar
import io.systemprompt.mobile.design.ErrorState
import io.systemprompt.mobile.design.IconAction
import io.systemprompt.mobile.design.LoadingSkeleton
import io.systemprompt.mobile.design.Notice
import io.systemprompt.mobile.design.NoticeTone
import io.systemprompt.mobile.design.UiAction
import uniffi.systemprompt_mobile.FeaturePhase
import uniffi.systemprompt_mobile.PreferencesSnapshot

/**
 * preferences.settings: who is signed in and to which instance; the theme; whether this device wants
 * notifications; the features the instance admits; help the instance names; the diagnostics a support request
 * carries; the licences; and sign-out, confirmed before it is sent and shown while it runs. A setting this device
 * could not keep is said, with the setting in effect still shown.
 */
@Composable
fun SettingsScreen(
    state: PreferencesSnapshot,
    context: SettingsContext,
    actions: SettingsActions,
    modifier: Modifier = Modifier
) {
    Column(modifier = modifier.fillMaxSize().testTag(PreferencesTags.SCREEN)) {
        AppTopBar(
            title = stringResource(R.string.preferences_title),
            navigation = actions.onBack?.let {
                IconAction(AppIcons.Back, stringResource(R.string.preferences_back), it)
            }
        )
        Column(
            modifier = Modifier
                .weight(1f)
                .verticalScroll(rememberScrollState())
                .widthIn(max = AppTheme.spacing.contentMaxWidth)
                .fillMaxWidth()
                .align(Alignment.CenterHorizontally)
                .padding(horizontal = AppTheme.spacing.x4, vertical = AppTheme.spacing.x3),
            verticalArrangement = Arrangement.spacedBy(AppTheme.spacing.x4)
        ) {
            SettingsBody(state, context, actions)
        }
    }
}

@Composable
private fun SettingsBody(state: PreferencesSnapshot, context: SettingsContext, actions: SettingsActions) {
    when (val phase = state.phase) {
        FeaturePhase.Loading -> LoadingSkeleton(rows = 4, modifier = Modifier.testTag(PreferencesTags.LOADING))

        is FeaturePhase.Error -> ErrorState(
            title = stringResource(R.string.preferences_error_title),
            body = faultText(phase.fault),
            retry = UiAction(stringResource(R.string.preferences_back)) { actions.onBack?.invoke() },
            modifier = Modifier.testTag(PreferencesTags.ERROR)
        )

        else -> Column(
            modifier = Modifier.testTag(PreferencesTags.CONTENT),
            verticalArrangement = Arrangement.spacedBy(AppTheme.spacing.x4)
        ) {
            if (state.saveFailed) {
                Notice(
                    tone = NoticeTone.Critical,
                    title = stringResource(R.string.preferences_save_failed_title),
                    body = stringResource(R.string.preferences_save_failed_body),
                    modifier = Modifier.testTag(PreferencesTags.SAVE_FAILED)
                )
            }
            AccountSection(context.account, state.support.instance)
            AppearanceSection(state.settings.theme, context, actions.onTheme)
            NotificationsSection(state.settings.notifications, actions.onNotifications)
            FeaturesSection(state.support.admitted)
            context.account?.let { HelpSection(it, actions.onOpenLink) }
            DiagnosticsSection(state.support, context.appVersion, actions.onCopyDiagnostics)
            LicencesSection()
            SignOutSection(state.signingOut, context.account?.instanceName, actions.onSignOut)
        }
    }
}
