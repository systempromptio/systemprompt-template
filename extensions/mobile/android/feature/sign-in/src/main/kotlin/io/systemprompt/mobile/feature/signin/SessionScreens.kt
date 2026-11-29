package io.systemprompt.mobile.feature.signin

import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.runtime.Composable
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.saveable.rememberSaveable
import androidx.compose.runtime.setValue
import androidx.compose.ui.Modifier
import androidx.compose.ui.platform.testTag
import androidx.compose.ui.res.stringResource
import io.systemprompt.mobile.design.AppButton
import io.systemprompt.mobile.design.AppCard
import io.systemprompt.mobile.design.AppIcons
import io.systemprompt.mobile.design.AppTheme
import io.systemprompt.mobile.design.ButtonOptions
import io.systemprompt.mobile.design.ButtonVariant
import io.systemprompt.mobile.design.Fingerprint
import io.systemprompt.mobile.design.ListRow
import io.systemprompt.mobile.design.Notice
import io.systemprompt.mobile.design.NoticeTone
import io.systemprompt.mobile.design.RowDetails

/** The key-trust and sync screens, by the session screen the state is drawn as. */
@Composable
fun SessionFlow(screen: SessionScreen, actions: SessionActions, fault: ActionFault?, modifier: Modifier = Modifier) {
    when (screen) {
        is SessionScreen.KeyPrompt -> KeyPromptScreen(screen, actions, fault, modifier)

        is SessionScreen.KeyChanged -> KeyChangedScreen(screen, actions, fault, modifier)

        is SessionScreen.SyncFailed -> SyncFailedScreen(screen, actions, fault, modifier)

        is SessionScreen.BuildRefused -> BuildRefusedScreen(screen, actions, fault, modifier)

        SessionScreen.Syncing, SessionScreen.SignedOut, SessionScreen.Ready -> ProgressScreen(
            tag = SignInTags.SYNCING,
            title = stringResource(R.string.sign_in_sync_title),
            body = stringResource(R.string.sign_in_sync_body),
            modifier = modifier
        )
    }
}

@Composable
private fun ActionFaultNotice(fault: ActionFault?) {
    if (fault == null) return
    Notice(
        tone = NoticeTone.Critical,
        title = stringResource(R.string.sign_in_error_unexpected),
        body = Fault.OfAction(fault).message().text()
    )
}

/** sign_in.key_trust.prompt: the first use of the instance's key, with its fingerprint. */
@Composable
private fun KeyPromptScreen(
    screen: SessionScreen.KeyPrompt,
    actions: SessionActions,
    fault: ActionFault?,
    modifier: Modifier
) {
    SignInFrame(tag = SignInTags.KEY_PROMPT, modifier = modifier) {
        ActionFaultNotice(fault)
        SignInHeader(
            title = stringResource(R.string.sign_in_key_title),
            body = stringResource(R.string.sign_in_key_body)
        )
        Fingerprint(
            label = stringResource(R.string.sign_in_key_offered),
            value = screen.offered,
            modifier = Modifier.testTag(SignInTags.KEY_OFFERED)
        )
        Column(verticalArrangement = Arrangement.spacedBy(AppTheme.spacing.x3)) {
            AppButton(
                text = stringResource(R.string.sign_in_key_trust),
                onClick = actions.acceptKey,
                options = ButtonOptions(leadingIcon = AppIcons.Key),
                modifier = Modifier
                    .fillMaxWidth()
                    .testTag(SignInTags.KEY_TRUST)
            )
            AppButton(
                text = stringResource(R.string.sign_in_key_refuse),
                onClick = actions.signOut,
                variant = ButtonVariant.Secondary,
                modifier = Modifier
                    .fillMaxWidth()
                    .testTag(SignInTags.KEY_REFUSE)
            )
        }
    }
}

/**
 * sign_in.key_trust.changed_key: drawn to alarm. Refusing (signing out) is the primary action; trusting the
 * new key takes a second, explicit confirmation.
 */
@Composable
private fun KeyChangedScreen(
    screen: SessionScreen.KeyChanged,
    actions: SessionActions,
    fault: ActionFault?,
    modifier: Modifier
) {
    var confirming by rememberSaveable { mutableStateOf(false) }
    SignInFrame(tag = SignInTags.KEY_CHANGED, modifier = modifier) {
        ActionFaultNotice(fault)
        SignInHeader(title = stringResource(R.string.sign_in_key_changed_title), body = null)
        Notice(
            tone = NoticeTone.Critical,
            title = stringResource(R.string.sign_in_key_changed_warning),
            body = stringResource(R.string.sign_in_key_changed_body)
        )
        Fingerprint(
            label = stringResource(R.string.sign_in_key_changed_pinned),
            value = screen.pinned,
            modifier = Modifier.testTag(SignInTags.KEY_PINNED)
        )
        Fingerprint(
            label = stringResource(R.string.sign_in_key_changed_offered),
            value = screen.offered,
            critical = true,
            modifier = Modifier.testTag(SignInTags.KEY_OFFERED)
        )
        AppButton(
            text = stringResource(R.string.sign_in_key_changed_refuse),
            onClick = actions.signOut,
            options = ButtonOptions(leadingIcon = AppIcons.SignOut),
            modifier = Modifier
                .fillMaxWidth()
                .testTag(SignInTags.KEY_REFUSE)
        )
        ChangedKeyDecision(confirming, onConfirming = { confirming = it }, onAccept = actions.acceptChangedKey)
    }
}

/** sign_in.sync.error: why the sync failed, when it last succeeded, a retry and sign-out. */
@Composable
private fun SyncFailedScreen(
    screen: SessionScreen.SyncFailed,
    actions: SessionActions,
    fault: ActionFault?,
    modifier: Modifier
) {
    SignInFrame(tag = SignInTags.SYNC_ERROR, modifier = modifier, footer = { SignOutButton(actions.signOut) }) {
        ActionFaultNotice(fault)
        val message = screen.fault.message().text()
        val body =
            screen.lastSynced?.let { message + " " + stringResource(R.string.sign_in_sync_last, formatInstant(it)) }
                ?: message
        SignInHeader(
            title = stringResource(R.string.sign_in_sync_error_title),
            body = body,
            bodyTag = SignInTags.SYNC_ERROR_MESSAGE
        )
        AppButton(
            text = stringResource(R.string.sign_in_sync_retry),
            onClick = actions.sync,
            options = ButtonOptions(leadingIcon = AppIcons.Refresh),
            modifier = Modifier
                .fillMaxWidth()
                .testTag(SignInTags.SYNC_RETRY)
        )
    }
}

/** sign_in.sync.error for a build the instance refuses: the features it requires and this build lacks. */
@Composable
private fun BuildRefusedScreen(
    screen: SessionScreen.BuildRefused,
    actions: SessionActions,
    fault: ActionFault?,
    modifier: Modifier
) {
    SignInFrame(tag = SignInTags.BUILD_REFUSED, modifier = modifier, footer = { SignOutButton(actions.signOut) }) {
        ActionFaultNotice(fault)
        SignInHeader(title = stringResource(R.string.sign_in_build_refused_title), body = null)
        Notice(
            tone = NoticeTone.Critical,
            title = stringResource(R.string.sign_in_build_refused_warning),
            body = stringResource(R.string.sign_in_build_refused_body)
        )
        AppCard {
            screen.missing.forEach { feature ->
                ListRow(title = stringResource(feature.title()), details = RowDetails(leadingIcon = AppIcons.Close))
            }
        }
    }
}

@Composable
private fun SignOutButton(onSignOut: () -> Unit) {
    AppButton(
        text = stringResource(R.string.sign_in_sync_sign_out),
        onClick = onSignOut,
        variant = ButtonVariant.Secondary,
        options = ButtonOptions(leadingIcon = AppIcons.SignOut),
        modifier = Modifier
            .fillMaxWidth()
            .testTag(SignInTags.SYNC_SIGN_OUT)
    )
}

/** Trusting a changed key: one step to ask for it, a second, explained one to do it. */
@Composable
private fun ChangedKeyDecision(confirming: Boolean, onConfirming: (Boolean) -> Unit, onAccept: () -> Unit) {
    if (confirming) {
        Notice(
            tone = NoticeTone.Critical,
            title = stringResource(R.string.sign_in_key_changed_confirm_title),
            body = stringResource(R.string.sign_in_key_changed_confirm_body)
        )
        AppButton(
            text = stringResource(R.string.sign_in_key_changed_confirm),
            onClick = onAccept,
            variant = ButtonVariant.Secondary,
            modifier = Modifier
                .fillMaxWidth()
                .testTag(SignInTags.KEY_CONFIRM)
        )
        AppButton(
            text = stringResource(R.string.sign_in_key_changed_cancel),
            onClick = { onConfirming(false) },
            variant = ButtonVariant.Text,
            modifier = Modifier.fillMaxWidth()
        )
    } else {
        AppButton(
            text = stringResource(R.string.sign_in_key_changed_review),
            onClick = { onConfirming(true) },
            variant = ButtonVariant.Text,
            modifier = Modifier
                .fillMaxWidth()
                .testTag(SignInTags.KEY_REVIEW)
        )
    }
}
