package io.systemprompt.mobile.feature.chat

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
import androidx.compose.ui.res.pluralStringResource
import androidx.compose.ui.res.stringResource
import io.systemprompt.mobile.design.AppButton
import io.systemprompt.mobile.design.AppCard
import io.systemprompt.mobile.design.AppIconButton
import io.systemprompt.mobile.design.AppIcons
import io.systemprompt.mobile.design.AppTheme
import io.systemprompt.mobile.design.AppTopBar
import io.systemprompt.mobile.design.Banner
import io.systemprompt.mobile.design.BannerTone
import io.systemprompt.mobile.design.ButtonOptions
import io.systemprompt.mobile.design.ButtonVariant
import io.systemprompt.mobile.design.EmptyState
import io.systemprompt.mobile.design.ErrorState
import io.systemprompt.mobile.design.IconAction
import io.systemprompt.mobile.design.ListRow
import io.systemprompt.mobile.design.LoadingSkeleton
import io.systemprompt.mobile.design.RowDetails
import io.systemprompt.mobile.design.StatusChip
import io.systemprompt.mobile.design.UiAction
import uniffi.systemprompt_mobile.ChatHistorySnapshot
import uniffi.systemprompt_mobile.FeaturePhase
import uniffi.systemprompt_mobile.PastConversation

/** What the history can ask: reopen a conversation by its context id, refresh, the next page, back. */
data class HistoryActions(
    val onOpen: (String) -> Unit,
    val onRefresh: () -> Unit,
    val onNextPage: () -> Unit,
    val onBack: (() -> Unit)?
)

/**
 * The caller's past conversations, newest first as the library pages them, each reopening by its context id:
 * loading, empty, the list with more pages to load, a failed load with a retry, and a stale list with why.
 */
@Composable
fun ChatHistoryScreen(state: ChatHistorySnapshot, actions: HistoryActions, modifier: Modifier = Modifier) {
    Column(modifier = modifier.fillMaxSize().testTag(ChatTags.HISTORY)) {
        AppTopBar(
            title = stringResource(R.string.chat_history_title),
            navigation = actions.onBack?.let { IconAction(AppIcons.Back, stringResource(R.string.chat_back), it) }
        ) {
            AppIconButton(
                icon = AppIcons.Refresh,
                contentDescription = stringResource(R.string.chat_refresh),
                onClick = actions.onRefresh,
                modifier = Modifier.testTag(ChatTags.HISTORY_REFRESH)
            )
        }
        Column(
            modifier = Modifier
                .verticalScroll(rememberScrollState())
                .widthIn(max = AppTheme.spacing.contentMaxWidth)
                .fillMaxWidth()
                .align(Alignment.CenterHorizontally)
                .padding(horizontal = AppTheme.spacing.x4, vertical = AppTheme.spacing.x3),
            verticalArrangement = Arrangement.spacedBy(AppTheme.spacing.x4)
        ) {
            HistoryBody(state, actions)
        }
    }
}

@Composable
private fun HistoryBody(state: ChatHistorySnapshot, actions: HistoryActions) {
    when (val phase = state.phase) {
        FeaturePhase.Loading -> LoadingSkeleton(modifier = Modifier.testTag(ChatTags.HISTORY_LOADING))

        FeaturePhase.Empty -> EmptyState(
            icon = AppIcons.Chat,
            title = stringResource(R.string.chat_history_empty_title),
            body = stringResource(R.string.chat_history_empty_body),
            action = UiAction(stringResource(R.string.chat_refresh), actions.onRefresh),
            modifier = Modifier.testTag(ChatTags.HISTORY_EMPTY)
        )

        is FeaturePhase.Error -> ErrorState(
            title = stringResource(R.string.chat_history_error_title),
            body = faultText(phase.fault),
            retry = UiAction(stringResource(R.string.chat_try_again), actions.onRefresh),
            modifier = Modifier.testTag(ChatTags.HISTORY_ERROR)
        )

        FeaturePhase.Content, FeaturePhase.Waiting, is FeaturePhase.Stale -> {
            if (phase is FeaturePhase.Stale) {
                Banner(
                    tone = BannerTone.SyncError,
                    message = stringResource(R.string.chat_history_stale, formatInstant(phase.since), faultText(phase.fault)),
                    action = UiAction(stringResource(R.string.chat_try_again), actions.onRefresh),
                    modifier = Modifier.testTag(ChatTags.HISTORY_STALE)
                )
            }
            Conversations(state.conversations, actions.onOpen)
            if (phase == FeaturePhase.Waiting) LoadingSkeleton(rows = 1)
            if (state.hasMore) {
                AppButton(
                    text = stringResource(R.string.chat_history_more),
                    onClick = actions.onNextPage,
                    variant = ButtonVariant.Secondary,
                    options = ButtonOptions(loading = phase == FeaturePhase.Waiting),
                    modifier = Modifier.fillMaxWidth().testTag(ChatTags.HISTORY_MORE)
                )
            }
        }
    }
}

@Composable
private fun Conversations(conversations: List<PastConversation>, onOpen: (String) -> Unit) {
    AppCard(
        contentPadding = PaddingValues(vertical = AppTheme.spacing.x1),
        modifier = Modifier.testTag(ChatTags.HISTORY_LIST)
    ) {
        conversations.forEachIndexed { index, past ->
            if (index > 0) HorizontalDivider(color = MaterialTheme.colorScheme.outlineVariant)
            Column(modifier = Modifier.padding(horizontal = AppTheme.spacing.x4)) {
                ListRow(
                    title = past.title,
                    details = RowDetails(
                        supporting = stringResource(R.string.chat_history_row, past.agent, formatInstant(past.updatedAt)),
                        secondarySupporting = past.pendingApprovals.takeIf { it > 0u }?.let {
                            pluralStringResource(R.plurals.chat_history_pending, it.toInt(), it.toInt())
                        },
                        chevron = true
                    ),
                    onClick = { onOpen(past.contextId) },
                    modifier = Modifier.testTag(ChatTags.pastConversation(past.contextId))
                )
                StatusChip(
                    status = past.status.status(),
                    label = stringResource(past.status.label()),
                    modifier = Modifier.padding(bottom = AppTheme.spacing.x3)
                )
            }
        }
    }
}
