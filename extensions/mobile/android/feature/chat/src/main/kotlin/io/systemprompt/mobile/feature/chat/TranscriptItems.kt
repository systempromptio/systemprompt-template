package io.systemprompt.mobile.feature.chat

import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.lazy.LazyListScope
import androidx.compose.foundation.lazy.itemsIndexed
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.drawBehind
import androidx.compose.ui.geometry.Offset
import androidx.compose.ui.platform.testTag
import androidx.compose.ui.res.pluralStringResource
import androidx.compose.ui.res.stringResource
import androidx.compose.ui.semantics.heading
import androidx.compose.ui.semantics.semantics
import androidx.compose.ui.text.font.FontFamily
import androidx.compose.ui.text.style.TextOverflow
import io.systemprompt.mobile.design.AppCard
import io.systemprompt.mobile.design.AppIcons
import io.systemprompt.mobile.design.AppTheme
import io.systemprompt.mobile.design.BubbleSide
import io.systemprompt.mobile.design.IconTile
import io.systemprompt.mobile.design.MessageBubble
import io.systemprompt.mobile.design.SectionHeader
import io.systemprompt.mobile.design.StatusChip
import uniffi.systemprompt_mobile.ConversationSnapshot
import uniffi.systemprompt_mobile.MessageRole
import uniffi.systemprompt_mobile.SentMessage
import uniffi.systemprompt_mobile.ToolActivity

// Why: the keys are positions; the library only appends to each list, so a position names the same entry for as
// long as the conversation is drawn, and two entries can never share a key.

/** The streamed messages, in the library's order; one still arriving says so. */
internal fun LazyListScope.messageItems(snapshot: ConversationSnapshot) {
    itemsIndexed(snapshot.messages, key = { index, _ -> TranscriptKeys.message(index) }) { _, message ->
        MessageBubble(
            text = message.text.ifEmpty { stringResource(R.string.chat_message_starting) },
            side = if (message.role == MessageRole.USER) BubbleSide.Mine else BubbleSide.Theirs,
            label = message.role.label()?.let { stringResource(it) } ?: snapshot.agent,
            footer = if (message.complete) null else stringResource(R.string.chat_message_arriving),
            modifier = Modifier.testTag(ChatTags.message(message.messageId))
        )
    }
}

/**
 * The tool calls the agent made, each with its redacted arguments and where it is. They follow the reply they
 * belong to, on a rail that joins them to it (the library keeps them apart from the messages; the app does not
 * reorder them).
 */
internal fun LazyListScope.toolItems(tools: List<ToolActivity>) {
    if (tools.isEmpty()) return
    item(key = "tools") {
        Text(
            text = stringResource(R.string.chat_tools_section),
            style = MaterialTheme.typography.labelLarge,
            color = MaterialTheme.colorScheme.onSurfaceVariant,
            modifier = Modifier
                .attachedToReply()
                .semantics { heading() }
                .testTag(ChatTags.TOOLS)
        )
    }
    itemsIndexed(tools, key = { index, _ -> TranscriptKeys.tool(index) }) { _, tool ->
        Box(modifier = Modifier.attachedToReply()) { ToolCard(tool) }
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

/** What this phone sent, as it was sent, with when and what went with it. */
internal fun LazyListScope.sentItems(sent: List<SentMessage>) {
    if (sent.isEmpty()) return
    item(key = "sent") {
        SectionHeader(
            title = stringResource(R.string.chat_sent_section),
            modifier = Modifier.testTag(ChatTags.SENT)
        )
    }
    itemsIndexed(sent, key = { index, _ -> TranscriptKeys.sent(index) }) { index, message ->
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
}

@Composable
private fun ToolCard(tool: ToolActivity) {
    val state = tool.state()
    AppCard(modifier = Modifier.testTag(ChatTags.tool(tool.toolCallId))) {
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
