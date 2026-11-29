package io.systemprompt.mobile.feature.chat

import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.ColumnScope
import androidx.compose.foundation.layout.PaddingValues
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.widthIn
import androidx.compose.foundation.lazy.LazyColumn
import androidx.compose.foundation.lazy.LazyListScope
import androidx.compose.foundation.lazy.rememberLazyListState
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.platform.testTag
import androidx.compose.ui.res.stringResource
import io.systemprompt.mobile.design.AppIcons
import io.systemprompt.mobile.design.AppTheme
import io.systemprompt.mobile.design.AppTopBar
import io.systemprompt.mobile.design.EmptyState
import io.systemprompt.mobile.design.ErrorState
import io.systemprompt.mobile.design.IconAction
import io.systemprompt.mobile.design.LoadingSkeleton
import io.systemprompt.mobile.design.Notice
import io.systemprompt.mobile.design.NoticeTone
import io.systemprompt.mobile.design.StatusChip
import io.systemprompt.mobile.design.UiAction
import uniffi.systemprompt_mobile.ConversationSnapshot
import uniffi.systemprompt_mobile.FeaturePhase
import uniffi.systemprompt_mobile.StreamPhase

/**
 * chat.conversation and chat.composer: one conversation as the library reports it. The stream's state under the
 * top bar; the streamed messages in the library's order with each still arriving marked, the tool activity, and
 * what this phone sent; then the composer, kept clear of the keyboard. Opening, a failed open, loading, empty and a
 * conversation the library stopped are drawn too.
 */
@Composable
fun ChatConversationScreen(
    screen: ConversationScreen,
    chrome: ConversationChrome,
    composer: ComposerActions,
    modifier: Modifier = Modifier
) {
    Column(modifier = modifier.fillMaxSize().testTag(ChatTags.CONVERSATION)) {
        val snapshot = (screen as? ConversationScreen.Open)?.snapshot
        AppTopBar(
            title = snapshot?.agent ?: chrome.title ?: stringResource(R.string.chat_conversation_title),
            navigation = chrome.onBack?.let { IconAction(AppIcons.Back, stringResource(R.string.chat_back), it) }
        )
        when (screen) {
            ConversationScreen.Opening -> LoadingSkeleton(
                rows = 3,
                modifier = Modifier
                    .padding(AppTheme.spacing.x4)
                    .testTag(ChatTags.CONVERSATION_LOADING)
            )

            is ConversationScreen.Unavailable -> ErrorState(
                title = stringResource(R.string.chat_open_error_title),
                body = stringResource(screen.failure.message()),
                retry = UiAction(stringResource(R.string.chat_try_again), chrome.onReopen),
                modifier = Modifier
                    .padding(AppTheme.spacing.x4)
                    .testTag(ChatTags.CONVERSATION_ERROR)
            )

            is ConversationScreen.Open -> OpenConversation(screen.snapshot, composer)
        }
    }
}

@Composable
private fun ColumnScope.OpenConversation(snapshot: ConversationSnapshot, composer: ComposerActions) {
    snapshot.stream.status()?.let { StreamLine(it, snapshot.stream) }
    Transcript(
        snapshot = snapshot,
        modifier = Modifier
            .weight(1f)
            .widthIn(max = AppTheme.spacing.contentMaxWidth)
            .fillMaxWidth()
            .align(Alignment.CenterHorizontally)
    )
    KeyboardClearance {
        Composer(snapshot, composer)
    }
}

@Composable
private fun StreamLine(status: StreamStatus, phase: StreamPhase) {
    Row(
        modifier = Modifier
            .fillMaxWidth()
            .padding(horizontal = AppTheme.spacing.x4, vertical = AppTheme.spacing.x2)
            .testTag(ChatTags.stream(status.name)),
        horizontalArrangement = Arrangement.spacedBy(AppTheme.spacing.x2),
        verticalAlignment = Alignment.CenterVertically
    ) {
        StatusChip(status = status.status, label = stringResource(status.label))
        if (phase is StreamPhase.Failed) {
            Text(
                text = faultText(phase.fault),
                style = MaterialTheme.typography.bodySmall,
                color = MaterialTheme.colorScheme.onSurfaceVariant,
                modifier = Modifier.weight(1f)
            )
        }
    }
}

@Composable
private fun Transcript(snapshot: ConversationSnapshot, modifier: Modifier) {
    val list = rememberLazyListState()
    val count = snapshot.messages.size + snapshot.tools.size + snapshot.sent.size
    val growing = snapshot.messages.lastOrNull()?.text?.length ?: 0
    // Why: the newest of the conversation is at the bottom; a new message, tool or a longer reply brings it into view.
    LaunchedEffect(count, growing) {
        val last = list.layoutInfo.totalItemsCount - 1
        if (last > 0) list.animateScrollToItem(last)
    }
    LazyColumn(
        state = list,
        modifier = modifier.testTag(ChatTags.TRANSCRIPT),
        contentPadding = PaddingValues(horizontal = AppTheme.spacing.x4, vertical = AppTheme.spacing.x3),
        verticalArrangement = Arrangement.spacedBy(AppTheme.spacing.x3)
    ) {
        phaseItems(snapshot, empty = count == 0)
        messageItems(snapshot)
        toolItems(snapshot.tools)
        sentItems(snapshot.sent)
    }
}

private fun LazyListScope.phaseItems(snapshot: ConversationSnapshot, empty: Boolean) {
    when (val phase = snapshot.phase) {
        FeaturePhase.Loading -> item(key = "loading") {
            LoadingSkeleton(rows = 3, modifier = Modifier.testTag(ChatTags.CONVERSATION_LOADING))
        }

        is FeaturePhase.Error -> item(key = "fault") {
            Notice(
                tone = NoticeTone.Critical,
                title = stringResource(R.string.chat_conversation_fault_title),
                body = faultText(phase.fault),
                modifier = Modifier.testTag(ChatTags.CONVERSATION_FAULT)
            )
        }

        else -> if (empty) {
            item(key = "empty") {
                EmptyState(
                    icon = AppIcons.Chat,
                    title = stringResource(R.string.chat_conversation_empty_title, snapshot.agent),
                    body = stringResource(R.string.chat_conversation_empty_body),
                    modifier = Modifier.testTag(ChatTags.CONVERSATION_EMPTY)
                )
            }
        }
    }
}
