package io.systemprompt.mobile.feature.inbox

import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.runtime.Composable
import androidx.compose.ui.Modifier
import androidx.compose.ui.graphics.vector.ImageVector
import androidx.compose.ui.platform.testTag
import androidx.compose.ui.res.stringResource
import io.systemprompt.mobile.design.AppButton
import io.systemprompt.mobile.design.AppIcons
import io.systemprompt.mobile.design.AppTheme
import io.systemprompt.mobile.design.ButtonOptions
import io.systemprompt.mobile.design.ButtonVariant
import io.systemprompt.mobile.design.Notice
import io.systemprompt.mobile.design.NoticeTone

/**
 * The push part of the feed: asking the person to allow notifications, their refusal with the way to the
 * settings, and then where the library says this device's token stands, with the one action each state offers.
 */
@Composable
internal fun PushPart(card: PushCard, actions: PushActions) {
    val text = card.text()
    Column(
        modifier = Modifier
            .fillMaxWidth()
            .testTag(card.tag()),
        verticalArrangement = Arrangement.spacedBy(AppTheme.spacing.x2)
    ) {
        Notice(
            tone = text.tone,
            title = text.title,
            body = text.body,
            icon = text.icon ?: if (text.tone == NoticeTone.Critical) AppIcons.Alert else AppIcons.Info
        )
        card.action(actions)?.let { action ->
            AppButton(
                text = stringResource(action.label),
                onClick = action.onClick,
                variant = action.variant,
                options = ButtonOptions(loading = card == PushCard.Registering),
                modifier = Modifier
                    .fillMaxWidth()
                    .testTag(action.tag)
            )
        }
    }
}

private data class PushText(
    val tone: NoticeTone,
    val title: String,
    val body: String,
    val icon: ImageVector? = null
)

private data class PushButton(val label: Int, val tag: String, val variant: ButtonVariant, val onClick: () -> Unit)

@Composable
private fun PushCard.text(): PushText = when (this) {
    PushCard.Ask -> PushText(
        NoticeTone.Info,
        stringResource(R.string.inbox_push_ask_title),
        stringResource(R.string.inbox_push_ask_body)
    )

    PushCard.Denied -> PushText(
        NoticeTone.Info,
        stringResource(R.string.inbox_push_denied_title),
        stringResource(R.string.inbox_push_denied_body),
        AppIcons.Offline
    )

    PushCard.Unavailable -> PushText(
        NoticeTone.Info,
        stringResource(R.string.inbox_push_unavailable_title),
        stringResource(R.string.inbox_push_unavailable_body)
    )

    PushCard.Ready -> PushText(
        NoticeTone.Info,
        stringResource(R.string.inbox_push_ready_title),
        stringResource(R.string.inbox_push_ready_body)
    )

    PushCard.Registering -> PushText(
        NoticeTone.Info,
        stringResource(R.string.inbox_push_registering_title),
        stringResource(R.string.inbox_push_registering_body)
    )

    is PushCard.Registered -> PushText(
        NoticeTone.Info,
        stringResource(R.string.inbox_push_registered_title),
        stringResource(
            R.string.inbox_push_registered_body,
            registration.provider.text(),
            formatMinute(registration.registeredAt)
        ),
        AppIcons.Check
    )

    is PushCard.Revoked -> PushText(
        NoticeTone.Info,
        stringResource(R.string.inbox_push_revoked_title),
        stringResource(
            if (canRegister) R.string.inbox_push_revoked_body else R.string.inbox_push_revoked_body_no_provider
        )
    )

    is PushCard.Failed -> PushText(
        NoticeTone.Critical,
        stringResource(R.string.inbox_push_failed_title),
        faultText(fault)
    )

    PushCard.Refused -> PushText(
        NoticeTone.Critical,
        stringResource(R.string.inbox_push_refused_title),
        stringResource(R.string.inbox_push_refused_body)
    )
}

private fun PushCard.action(actions: PushActions): PushButton? = when (this) {
    PushCard.Ask -> PushButton(R.string.inbox_push_allow, InboxTags.PUSH_ALLOW, ButtonVariant.Primary, actions.onAllow)

    PushCard.Denied ->
        PushButton(R.string.inbox_push_settings, InboxTags.PUSH_SETTINGS, ButtonVariant.Secondary, actions.onSettings)

    PushCard.Unavailable -> null

    PushCard.Ready, PushCard.Registering, PushCard.Refused ->
        PushButton(R.string.inbox_push_register, InboxTags.PUSH_REGISTER, ButtonVariant.Primary, actions.onRegister)

    is PushCard.Registered ->
        PushButton(R.string.inbox_push_revoke, InboxTags.PUSH_REVOKE, ButtonVariant.Text, actions.onRevoke)

    is PushCard.Revoked -> if (canRegister) {
        PushButton(R.string.inbox_push_register, InboxTags.PUSH_REGISTER, ButtonVariant.Secondary, actions.onRegister)
    } else {
        null
    }

    is PushCard.Failed -> if (canRegister) {
        PushButton(R.string.inbox_push_retry, InboxTags.PUSH_REGISTER, ButtonVariant.Secondary, actions.onRegister)
    } else {
        null
    }
}

/** The tag each push state is published under, for the tests and the tour. */
fun PushCard.tag(): String = when (this) {
    PushCard.Ask -> InboxTags.PUSH_ASK
    PushCard.Denied -> InboxTags.PUSH_DENIED
    PushCard.Unavailable -> InboxTags.PUSH_UNAVAILABLE
    PushCard.Ready -> InboxTags.PUSH_READY
    PushCard.Registering -> InboxTags.PUSH_REGISTERING
    is PushCard.Registered -> InboxTags.PUSH_REGISTERED
    is PushCard.Revoked -> InboxTags.PUSH_REVOKED
    is PushCard.Failed -> InboxTags.PUSH_FAILED
    PushCard.Refused -> InboxTags.PUSH_REFUSED
}
