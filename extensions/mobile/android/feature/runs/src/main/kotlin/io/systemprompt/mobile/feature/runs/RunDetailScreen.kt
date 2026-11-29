package io.systemprompt.mobile.feature.runs

import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.FlowRow
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.imePadding
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.widthIn
import androidx.compose.foundation.lazy.LazyColumn
import androidx.compose.foundation.lazy.LazyListState
import androidx.compose.foundation.lazy.items
import androidx.compose.foundation.lazy.rememberLazyListState
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.runtime.MutableState
import androidx.compose.runtime.derivedStateOf
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.saveable.rememberSaveable
import androidx.compose.runtime.setValue
import androidx.compose.runtime.snapshotFlow
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.platform.testTag
import androidx.compose.ui.res.pluralStringResource
import androidx.compose.ui.res.stringResource
import io.systemprompt.mobile.design.AppButton
import io.systemprompt.mobile.design.AppCard
import io.systemprompt.mobile.design.AppIconButton
import io.systemprompt.mobile.design.AppIcons
import io.systemprompt.mobile.design.AppTextField
import io.systemprompt.mobile.design.AppTheme
import io.systemprompt.mobile.design.AppTopBar
import io.systemprompt.mobile.design.Banner
import io.systemprompt.mobile.design.BannerTone
import io.systemprompt.mobile.design.ButtonOptions
import io.systemprompt.mobile.design.ButtonVariant
import io.systemprompt.mobile.design.EmptyState
import io.systemprompt.mobile.design.ErrorState
import io.systemprompt.mobile.design.FieldOptions
import io.systemprompt.mobile.design.IconAction
import io.systemprompt.mobile.design.ListRow
import io.systemprompt.mobile.design.LoadingSkeleton
import io.systemprompt.mobile.design.Notice
import io.systemprompt.mobile.design.NoticeTone
import io.systemprompt.mobile.design.RowDetails
import io.systemprompt.mobile.design.SegmentedTabs
import io.systemprompt.mobile.design.ServedText
import io.systemprompt.mobile.design.StatusChip
import io.systemprompt.mobile.design.UiAction
import uniffi.systemprompt_mobile.FeaturePhase
import uniffi.systemprompt_mobile.RunDetailSnapshot
import uniffi.systemprompt_mobile.SessionEvent
import uniffi.systemprompt_mobile.SessionState
import uniffi.systemprompt_mobile.SessionSummary
import uniffi.systemprompt_mobile.StreamPhase

/**
 * runs.events, runs.outputs and runs.start.cancel: one run as the library follows it. The events are drawn as
 * served, in order, and the list follows the newest unless the person scrolled up; the stream's phase
 * (connecting, live, paused in the background, reconnecting, finished, failed) is shown above them.
 */
@Composable
fun RunDetailScreen(
    opening: RunOpening,
    actions: RunDetailActions,
    navigation: IconAction?,
    modifier: Modifier = Modifier,
    initialTab: RunTab = RunTab.Events
) {
    val summary = (opening as? RunOpening.Open)?.snapshot?.summary
    Column(modifier = modifier.fillMaxSize().testTag(RunsTags.DETAIL)) {
        AppTopBar(
            title = summary?.title ?: stringResource(R.string.runs_run_title),
            subtitle = summary?.agent,
            navigation = navigation
        ) {
            AppIconButton(
                icon = AppIcons.Refresh,
                contentDescription = stringResource(R.string.runs_refresh),
                onClick = actions.onRefresh
            )
        }
        when (opening) {
            RunOpening.Opening -> LoadingSkeleton(
                rows = SKELETON_ROWS,
                modifier = Modifier.padding(AppTheme.spacing.x4).testTag(RunsTags.DETAIL_LOADING)
            )

            is RunOpening.Refused -> ErrorState(
                title = stringResource(R.string.runs_open_error_title),
                body = stringResource(openErrorText(opening.error)),
                retry = UiAction(stringResource(R.string.runs_retry), actions.onReopen),
                modifier = Modifier.padding(AppTheme.spacing.x4).testTag(RunsTags.DETAIL_ERROR)
            )

            is RunOpening.Open -> RunBody(opening.snapshot, actions, initialTab)
        }
    }
}

@Composable
private fun RunBody(snapshot: RunDetailSnapshot, actions: RunDetailActions, initialTab: RunTab) {
    var tab by rememberSaveable { mutableStateOf(initialTab) }
    val list = rememberLazyListState()
    val shown = if (tab == RunTab.Events) snapshot.events else snapshot.outputs
    val following = rememberFollowing(list, shown.size, tab)
    Column(modifier = Modifier.fillMaxSize().imePadding()) {
        StreamRow(
            snapshot.stream,
            snapshot.events.isNotEmpty(),
            Modifier.padding(horizontal = AppTheme.spacing.x4, vertical = AppTheme.spacing.x2)
        )
        SegmentedTabs(
            labels = listOf(
                stringResource(R.string.runs_tab_events, snapshot.events.size),
                stringResource(R.string.runs_tab_outputs, snapshot.outputs.size)
            ),
            selected = tab.ordinal,
            onSelect = { tab = RunTab.entries[it] },
            tags = listOf(RunsTags.TAB_EVENTS, RunsTags.TAB_OUTPUTS),
            modifier = Modifier.padding(horizontal = AppTheme.spacing.x4)
        )
        LazyColumn(
            state = list,
            modifier = Modifier.weight(1f).fillMaxWidth().testTag(RunsTags.EVENTS_LIST),
            verticalArrangement = Arrangement.spacedBy(AppTheme.spacing.x3),
            contentPadding = androidx.compose.foundation.layout.PaddingValues(
                horizontal = AppTheme.spacing.x4,
                vertical = AppTheme.spacing.x3
            )
        ) {
            item(key = "header") { RunHeader(snapshot, actions) }
            if (shown.isEmpty()) {
                item(key = "empty") { EmptyTab(tab, snapshot) }
            } else if (tab == RunTab.Events) {
                items(snapshot.events, key = { "event-${it.seq}" }) { EventRow(it) }
            } else {
                items(snapshot.outputs, key = { "output-${it.seq}" }) { OutputRow(it) }
            }
        }
        if (!following.value && list.canScrollForward) {
            AppButton(
                text = stringResource(R.string.runs_follow_latest),
                onClick = { following.value = true },
                variant = ButtonVariant.Text,
                modifier = Modifier.align(Alignment.CenterHorizontally).testTag(RunsTags.FOLLOW)
            )
        }
        if (snapshot.summary?.state?.ended() == false) SteerComposer(actions.onSteer)
    }
}

/**
 * Whether the list follows its newest row: true until the person scrolls away from the end, and again once they
 * scroll back to it (or ask to). While following, every new row is scrolled into view.
 */
@Composable
private fun rememberFollowing(list: LazyListState, count: Int, tab: RunTab): MutableState<Boolean> {
    val following = remember { mutableStateOf(true) }
    LaunchedEffect(list) {
        var scrolled = false
        snapshotFlow { list.isScrollInProgress }.collect { scrolling ->
            // Why: only the end of a scroll decides; the list is followed again once it is back at its end.
            if (scrolled && !scrolling) following.value = !list.canScrollForward
            scrolled = scrolling
        }
    }
    LaunchedEffect(count, tab, following.value) {
        if (following.value && list.layoutInfo.totalItemsCount > 0) {
            list.animateScrollToItem(list.layoutInfo.totalItemsCount - 1)
        }
    }
    return following
}

@Composable
private fun RunHeader(snapshot: RunDetailSnapshot, actions: RunDetailActions) {
    Column(verticalArrangement = Arrangement.spacedBy(AppTheme.spacing.x3)) {
        when (val phase = snapshot.phase) {
            FeaturePhase.Loading -> if (snapshot.summary == null) {
                LoadingSkeleton(rows = 2, modifier = Modifier.testTag(RunsTags.DETAIL_LOADING))
            }

            is FeaturePhase.Error -> ErrorState(
                title = stringResource(R.string.runs_detail_error_title),
                body = faultText(phase.fault),
                retry = UiAction(stringResource(R.string.runs_retry), actions.onRefresh),
                modifier = Modifier.testTag(RunsTags.DETAIL_ERROR)
            )

            is FeaturePhase.Stale -> Banner(
                tone = BannerTone.SyncError,
                message = stringResource(R.string.runs_stale, formatInstant(phase.since)),
                action = UiAction(stringResource(R.string.runs_retry), actions.onRefresh),
                modifier = Modifier.testTag(RunsTags.DETAIL_STALE)
            )

            else -> Unit
        }
        snapshot.summary?.let { SummaryCard(it, snapshot, actions) }
    }
}

@Composable
private fun SummaryCard(summary: SessionSummary, snapshot: RunDetailSnapshot, actions: RunDetailActions) {
    AppCard(modifier = Modifier.testTag(RunsTags.SUMMARY)) {
        Column(verticalArrangement = Arrangement.spacedBy(AppTheme.spacing.x2)) {
            FlowRow(
                horizontalArrangement = Arrangement.spacedBy(AppTheme.spacing.x2),
                verticalArrangement = Arrangement.spacedBy(AppTheme.spacing.x2)
            ) {
                StatusChip(
                    status = summary.state.status(),
                    label = stringResource(summary.state.label()),
                    modifier = Modifier.testTag(RunsTags.RUN_STATE)
                )
            }
            Text(
                text = stringResource(R.string.runs_detail_mode, stringResource(summary.mode.label())),
                style = MaterialTheme.typography.bodyMedium,
                color = MaterialTheme.colorScheme.onSurfaceVariant
            )
            Text(
                text = stringResource(R.string.runs_detail_started, formatInstant(summary.createdAt)),
                style = MaterialTheme.typography.bodyMedium,
                color = MaterialTheme.colorScheme.onSurfaceVariant
            )
            snapshot.controlFault?.let {
                Banner(
                    tone = BannerTone.SyncError,
                    message = stringResource(R.string.runs_control_refused, faultText(it)),
                    modifier = Modifier.testTag(RunsTags.CONTROL_FAULT)
                )
            }
            if (!summary.state.ended()) {
                AppButton(
                    text = stringResource(if (snapshot.cancelling) R.string.runs_cancelling else R.string.runs_cancel),
                    onClick = actions.onCancel,
                    variant = ButtonVariant.Secondary,
                    options = ButtonOptions(loading = snapshot.cancelling, leadingIcon = AppIcons.Stop),
                    modifier = Modifier.fillMaxWidth().testTag(RunsTags.CANCEL)
                )
            } else if (summary.state == SessionState.CANCELLED) {
                Notice(
                    tone = NoticeTone.Info,
                    title = stringResource(R.string.runs_cancelled_title),
                    body = stringResource(R.string.runs_cancelled_body),
                    modifier = Modifier.testTag(RunsTags.CANCELLED)
                )
            }
        }
    }
    if (summary.state == SessionState.AWAITING_APPROVAL || summary.pendingApprovals > 0u) {
        AwaitingApproval(summary, actions.onApprovals)
    }
}

@Composable
private fun AwaitingApproval(summary: SessionSummary, onApprovals: () -> Unit) {
    Column(
        modifier = Modifier.testTag(RunsTags.AWAITING_APPROVAL),
        verticalArrangement = Arrangement.spacedBy(AppTheme.spacing.x3)
    ) {
        Notice(
            tone = NoticeTone.Info,
            title = stringResource(R.string.runs_awaiting_title),
            body = summary.pendingApprovals.toInt().let { count ->
                if (count > 0) {
                    pluralStringResource(R.plurals.runs_awaiting_body, count, count)
                } else {
                    stringResource(R.string.runs_awaiting_body_one)
                }
            },
            icon = AppIcons.Approval
        )
        AppButton(
            text = stringResource(R.string.runs_open_approvals),
            onClick = onApprovals,
            modifier = Modifier.fillMaxWidth().testTag(RunsTags.OPEN_APPROVALS)
        )
    }
}

@Composable
private fun SteerComposer(onSteer: (String) -> Unit) {
    var text by rememberSaveable { mutableStateOf("") }
    Row(
        modifier = Modifier
            .widthIn(max = AppTheme.spacing.contentMaxWidth)
            .fillMaxWidth()
            .padding(horizontal = AppTheme.spacing.x4, vertical = AppTheme.spacing.x2),
        horizontalArrangement = Arrangement.spacedBy(AppTheme.spacing.x2),
        verticalAlignment = Alignment.CenterVertically
    ) {
        AppTextField(
            value = text,
            onValueChange = { text = it },
            label = stringResource(R.string.runs_steer_label),
            modifier = Modifier.weight(1f),
            options = FieldOptions(
                placeholder = stringResource(R.string.runs_steer_placeholder),
                inputModifier = Modifier.testTag(RunsTags.STEER_FIELD)
            )
        )
        AppIconButton(
            icon = AppIcons.Send,
            contentDescription = stringResource(R.string.runs_steer_send),
            onClick = {
                if (text.isNotBlank()) {
                    onSteer(text)
                    text = ""
                }
            },
            modifier = Modifier.testTag(RunsTags.STEER_SEND)
        )
    }
}

internal fun SessionState.ended(): Boolean =
    this == SessionState.COMPLETED || this == SessionState.FAILED || this == SessionState.CANCELLED

private const val SKELETON_ROWS = 4
