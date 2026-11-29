package io.systemprompt.mobile.feature.chat

import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.ColumnScope
import androidx.compose.foundation.layout.PaddingValues
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.Spacer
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
import io.systemprompt.mobile.design.AppButton
import io.systemprompt.mobile.design.AppIcons
import io.systemprompt.mobile.design.AppTheme
import io.systemprompt.mobile.design.AppTopBar
import io.systemprompt.mobile.design.ButtonOptions
import io.systemprompt.mobile.design.ButtonVariant
import io.systemprompt.mobile.design.EmptyState
import io.systemprompt.mobile.design.ErrorState
import io.systemprompt.mobile.design.IconAction
import io.systemprompt.mobile.design.LoadingSkeleton
import io.systemprompt.mobile.design.Notice
import io.systemprompt.mobile.design.NoticeTone
import io.systemprompt.mobile.design.RunStatus
import io.systemprompt.mobile.design.StatusChip
import io.systemprompt.mobile.design.UiAction
import uniffi.systemprompt_mobile.ConversationSnapshot
import uniffi.systemprompt_mobile.FeaturePhase
import uniffi.systemprompt_mobile.StreamPhase

/**
 * chat.conversation and chat.composer: one conversation as the library reports it. The reply's state under the top
 * bar, with stop and retry; the transcript in the order things happened (what this phone sent, the streamed messages
 * with each still arriving marked, the tool activity, and each held call at the tool it holds, linked to its
 * approval); then the composer, kept clear of the keyboard. Opening, a failed open, loading, empty and a
 * conversation the library stopped are drawn too.
 */
@Composable
fun ChatConversationScreen(
    screen: ConversationScreen,
    chrome: ConversationChrome,
    composer: ComposerActions,
    reply: ReplyActions,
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
                body = openFailureText(screen.failure),
                retry = UiAction(stringResource(R.string.chat_try_again), chrome.onReopen),
                modifier = Modifier
                    .padding(AppTheme.spacing.x4)
                    .testTag(ChatTags.CONVERSATION_ERROR)
            )

            is ConversationScreen.Open -> OpenConversation(screen.snapshot, composer, reply)
        }
    }
}

@Composable
private fun ColumnScope.OpenConversation(
    snapshot: ConversationSnapshot,
    composer: ComposerActions,
    reply: ReplyActions
) {
    ReplyLine(snapshot, reply)
    Transcript(
        snapshot = snapshot,
        onOpenApproval = reply.onOpenApproval.takeIf { reply.canOpenApproval },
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

/**
 * The reply's state under the top bar: the stream's line, with Stop while it streams (Stopping once asked,
 * Stopped once it took), Try again once it ended failed, and why the last stop or retry did nothing.
 */
@Composable
private fun ReplyLine(snapshot: ConversationSnapshot, reply: ReplyActions) {
    val status = snapshot.stream.status()
    val fault = snapshot.controlFault
    if (status == null && !snapshot.stopped && fault == null) return
    Column(
        modifier = Modifier
            .fillMaxWidth()
            .padding(horizontal = AppTheme.spacing.x4, vertical = AppTheme.spacing.x2),
        verticalArrangement = Arrangement.spacedBy(AppTheme.spacing.x2)
    ) {
        if (snapshot.stopped) {
            Column(
                modifier = Modifier.fillMaxWidth().testTag(ChatTags.STOPPED),
                verticalArrangement = Arrangement.spacedBy(AppTheme.spacing.x1)
            ) {
                StatusChip(status = RunStatus.Denied, label = stringResource(R.string.chat_stopped))
                ReplySentence(stringResource(R.string.chat_stopped_body))
            }
        } else if (status != null) {
            StreamLine(status, snapshot, reply)
        }
        fault?.let {
            Notice(
                tone = NoticeTone.Critical,
                title = stringResource(R.string.chat_control_fault_title),
                body = faultText(it),
                modifier = Modifier.testTag(ChatTags.CONTROL_FAULT)
            )
        }
    }
}

/**
 * The stream's chip and its one action (Stop, Try again) on one line, and why it failed on its own full-width line
 * beneath, so the sentence is not squeezed between the two at a large text size.
 */
@Composable
private fun StreamLine(status: StreamStatus, snapshot: ConversationSnapshot, reply: ReplyActions) {
    val phase = snapshot.stream
    Column(
        modifier = Modifier.fillMaxWidth().testTag(ChatTags.stream(status.name)),
        verticalArrangement = Arrangement.spacedBy(AppTheme.spacing.x1)
    ) {
        Row(
            modifier = Modifier.fillMaxWidth(),
            horizontalArrangement = Arrangement.spacedBy(AppTheme.spacing.x2),
            verticalAlignment = Alignment.CenterVertically
        ) {
            StatusChip(status = status.status, label = streamLabel(status, phase))
            Spacer(modifier = Modifier.weight(1f))
            StreamAction(phase, snapshot, reply)
        }
        if (phase is StreamPhase.Failed) ReplySentence(faultText(phase.fault))
    }
}

@Composable
private fun ReplySentence(text: String) {
    Text(
        text = text,
        style = MaterialTheme.typography.bodySmall,
        color = MaterialTheme.colorScheme.onSurfaceVariant,
        modifier = Modifier.fillMaxWidth()
    )
}

@Composable
private fun StreamAction(phase: StreamPhase, snapshot: ConversationSnapshot, reply: ReplyActions) {
    when {
        phase is StreamPhase.Failed -> AppButton(
            text = stringResource(R.string.chat_try_again),
            onClick = reply.onRetry,
            variant = ButtonVariant.Secondary,
            options = ButtonOptions(leadingIcon = AppIcons.Refresh),
            modifier = Modifier.testTag(ChatTags.RETRY_STREAM)
        )

        phase.streaming() -> AppButton(
            text = stringResource(if (snapshot.stopping) R.string.chat_stopping else R.string.chat_stop),
            onClick = reply.onStop,
            variant = ButtonVariant.Secondary,
            options = ButtonOptions(loading = snapshot.stopping, leadingIcon = AppIcons.Stop),
            modifier = Modifier.testTag(if (snapshot.stopping) ChatTags.STOPPING else ChatTags.STOP)
        )
    }
}

@Composable
private fun streamLabel(status: StreamStatus, phase: StreamPhase): String = if (phase is StreamPhase.Reconnecting) {
    stringResource(status.label, phase.attempt.toInt())
} else {
    stringResource(status.label)
}

@Composable
private fun Transcript(snapshot: ConversationSnapshot, onOpenApproval: ((String) -> Unit)?, modifier: Modifier) {
    val list = rememberLazyListState()
    val count = snapshot.transcript.size + snapshot.held.size
    val growing = snapshot.messages.lastOrNull()?.text?.length ?: 0
    // Why: the newest of the conversation is at the bottom. The latest reply is brought to the top of the list (or
    // the newest item, once something was sent after it), so a reply taller than the screen at a large text size
    // shows its start, with its tool calls below; the list stops at its end, so a short one sits at the bottom.
    val phaseRow = snapshot.phase == FeaturePhase.Loading || snapshot.phase is FeaturePhase.Error || count == 0
    val leading = if (phaseRow) 1 else 0
    val target = followedKey(snapshot)?.let { key -> transcriptOrder(snapshot).indexOf(key) }?.takeIf { it >= 0 }
    LaunchedEffect(count, growing, target) {
        target?.let { list.animateScrollToItem(it + leading) }
    }
    LazyColumn(
        state = list,
        modifier = modifier.testTag(ChatTags.TRANSCRIPT),
        contentPadding = PaddingValues(horizontal = AppTheme.spacing.x4, vertical = AppTheme.spacing.x3),
        verticalArrangement = Arrangement.spacedBy(AppTheme.spacing.x3)
    ) {
        phaseItems(snapshot, empty = count == 0)
        transcriptItems(snapshot, onOpenApproval)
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
