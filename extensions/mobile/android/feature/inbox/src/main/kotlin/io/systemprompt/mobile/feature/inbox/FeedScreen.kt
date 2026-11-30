package io.systemprompt.mobile.feature.inbox

import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.FlowRow
import androidx.compose.foundation.layout.PaddingValues
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.widthIn
import androidx.compose.foundation.rememberScrollState
import androidx.compose.foundation.verticalScroll
import androidx.compose.material3.HorizontalDivider
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.platform.testTag
import androidx.compose.ui.res.stringResource
import androidx.compose.ui.semantics.heading
import androidx.compose.ui.semantics.semantics
import io.systemprompt.mobile.design.AppButton
import io.systemprompt.mobile.design.AppCard
import io.systemprompt.mobile.design.AppIconButton
import io.systemprompt.mobile.design.AppIcons
import io.systemprompt.mobile.design.AppTheme
import io.systemprompt.mobile.design.AppTopBar
import io.systemprompt.mobile.design.Banner
import io.systemprompt.mobile.design.BannerTone
import io.systemprompt.mobile.design.ButtonVariant
import io.systemprompt.mobile.design.EmptyState
import io.systemprompt.mobile.design.ErrorState
import io.systemprompt.mobile.design.IconAction
import io.systemprompt.mobile.design.LoadingSkeleton
import io.systemprompt.mobile.design.Notice
import io.systemprompt.mobile.design.NoticeTone
import io.systemprompt.mobile.design.PullToRefresh
import io.systemprompt.mobile.design.UiAction
import uniffi.systemprompt_mobile.FeaturePhase
import uniffi.systemprompt_mobile.InboxSnapshot

/**
 * inbox.feed: the notifications for this person newest first, in the order the library gives them, unread and
 * read; every phase of the feed (loading, empty, stale with its time and cause, error with a retry); the push
 * part (the permission, then the device's token); pull to refresh, older pages and marking all read.
 */
@Composable
fun InboxFeedScreen(state: InboxSnapshot, ui: FeedUi, actions: FeedActions, modifier: Modifier = Modifier) {
    Column(modifier = modifier.fillMaxSize().testTag(InboxTags.FEED)) {
        AppTopBar(
            title = stringResource(R.string.inbox_title),
            navigation = actions.onBack?.let { IconAction(AppIcons.Back, stringResource(R.string.inbox_back), it) }
        ) {
            AppIconButton(
                icon = AppIcons.Refresh,
                contentDescription = stringResource(R.string.inbox_refresh),
                onClick = actions.onRefresh,
                modifier = Modifier.testTag(InboxTags.REFRESH)
            )
        }
        PullToRefresh(refreshing = ui.refreshing, onRefresh = actions.onRefresh, modifier = Modifier.weight(1f)) {
            Column(
                modifier = Modifier
                    .fillMaxSize()
                    .verticalScroll(rememberScrollState())
                    .widthIn(max = AppTheme.spacing.contentMaxWidth)
                    .align(Alignment.TopCenter)
                    .padding(horizontal = AppTheme.spacing.x4, vertical = AppTheme.spacing.x3),
                verticalArrangement = Arrangement.spacedBy(AppTheme.spacing.x4)
            ) {
                FeedBody(state, ui, actions)
            }
        }
    }
}

@Composable
private fun FeedBody(state: InboxSnapshot, ui: FeedUi, actions: FeedActions) {
    when (val phase = state.phase) {
        FeaturePhase.Loading -> LoadingSkeleton(rows = SKELETON_ROWS, modifier = Modifier.testTag(InboxTags.LOADING))

        is FeaturePhase.Error -> ErrorState(
            title = stringResource(R.string.inbox_error_title),
            body = faultText(phase.fault),
            retry = UiAction(stringResource(R.string.inbox_retry), actions.onRefresh),
            modifier = Modifier.testTag(InboxTags.ERROR)
        )

        FeaturePhase.Empty -> {
            PushPart(ui.push, actions.push)
            EmptyState(
                icon = AppIcons.Inbox,
                title = stringResource(R.string.inbox_empty_title),
                body = stringResource(R.string.inbox_empty_body),
                action = UiAction(stringResource(R.string.inbox_refresh), actions.onRefresh),
                modifier = Modifier.testTag(InboxTags.EMPTY)
            )
        }

        FeaturePhase.Content, FeaturePhase.Waiting, is FeaturePhase.Stale -> {
            if (phase is FeaturePhase.Stale) StaleBanner(phase, actions.onRefresh)
            state.actionFault?.let {
                Notice(
                    tone = NoticeTone.Critical,
                    title = stringResource(R.string.inbox_action_failed_title),
                    body = faultText(it.fault),
                    modifier = Modifier.testTag(InboxTags.ACTION_FAULT)
                )
            }
            PushPart(ui.push, actions.push)
            FeedList(state, actions)
        }
    }
}

@Composable
private fun StaleBanner(stale: FeaturePhase.Stale, onRefresh: () -> Unit) {
    Banner(
        tone = if (stale.fault.isOffline()) BannerTone.Offline else BannerTone.SyncError,
        message = stringResource(R.string.inbox_stale, formatMinute(stale.since), staleCause(stale.fault)),
        action = UiAction(stringResource(R.string.inbox_refresh), onRefresh),
        modifier = Modifier
            .fillMaxWidth()
            .testTag(InboxTags.STALE)
    )
}

@Composable
private fun FeedList(state: InboxSnapshot, actions: FeedActions) {
    Column(
        modifier = Modifier.testTag(InboxTags.CONTENT),
        verticalArrangement = Arrangement.spacedBy(AppTheme.spacing.x2)
    ) {
        UnreadHeader(state, actions.onMarkAllRead)
        AppCard(contentPadding = PaddingValues(vertical = AppTheme.spacing.x1)) {
            state.notifications.forEachIndexed { index, notification ->
                if (index > 0) HorizontalDivider(color = MaterialTheme.colorScheme.outlineVariant)
                NotificationItem(notificationRow(notification), actions.onOpen)
            }
        }
        if (state.hasNextPage) {
            AppButton(
                text = stringResource(R.string.inbox_next_page),
                onClick = actions.onNextPage,
                variant = ButtonVariant.Secondary,
                modifier = Modifier
                    .fillMaxWidth()
                    .testTag(InboxTags.NEXT_PAGE)
            )
        }
    }
}

/** The count of what is unread and the one action on it; "all read" when nothing is. */
@Composable
private fun UnreadHeader(state: InboxSnapshot, onMarkAllRead: () -> Unit) {
    // Why: the count and its action share a line while they fit and wrap at a large text size.
    FlowRow(
        modifier = Modifier.fillMaxWidth(),
        horizontalArrangement = Arrangement.spacedBy(AppTheme.spacing.x3, Alignment.Start),
        verticalArrangement = Arrangement.Center
    ) {
        if (state.unread > 0) {
            Text(
                text = unreadText(state.unread, state.unreadCapped),
                style = MaterialTheme.typography.titleMedium,
                modifier = Modifier
                    .padding(vertical = AppTheme.spacing.x3)
                    .semantics { heading() }
                    .testTag(InboxTags.UNREAD_COUNT)
            )
            AppButton(
                text = stringResource(R.string.inbox_mark_all_read),
                onClick = onMarkAllRead,
                variant = ButtonVariant.Text,
                modifier = Modifier.testTag(InboxTags.MARK_ALL_READ)
            )
        } else {
            Text(
                text = stringResource(R.string.inbox_all_read),
                style = MaterialTheme.typography.titleMedium,
                modifier = Modifier
                    .padding(vertical = AppTheme.spacing.x3)
                    .semantics { heading() }
                    .testTag(InboxTags.ALL_READ)
            )
        }
    }
}

private const val SKELETON_ROWS = 5
