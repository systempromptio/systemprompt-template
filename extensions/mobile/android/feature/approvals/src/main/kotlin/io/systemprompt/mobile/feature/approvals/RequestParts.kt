package io.systemprompt.mobile.feature.approvals

import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.platform.testTag
import androidx.compose.ui.res.stringResource
import androidx.compose.ui.semantics.heading
import androidx.compose.ui.semantics.semantics
import io.systemprompt.mobile.design.AgentAvatar
import io.systemprompt.mobile.design.AppButton
import io.systemprompt.mobile.design.AppCard
import io.systemprompt.mobile.design.AppTheme
import io.systemprompt.mobile.design.Banner
import io.systemprompt.mobile.design.BannerTone
import io.systemprompt.mobile.design.ButtonVariant
import io.systemprompt.mobile.design.LabelledValue
import io.systemprompt.mobile.design.Notice
import io.systemprompt.mobile.design.NoticeTone
import io.systemprompt.mobile.design.RunStatus
import io.systemprompt.mobile.design.StatusChip
import io.systemprompt.mobile.design.UiAction
import uniffi.systemprompt_mobile.ApprovalOutcome
import uniffi.systemprompt_mobile.ApprovalView
import uniffi.systemprompt_mobile.FeatureFault

@Composable
internal fun PendingRequest(screen: RequestScreen.Pending, actions: RequestActions) {
    val view = screen.view
    Column(
        modifier = Modifier.testTag(ApprovalsTags.PENDING),
        verticalArrangement = Arrangement.spacedBy(AppTheme.spacing.x4)
    ) {
        screen.stale?.let { StaleBanner(it, actions.onRefresh) }
        RequestHeader(view) {
            StatusChip(status = RunStatus.Waiting, label = stringResource(R.string.approvals_request_status_waiting))
            Text(
                text = stringResource(R.string.approvals_request_expires, formatInstant(view.expiresAt)),
                style = MaterialTheme.typography.bodySmall,
                color = MaterialTheme.colorScheme.onSurfaceVariant
            )
        }
        view.widening?.let {
            Notice(
                tone = NoticeTone.Critical,
                title = stringResource(R.string.approvals_widening_title),
                body = it.text(),
                modifier = Modifier.testTag(ApprovalsTags.WIDENING)
            )
        }
        screen.fault?.let { DecisionFaultNotice(it) }
        DecisionPanel(
            view = view,
            state = DecisionState(deciding = screen.deciding, allowRefused = allowRefusal(screen.fault)),
            onDecide = actions.onDecide
        )
        RequestFacts(view)
    }
}

@Composable
internal fun DecidedRequest(screen: RequestScreen.Decided, actions: RequestActions) {
    val decided = screen.decided
    val tag = when (screen.kind) {
        DecidedKind.Recorded -> ApprovalsTags.DECIDED
        DecidedKind.Elsewhere -> ApprovalsTags.DECIDED_ELSEWHERE
        DecidedKind.TimedOut -> ApprovalsTags.TIMED_OUT
    }
    Column(modifier = Modifier.testTag(tag), verticalArrangement = Arrangement.spacedBy(AppTheme.spacing.x4)) {
        screen.stale?.let { StaleBanner(it, actions.onRefresh) }
        decided.view?.let { view ->
            RequestHeader(view) {
                StatusChip(status = decided.outcome.status(), label = stringResource(decided.outcome.label()))
            }
        } ?: Text(
            text = stringResource(R.string.approvals_unknown_call, decided.callId),
            style = MaterialTheme.typography.titleLarge
        )
        Outcome(screen)
        decided.view?.let { RequestFacts(it) }
        AppButton(
            text = stringResource(R.string.approvals_open_all),
            onClick = actions.onOpenAll,
            variant = ButtonVariant.Secondary,
            modifier = Modifier
                .fillMaxWidth()
                .testTag(ApprovalsTags.OPEN_ALL)
        )
    }
}

@Composable
private fun Outcome(screen: RequestScreen.Decided) {
    val decided = screen.decided
    val outcome = decided.outcome
    val at = formatInstant(decided.decidedAt)
    when (screen.kind) {
        DecidedKind.Recorded -> AppCard {
            Column(verticalArrangement = Arrangement.spacedBy(AppTheme.spacing.x2)) {
                Text(
                    text = stringResource(outcome.recorded()),
                    style = MaterialTheme.typography.titleMedium,
                    modifier = Modifier.semantics { heading() }
                )
                DecidedLines(decided.decidedBy, at, (outcome as? ApprovalOutcome.Denied)?.feedback)
            }
        }

        DecidedKind.Elsewhere -> Column(verticalArrangement = Arrangement.spacedBy(AppTheme.spacing.x2)) {
            Notice(
                tone = NoticeTone.Info,
                title = stringResource(R.string.approvals_elsewhere_title),
                body = stringResource(R.string.approvals_elsewhere_body, stringResource(outcome.label()))
            )
            DecidedLines(decided.decidedBy, at, (outcome as? ApprovalOutcome.Denied)?.feedback)
        }

        DecidedKind.TimedOut -> Notice(
            tone = NoticeTone.Info,
            title = stringResource(R.string.approvals_timed_out_title),
            body = stringResource(
                R.string.approvals_timed_out_body,
                formatInstant(decided.view?.expiresAt ?: decided.decidedAt)
            )
        )
    }
}

@Composable
private fun DecidedLines(decidedBy: String?, at: String, feedback: String?) {
    val style = MaterialTheme.typography.bodyMedium
    val colour = MaterialTheme.colorScheme.onSurfaceVariant
    Text(text = stringResource(R.string.approvals_decided_at, at), style = style, color = colour)
    decidedBy?.let { Text(text = stringResource(R.string.approvals_decided_by, it), style = style, color = colour) }
    feedback?.takeIf { it.isNotBlank() }?.let {
        Text(text = stringResource(R.string.approvals_decided_feedback, it), style = style, color = colour)
    }
}

/** Who asks and what: the agent, the instance's redacted summary, and below them whatever status the screen adds. */
@Composable
internal fun RequestHeader(view: ApprovalView, status: @Composable () -> Unit) {
    AppCard {
        Column(verticalArrangement = Arrangement.spacedBy(AppTheme.spacing.x3)) {
            Row(
                horizontalArrangement = Arrangement.spacedBy(AppTheme.spacing.x3),
                verticalAlignment = Alignment.CenterVertically
            ) {
                AgentAvatar(name = view.agent)
                Column(modifier = Modifier.weight(1f)) {
                    Text(
                        text = stringResource(R.string.approvals_request_asks, view.agent),
                        style = MaterialTheme.typography.labelMedium,
                        color = MaterialTheme.colorScheme.onSurfaceVariant
                    )
                    Text(
                        text = view.summary,
                        style = MaterialTheme.typography.titleLarge,
                        modifier = Modifier
                            .semantics { heading() }
                            .testTag(ApprovalsTags.SUMMARY)
                    )
                }
            }
            Text(
                text = stringResource(R.string.approvals_request_summary_redacted),
                style = MaterialTheme.typography.bodySmall,
                color = MaterialTheme.colorScheme.onSurfaceVariant
            )
            status()
        }
    }
}

/** The facts of a call: the tool, the session, how it runs, who reported it, and when it asked. */
@Composable
internal fun RequestFacts(view: ApprovalView) {
    AppCard(modifier = Modifier.testTag(ApprovalsTags.FACTS)) {
        Column(verticalArrangement = Arrangement.spacedBy(AppTheme.spacing.x3)) {
            LabelledValue(label = stringResource(R.string.approvals_request_tool), value = view.tool, monospace = true)
            LabelledValue(
                label = stringResource(R.string.approvals_request_session),
                value = view.contextId,
                monospace = true
            )
            LabelledValue(
                label = stringResource(R.string.approvals_request_mode),
                value = stringResource(view.mode.label())
            )
            LabelledValue(
                label = stringResource(R.string.approvals_request_reported_by),
                value = view.provenance.text()
            )
            LabelledValue(
                label = stringResource(R.string.approvals_request_requested),
                value = formatInstant(view.requestedAt)
            )
        }
    }
}

/** Why the last decision on this call failed: refused by policy, offline, gone, or another fault. */
@Composable
private fun DecisionFaultNotice(fault: FeatureFault) {
    val (tag, title, body) = when {
        fault == FeatureFault.PolicyDenied -> Triple(
            ApprovalsTags.REFUSED_BY_POLICY,
            stringResource(R.string.approvals_fault_policy_title),
            stringResource(R.string.approvals_fault_policy_body)
        )

        fault.isOffline() -> Triple(
            ApprovalsTags.DECISION_FAULT,
            stringResource(R.string.approvals_fault_offline_title),
            stringResource(R.string.approvals_fault_offline_body)
        )

        fault is FeatureFault.NotFound -> Triple(
            ApprovalsTags.DECISION_FAULT,
            stringResource(R.string.approvals_fault_gone_title),
            faultText(fault)
        )

        else -> Triple(
            ApprovalsTags.DECISION_FAULT,
            stringResource(R.string.approvals_fault_other_title),
            faultText(fault)
        )
    }
    Notice(tone = NoticeTone.Critical, title = title, body = body, modifier = Modifier.testTag(tag))
}

/** The queue's last refresh failed with [stale]'s fault: what is shown is what was current at its time. */
@Composable
internal fun StaleBanner(stale: Stale, onRefresh: () -> Unit) {
    Banner(
        tone = BannerTone.SyncError,
        message = stringResource(R.string.approvals_stale, formatInstant(stale.since), staleCause(stale.fault)),
        action = UiAction(stringResource(R.string.approvals_refresh), onRefresh),
        modifier = Modifier
            .fillMaxWidth()
            .testTag(ApprovalsTags.STALE)
    )
}
