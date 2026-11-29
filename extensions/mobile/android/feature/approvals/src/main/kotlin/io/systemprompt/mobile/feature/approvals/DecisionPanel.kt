package io.systemprompt.mobile.feature.approvals

import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.padding
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.saveable.rememberSaveable
import androidx.compose.runtime.setValue
import androidx.compose.ui.Modifier
import androidx.compose.ui.platform.testTag
import androidx.compose.ui.res.stringResource
import androidx.compose.ui.semantics.LiveRegionMode
import androidx.compose.ui.semantics.heading
import androidx.compose.ui.semantics.liveRegion
import androidx.compose.ui.semantics.semantics
import io.systemprompt.mobile.design.AppButton
import io.systemprompt.mobile.design.AppCard
import io.systemprompt.mobile.design.AppIcons
import io.systemprompt.mobile.design.AppTextField
import io.systemprompt.mobile.design.AppTheme
import io.systemprompt.mobile.design.ButtonOptions
import io.systemprompt.mobile.design.ButtonVariant
import io.systemprompt.mobile.design.FieldOptions
import io.systemprompt.mobile.design.SectionHeader
import uniffi.systemprompt_mobile.ApprovalDecision
import uniffi.systemprompt_mobile.ApprovalView
import uniffi.systemprompt_mobile.FeatureFault

/**
 * Where the decision on a pending call is: whether one is in flight, and whether policy refused an allow, in which
 * case neither allow is offered again and deny is the answer left.
 */
internal data class DecisionState(val deciding: Boolean, val allowRefused: Boolean = false)

/** Whether [fault], the last decision's, means policy refused an allow. */
internal fun allowRefusal(fault: FeatureFault?): Boolean = fault is FeatureFault.Forbidden

/** The three answers. */
internal enum class Choice { Once, Session, Deny }

/**
 * The three answers to a pending call, each with what it does. Deny is always one tap. An allow that lasts the
 * session, or one that widens the agent's access, is never one tap: the first tap shows what it grants and asks
 * for a second, deliberate confirmation, which cancel or deny can still replace. While a decision is in flight
 * every answer waits, and the one sent shows that it was received.
 */
@Composable
internal fun DecisionPanel(view: ApprovalView, state: DecisionState, onDecide: (ApprovalDecision) -> Unit) {
    var armed by rememberSaveable(view.callId) { mutableStateOf<Choice?>(null) }
    var chosen by rememberSaveable(view.callId) { mutableStateOf<Choice?>(null) }
    var reason by rememberSaveable(view.callId) { mutableStateOf("") }
    val send = { choice: Choice ->
        chosen = choice
        armed = null
        onDecide(decisionOf(choice, reason))
    }
    val deciding = state.deciding
    Column(verticalArrangement = Arrangement.spacedBy(AppTheme.spacing.x3)) {
        SectionHeader(title = stringResource(R.string.approvals_choose))
        if (deciding) {
            Text(
                text = stringResource(R.string.approvals_deciding),
                style = MaterialTheme.typography.bodyMedium,
                color = MaterialTheme.colorScheme.onSurfaceVariant,
                modifier = Modifier
                    .semantics { liveRegion = LiveRegionMode.Polite }
                    .testTag(ApprovalsTags.DECIDING)
            )
        }
        val confirming = armed
        if (confirming != null && !deciding) {
            ConfirmAllow(view, confirming, onConfirm = { send(confirming) }, onCancel = { armed = null })
        } else {
            AllowChoices(view, state, chosen) { choice ->
                if (choice == Choice.Session || view.widening != null) armed = choice else send(choice)
            }
        }
        AppTextField(
            value = reason,
            onValueChange = { reason = it },
            label = stringResource(R.string.approvals_deny_reason),
            options = FieldOptions(enabled = !deciding, inputModifier = Modifier.testTag(ApprovalsTags.REASON))
        )
        ChoiceButton(
            text = ChoiceText(
                label = stringResource(R.string.approvals_deny),
                consequence = stringResource(R.string.approvals_deny_consequence)
            ),
            variant = ButtonVariant.Secondary,
            options = ButtonOptions(enabled = !deciding, loading = deciding && chosen == Choice.Deny),
            tag = ApprovalsTags.DENY
        ) { send(Choice.Deny) }
    }
}

@Composable
private fun AllowChoices(view: ApprovalView, state: DecisionState, chosen: Choice?, onChoose: (Choice) -> Unit) {
    val deciding = state.deciding
    val offered = !deciding && !state.allowRefused
    val refusal = if (state.allowRefused) stringResource(R.string.approvals_fault_policy_body) else null
    ChoiceButton(
        text = ChoiceText(
            label = stringResource(R.string.approvals_allow_once),
            consequence = refusal ?: stringResource(R.string.approvals_allow_once_consequence, view.tool)
        ),
        variant = allowOnceVariant(widening = view.widening != null || state.allowRefused),
        options = ButtonOptions(enabled = offered, loading = deciding && chosen == Choice.Once),
        tag = ApprovalsTags.ALLOW_ONCE
    ) { onChoose(Choice.Once) }
    ChoiceButton(
        text = ChoiceText(
            label = stringResource(R.string.approvals_allow_session),
            consequence = refusal ?: stringResource(R.string.approvals_allow_session_consequence, view.tool)
        ),
        variant = ButtonVariant.Secondary,
        options = ButtonOptions(enabled = offered, loading = deciding && chosen == Choice.Session),
        tag = ApprovalsTags.ALLOW_SESSION
    ) { onChoose(Choice.Session) }
}

@Composable
private fun ConfirmAllow(view: ApprovalView, choice: Choice, onConfirm: () -> Unit, onCancel: () -> Unit) {
    val session = choice == Choice.Session
    AppCard {
        Column(verticalArrangement = Arrangement.spacedBy(AppTheme.spacing.x3)) {
            Text(
                text = stringResource(
                    if (session) R.string.approvals_confirm_title_session else R.string.approvals_confirm_title_once
                ),
                style = MaterialTheme.typography.titleMedium,
                modifier = Modifier.semantics {
                    heading()
                    liveRegion = LiveRegionMode.Polite
                }
            )
            Text(
                text = stringResource(
                    if (session) {
                        R.string.approvals_allow_session_consequence
                    } else {
                        R.string.approvals_allow_once_consequence
                    },
                    view.tool
                ),
                style = MaterialTheme.typography.bodyMedium
            )
            view.widening?.let {
                Text(
                    text = stringResource(R.string.approvals_confirm_widening, it.text()),
                    style = MaterialTheme.typography.bodyMedium,
                    color = MaterialTheme.colorScheme.error
                )
            }
            AppButton(
                text = stringResource(
                    if (session) R.string.approvals_confirm_session else R.string.approvals_confirm_once
                ),
                onClick = onConfirm,
                options = ButtonOptions(leadingIcon = AppIcons.Check),
                modifier = Modifier
                    .fillMaxWidth()
                    .testTag(ApprovalsTags.CONFIRM)
            )
            AppButton(
                text = stringResource(R.string.approvals_confirm_cancel),
                onClick = onCancel,
                variant = ButtonVariant.Text,
                modifier = Modifier
                    .fillMaxWidth()
                    .testTag(ApprovalsTags.CANCEL)
            )
        }
    }
}

@Composable
private fun ChoiceButton(
    text: ChoiceText,
    variant: ButtonVariant,
    options: ButtonOptions,
    tag: String,
    onClick: () -> Unit
) {
    Column(verticalArrangement = Arrangement.spacedBy(AppTheme.spacing.x1)) {
        AppButton(
            text = text.label,
            onClick = onClick,
            variant = variant,
            options = options,
            modifier = Modifier
                .fillMaxWidth()
                .testTag(tag)
        )
        Text(
            text = text.consequence,
            style = MaterialTheme.typography.bodySmall,
            color = MaterialTheme.colorScheme.onSurfaceVariant,
            modifier = Modifier.padding(horizontal = AppTheme.spacing.x1)
        )
    }
}

/**
 * Allow once is the filled answer only when it widens nothing: a widening must not pull the eye to the risky
 * answer.
 */
internal fun allowOnceVariant(widening: Boolean): ButtonVariant =
    if (widening) ButtonVariant.Secondary else ButtonVariant.Primary

/** An answer's label and what it does. */
private data class ChoiceText(val label: String, val consequence: String)

/** The decision a choice sends; a deny carries the reason typed, when there is one. */
internal fun decisionOf(choice: Choice, reason: String): ApprovalDecision = when (choice) {
    Choice.Once -> ApprovalDecision.Allow
    Choice.Session -> ApprovalDecision.AllowForSession
    Choice.Deny -> ApprovalDecision.Deny(reason.trim().ifEmpty { null })
}
