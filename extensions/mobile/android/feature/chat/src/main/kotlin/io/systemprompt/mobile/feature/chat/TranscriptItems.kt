package io.systemprompt.mobile.feature.chat

import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.lazy.LazyListScope
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.drawBehind
import androidx.compose.ui.geometry.Offset
import androidx.compose.ui.platform.testTag
import androidx.compose.ui.res.pluralStringResource
import androidx.compose.ui.res.stringResource
import androidx.compose.ui.text.font.FontFamily
import androidx.compose.ui.text.style.TextOverflow
import io.systemprompt.mobile.design.AppButton
import io.systemprompt.mobile.design.AppCard
import io.systemprompt.mobile.design.AppIcons
import io.systemprompt.mobile.design.AppTheme
import io.systemprompt.mobile.design.BubbleSide
import io.systemprompt.mobile.design.ButtonVariant
import io.systemprompt.mobile.design.IconTile
import io.systemprompt.mobile.design.MessageBubble
import io.systemprompt.mobile.design.RunStatus
import io.systemprompt.mobile.design.StatusChip
import java.time.Instant
import uniffi.systemprompt_mobile.ChatMessage
import uniffi.systemprompt_mobile.ConversationSnapshot
import uniffi.systemprompt_mobile.HeldCall
import uniffi.systemprompt_mobile.MessageRole
import uniffi.systemprompt_mobile.SentMessage
import uniffi.systemprompt_mobile.ToolActivity
import uniffi.systemprompt_mobile.TranscriptItem

// Why: the keys name an entry of the library's lists by its position; the library only appends to each list, so a
// position names the same entry for as long as the conversation is drawn, and two entries can never share a key.

/**
 * The conversation in the order the library reports it: what this phone sent, the streamed messages (one still
 * arriving says so) and the tool calls, as one list. A held call is drawn right after the latest call of the tool
 * it holds (the library names the tool, not the call), or at the end when no such call is drawn yet; it opens its
 * approval by its call id.
 */
internal fun LazyListScope.transcriptItems(snapshot: ConversationSnapshot, onOpenApproval: ((String) -> Unit)?) {
    val placed = heldPlacement(snapshot)
    snapshot.transcript.forEachIndexed { position, entry ->
        when (entry) {
            is TranscriptItem.Sent -> snapshot.sent.getOrNull(entry.index.toInt())?.let { message ->
                item(key = TranscriptKeys.sent(entry.index.toInt())) { SentBubble(entry.index.toInt(), message) }
            }

            is TranscriptItem.Message -> snapshot.messages.getOrNull(entry.index.toInt())?.let { message ->
                item(key = TranscriptKeys.message(entry.index.toInt())) { ReplyBubble(snapshot.agent, message) }
            }

            is TranscriptItem.Tool -> snapshot.tools.getOrNull(entry.index.toInt())?.let { tool ->
                item(key = TranscriptKeys.tool(entry.index.toInt())) { ToolCard(tool) }
            }
        }
        placed[position]?.forEach { held -> heldItem(held, onOpenApproval) }
    }
    placed[UNPLACED]?.forEach { held -> heldItem(held, onOpenApproval) }
}

/** The keys of the transcript's items in the order [transcriptItems] draws them. */
internal fun transcriptOrder(snapshot: ConversationSnapshot): List<String> {
    val placed = heldPlacement(snapshot)
    val keys = mutableListOf<String>()
    snapshot.transcript.forEachIndexed { position, entry ->
        keys += when (entry) {
            is TranscriptItem.Sent -> TranscriptKeys.sent(entry.index.toInt())
            is TranscriptItem.Message -> TranscriptKeys.message(entry.index.toInt())
            is TranscriptItem.Tool -> TranscriptKeys.tool(entry.index.toInt())
        }
        placed[position]?.forEach { keys += TranscriptKeys.held(it.callId) }
    }
    placed[UNPLACED]?.forEach { keys += TranscriptKeys.held(it.callId) }
    return keys
}

/**
 * The item the transcript keeps in view: the latest reply, from its start, while nothing was sent after it (the
 * tool calls it made follow it below), else the newest item.
 */
internal fun followedKey(snapshot: ConversationSnapshot): String? {
    val lastMessage = snapshot.transcript.indexOfLast { it is TranscriptItem.Message }
    val lastSent = snapshot.transcript.indexOfLast { it is TranscriptItem.Sent }
    val order = transcriptOrder(snapshot)
    return if (lastMessage > lastSent) {
        TranscriptKeys.message((snapshot.transcript[lastMessage] as TranscriptItem.Message).index.toInt())
    } else {
        order.lastOrNull()
    }
}

/** For each transcript position, the held calls drawn after it; [UNPLACED] holds those with no call drawn yet. */
internal fun heldPlacement(snapshot: ConversationSnapshot): Map<Int, List<HeldCall>> = snapshot.held.groupBy { held ->
    snapshot.transcript.indexOfLast { entry ->
        entry is TranscriptItem.Tool && snapshot.tools.getOrNull(entry.index.toInt())?.name == held.tool
    }.takeIf { it >= 0 } ?: UNPLACED
}

internal const val UNPLACED = -1

private fun LazyListScope.heldItem(held: HeldCall, onOpenApproval: ((String) -> Unit)?) {
    item(key = TranscriptKeys.held(held.callId)) { HeldRow(held, onOpenApproval) }
}

@Composable
private fun ReplyBubble(agent: String, message: ChatMessage) {
    MessageBubble(
        text = message.text.ifEmpty { stringResource(R.string.chat_message_starting) },
        side = if (message.role == MessageRole.USER) BubbleSide.Mine else BubbleSide.Theirs,
        label = message.role.label()?.let { stringResource(it) } ?: agent,
        footer = if (message.complete) null else stringResource(R.string.chat_message_arriving),
        modifier = Modifier.testTag(ChatTags.message(message.messageId))
    )
}

/** What this phone sent, as it was sent, with when and what went with it. */
@Composable
private fun SentBubble(index: Int, message: SentMessage) {
    val time = formatTime(message.at)
    MessageBubble(
        text = message.text.ifBlank { message.attachments.joinToString { it.name } },
        side = BubbleSide.Mine,
        label = stringResource(R.string.chat_role_you),
        footer = if (message.attachments.isEmpty()) {
            stringResource(R.string.chat_sent_at, time)
        } else {
            pluralStringResource(
                R.plurals.chat_sent_with_attachments,
                message.attachments.size,
                time,
                message.attachments.size
            )
        },
        modifier = Modifier.testTag(ChatTags.sent(index))
    )
}

/** A call the agent made that waits for a person's decision: what it is, until when, and a link to decide it. */
@Composable
private fun HeldRow(held: HeldCall, onOpenApproval: ((String) -> Unit)?) {
    AppCard(modifier = Modifier.attachedToReply().testTag(HeldTags.row(held.callId))) {
        Column(verticalArrangement = Arrangement.spacedBy(AppTheme.spacing.x2)) {
            Row(
                horizontalArrangement = Arrangement.spacedBy(AppTheme.spacing.x3),
                verticalAlignment = Alignment.CenterVertically
            ) {
                IconTile(icon = AppIcons.Approval)
                Column(
                    modifier = Modifier.weight(1f),
                    verticalArrangement = Arrangement.spacedBy(AppTheme.spacing.x1)
                ) {
                    Text(
                        text = stringResource(R.string.chat_held_title, held.tool),
                        style = MaterialTheme.typography.titleSmall
                    )
                    StatusChip(status = RunStatus.Waiting, label = stringResource(R.string.chat_held_waiting))
                }
            }
            if (held.summary.isNotBlank()) {
                Text(
                    text = held.summary,
                    style = MaterialTheme.typography.bodySmall,
                    color = MaterialTheme.colorScheme.onSurfaceVariant,
                    maxLines = HELD_SUMMARY_LINES,
                    overflow = TextOverflow.Ellipsis
                )
            }
            Text(
                text = stringResource(heldExpiryLine(held.expiresAt, Instant.now()), formatInstant(held.expiresAt)),
                style = MaterialTheme.typography.bodySmall,
                color = MaterialTheme.colorScheme.onSurfaceVariant
            )
            onOpenApproval?.let { open ->
                AppButton(
                    text = stringResource(R.string.chat_held_open),
                    onClick = { open(held.callId) },
                    variant = ButtonVariant.Secondary,
                    modifier = Modifier.fillMaxWidth().testTag(HeldTags.open(held.callId))
                )
            }
        }
    }
}

/** Indents a tool item under the reply and draws the rail that joins it, across the gap, to the item above. */
@Composable
private fun Modifier.attachedToReply(): Modifier {
    val rail = MaterialTheme.colorScheme.outlineVariant
    val gap = AppTheme.spacing.x3
    val inset = AppTheme.spacing.x4
    val stroke = AppTheme.sizes.focusStroke
    return this
        .fillMaxWidth()
        .padding(start = inset)
        .drawBehind {
            drawLine(
                color = rail,
                start = Offset(0f, -gap.toPx()),
                end = Offset(0f, size.height),
                strokeWidth = stroke.toPx()
            )
        }
        .padding(start = inset)
}

@Composable
private fun ToolCard(tool: ToolActivity) {
    val state = tool.state()
    AppCard(modifier = Modifier.attachedToReply().testTag(ChatTags.tool(tool.toolCallId))) {
        Row(horizontalArrangement = Arrangement.spacedBy(AppTheme.spacing.x3)) {
            IconTile(icon = AppIcons.Tool)
            Column(modifier = Modifier.weight(1f), verticalArrangement = Arrangement.spacedBy(AppTheme.spacing.x1)) {
                Text(text = tool.name, style = MaterialTheme.typography.titleMedium)
                if (tool.arguments.isNotBlank()) {
                    Text(
                        text = tool.arguments,
                        style = MaterialTheme.typography.bodySmall.copy(fontFamily = FontFamily.Monospace),
                        color = MaterialTheme.colorScheme.onSurfaceVariant,
                        maxLines = TOOL_ARGUMENT_LINES,
                        overflow = TextOverflow.Ellipsis
                    )
                }
                StatusChip(
                    status = state.status,
                    label = stringResource(state.label),
                    modifier = Modifier.testTag(ChatTags.toolState(tool.toolCallId, state.tagName))
                )
            }
        }
    }
}

private const val TOOL_ARGUMENT_LINES = 4
private const val HELD_SUMMARY_LINES = 3
