package io.systemprompt.mobile.feature.approvals

import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.PaddingValues
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.widthIn
import androidx.compose.foundation.rememberScrollState
import androidx.compose.foundation.verticalScroll
import androidx.compose.material3.HorizontalDivider
import androidx.compose.material3.MaterialTheme
import androidx.compose.runtime.Composable
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.platform.testTag
import androidx.compose.ui.res.stringResource
import io.systemprompt.mobile.design.AppCard
import io.systemprompt.mobile.design.AppIconButton
import io.systemprompt.mobile.design.AppIcons
import io.systemprompt.mobile.design.AppTheme
import io.systemprompt.mobile.design.AppTopBar
import io.systemprompt.mobile.design.EmptyState
import io.systemprompt.mobile.design.ErrorState
import io.systemprompt.mobile.design.IconAction
import io.systemprompt.mobile.design.ListRow
import io.systemprompt.mobile.design.LoadingSkeleton
import io.systemprompt.mobile.design.PullToRefresh
import io.systemprompt.mobile.design.RowDetails
import io.systemprompt.mobile.design.RunStatus
import io.systemprompt.mobile.design.SectionHeader
import io.systemprompt.mobile.design.StatusChip
import io.systemprompt.mobile.design.UiAction
import uniffi.systemprompt_mobile.ApprovalsSnapshot
import uniffi.systemprompt_mobile.DecidedApproval
import uniffi.systemprompt_mobile.FeaturePhase
import uniffi.systemprompt_mobile.Recording

/**
 * approvals.recent: the calls waiting for the person, then those decided, each in the order the library gives
 * them; every phase of the queue (loading, empty, stale with its time, error with a retry); pull to refresh.
 */
@Composable
fun ApprovalsRecentScreen(
    state: ApprovalsSnapshot,
    refreshing: Boolean,
    actions: RecentActions,
    modifier: Modifier = Modifier
) {
    Column(modifier = modifier.fillMaxSize().testTag(ApprovalsTags.RECENT)) {
        AppTopBar(
            title = stringResource(R.string.approvals_title),
            navigation = actions.onBack?.let { IconAction(AppIcons.Back, stringResource(R.string.approvals_back), it) }
        ) {
            AppIconButton(
                icon = AppIcons.Refresh,
                contentDescription = stringResource(R.string.approvals_refresh),
                onClick = actions.onRefresh,
                modifier = Modifier.testTag(ApprovalsTags.REFRESH)
            )
        }
        PullToRefresh(refreshing = refreshing, onRefresh = actions.onRefresh, modifier = Modifier.weight(1f)) {
            Column(
                modifier = Modifier
                    .fillMaxSize()
                    .verticalScroll(rememberScrollState())
                    .widthIn(max = AppTheme.spacing.contentMaxWidth)
                    .align(Alignment.TopCenter)
                    .padding(horizontal = AppTheme.spacing.x4, vertical = AppTheme.spacing.x3),
                verticalArrangement = Arrangement.spacedBy(AppTheme.spacing.x4)
            ) {
                RecentBody(state, actions)
            }
        }
    }
}

@Composable
private fun RecentBody(state: ApprovalsSnapshot, actions: RecentActions) {
    when (val phase = state.phase) {
        FeaturePhase.Loading -> LoadingSkeleton(rows = 4, modifier = Modifier.testTag(ApprovalsTags.RECENT_LOADING))

        FeaturePhase.Empty -> EmptyState(
            icon = AppIcons.Approval,
            title = stringResource(R.string.approvals_recent_empty_title),
            body = stringResource(R.string.approvals_recent_empty_body),
            action = UiAction(stringResource(R.string.approvals_refresh), actions.onRefresh),
            modifier = Modifier.testTag(ApprovalsTags.RECENT_EMPTY)
        )

        is FeaturePhase.Error -> ErrorState(
            title = stringResource(R.string.approvals_recent_error_title),
            body = faultText(phase.fault),
            retry = UiAction(stringResource(R.string.approvals_refresh), actions.onRefresh),
            modifier = Modifier.testTag(ApprovalsTags.RECENT_ERROR)
        )

        FeaturePhase.Content, FeaturePhase.Waiting, is FeaturePhase.Stale -> {
            if (phase is FeaturePhase.Stale) StaleBanner(Stale(phase.since, phase.fault), actions.onRefresh)
            if (state.pending.isNotEmpty()) PendingSection(state, actions.onOpen)
            if (state.decided.isNotEmpty()) DecidedSection(state.decided, actions.onOpen)
        }
    }
}

@Composable
private fun PendingSection(state: ApprovalsSnapshot, onOpen: (String) -> Unit) {
    RowsCard(stringResource(R.string.approvals_recent_waiting), ApprovalsTags.RECENT_WAITING, state.pending.size) { i ->
        val view = state.pending[i]
        // Why: the section heading already says the call waits; only a decision in flight earns a chip.
        val deciding = view.callId in state.deciding
        RecentRow(
            key = view.callId,
            text = RowText(
                title = view.summary,
                supporting = stringResource(R.string.approvals_recent_row_supporting, view.agent, view.tool),
                secondary = stringResource(R.string.approvals_request_expires, formatInstant(view.expiresAt))
            ),
            status = if (deciding) RunStatus.Waiting to stringResource(R.string.approvals_deciding) else null,
            onOpen = onOpen
        )
    }
}

@Composable
private fun DecidedSection(decided: List<DecidedApproval>, onOpen: (String) -> Unit) {
    RowsCard(stringResource(R.string.approvals_recent_decided), ApprovalsTags.RECENT_DECIDED, decided.size) { i ->
        val done = decided[i]
        val view = done.view
        val label = stringResource(done.outcome.label())
        RecentRow(
            key = done.callId,
            text = RowText(
                title = view?.summary ?: stringResource(R.string.approvals_unknown_call, done.callId),
                supporting = view?.let { stringResource(R.string.approvals_recent_row_supporting, it.agent, it.tool) },
                secondary = stringResource(R.string.approvals_decided_at, formatInstant(done.decidedAt))
            ),
            status = done.outcome.status() to if (done.recording == Recording.DECIDED_ELSEWHERE) {
                stringResource(R.string.approvals_outcome_elsewhere, label)
            } else {
                label
            },
            onOpen = onOpen
        )
    }
}

@Composable
private fun RowsCard(title: String, tag: String, count: Int, row: @Composable (Int) -> Unit) {
    Column(modifier = Modifier.testTag(tag)) {
        SectionHeader(title = title)
        AppCard(contentPadding = PaddingValues(vertical = AppTheme.spacing.x1)) {
            repeat(count) { index ->
                if (index > 0) HorizontalDivider(color = MaterialTheme.colorScheme.outlineVariant)
                row(index)
            }
        }
    }
}

@Composable
private fun RecentRow(key: String, text: RowText, status: Pair<RunStatus, String>?, onOpen: (String) -> Unit) {
    Column(
        modifier = Modifier
            .fillMaxWidth()
            .padding(horizontal = AppTheme.spacing.x4)
    ) {
        ListRow(
            title = text.title,
            details = RowDetails(
                supporting = text.supporting,
                secondarySupporting = text.secondary,
                leadingIcon = AppIcons.Approval,
                chevron = true
            ),
            onClick = { onOpen(key) },
            modifier = Modifier.testTag(ApprovalsTags.row(key))
        )
        if (status != null) {
            StatusChip(
                status = status.first,
                label = status.second,
                modifier = Modifier.padding(
                    start = AppTheme.sizes.avatar + AppTheme.spacing.x3,
                    bottom = AppTheme.spacing.x3
                )
            )
        }
    }
}

/** A row's title and its two supporting lines. */
private data class RowText(val title: String, val supporting: String?, val secondary: String)
