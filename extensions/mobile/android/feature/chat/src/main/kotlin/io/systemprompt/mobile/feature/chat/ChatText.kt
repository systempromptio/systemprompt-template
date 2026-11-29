package io.systemprompt.mobile.feature.chat

import android.text.format.Formatter
import androidx.annotation.StringRes
import androidx.compose.runtime.Composable
import androidx.compose.ui.platform.LocalContext
import androidx.compose.ui.res.stringResource
import io.systemprompt.mobile.design.RunStatus
import java.time.Instant
import java.time.ZoneId
import java.time.format.DateTimeFormatter
import java.time.format.FormatStyle
import uniffi.systemprompt_mobile.AttachmentProgress
import uniffi.systemprompt_mobile.ChatSendFault
import uniffi.systemprompt_mobile.FeatureFault
import uniffi.systemprompt_mobile.Limit
import uniffi.systemprompt_mobile.MessageRole
import uniffi.systemprompt_mobile.StreamPhase
import uniffi.systemprompt_mobile.ToolActivity
import uniffi.systemprompt_mobile.TransportFailure

/** The message a fault is drawn as. */
@Composable
internal fun faultText(fault: FeatureFault): String = when (fault) {
    FeatureFault.CredentialRefused -> stringResource(R.string.chat_fault_credential)

    is FeatureFault.Forbidden -> stringResource(R.string.chat_fault_forbidden)

    is FeatureFault.NotFound -> stringResource(R.string.chat_fault_not_found)

    is FeatureFault.Limit -> limitText(fault.limit)

    FeatureFault.BelowMinimumVersion -> stringResource(R.string.chat_fault_below_minimum)

    is FeatureFault.Network -> if (fault.failure is TransportFailure.Certificate) {
        stringResource(R.string.chat_fault_certificate)
    } else {
        stringResource(R.string.chat_fault_network)
    }

    is FeatureFault.Protocol -> fault.status?.let {
        stringResource(R.string.chat_fault_protocol_status, it.toString())
    } ?: stringResource(R.string.chat_fault_protocol)
}

/** The limit an attachment broke, as one sentence. */
@Composable
internal fun limitText(limit: Limit): String = when (limit) {
    Limit.AttachmentsDisabled -> stringResource(R.string.chat_limit_disabled)
    is Limit.Attachment -> stringResource(R.string.chat_limit_attachment, limit.mime, sizeText(limit.size))
    is Limit.Instance -> stringResource(R.string.chat_limit_instance, limit.status.toString())
}

/** Where an attachment is, as the line under its name. */
@Composable
internal fun progressText(progress: AttachmentProgress): String = when (progress) {
    AttachmentProgress.Opening -> stringResource(R.string.chat_attachment_opening)
    is AttachmentProgress.Opened -> stringResource(R.string.chat_attachment_opened)
    is AttachmentProgress.Refused -> limitText(progress.limit)
    is AttachmentProgress.Failed -> stringResource(R.string.chat_attachment_failed, faultText(progress.fault))
}

@Composable
internal fun sizeText(bytes: ULong): String = Formatter.formatShortFileSize(LocalContext.current, bytes.toLong())

/** How the stream's state line is drawn: its colour, its words and the name its tag carries. */
internal data class StreamStatus(val status: RunStatus, @param:StringRes val label: Int, val name: String)

/** The stream's state line, or null while nothing is followed yet. */
internal fun StreamPhase.status(): StreamStatus? = when (this) {
    StreamPhase.Idle -> null
    StreamPhase.Connecting -> StreamStatus(RunStatus.Waiting, R.string.chat_stream_connecting, "connecting")
    StreamPhase.Live -> StreamStatus(RunStatus.Running, R.string.chat_stream_live, "live")
    StreamPhase.Paused -> StreamStatus(RunStatus.Waiting, R.string.chat_stream_paused, "paused")
    StreamPhase.Finished -> StreamStatus(RunStatus.Succeeded, R.string.chat_stream_finished, "finished")
    is StreamPhase.Failed -> StreamStatus(RunStatus.Failed, R.string.chat_stream_failed, "failed")
}

/** Where one tool call is, as the library reports it: arguments still arriving, waiting for its result, done. */
internal enum class ToolState(val status: RunStatus, @param:StringRes val label: Int, val tagName: String) {
    Running(RunStatus.Running, R.string.chat_tool_running, "running"),
    Waiting(RunStatus.Waiting, R.string.chat_tool_waiting, "waiting"),
    Done(RunStatus.Succeeded, R.string.chat_tool_done, "done")
}

internal fun ToolActivity.state(): ToolState = when {
    hasResult -> ToolState.Done
    finished -> ToolState.Waiting
    else -> ToolState.Running
}

/** Who wrote a message, as its label; null for the agent, whose name is the label. */
@StringRes
internal fun MessageRole.label(): Int? = when (this) {
    MessageRole.USER -> R.string.chat_role_you
    MessageRole.ASSISTANT -> null
    MessageRole.SYSTEM -> R.string.chat_role_system
    MessageRole.TOOL -> R.string.chat_role_tool
}

/** Why a send sent nothing, as one sentence; null for an instance's refusal, drawn with its fault and a retry. */
@StringRes
internal fun ChatSendFault.message(): Int? = when (this) {
    ChatSendFault.Empty -> R.string.chat_send_empty
    ChatSendFault.AttachmentsOpening -> R.string.chat_send_attachments_opening
    ChatSendFault.AttachmentsAfterStart -> R.string.chat_send_attachments_after_start
    is ChatSendFault.Refused -> null
}

@StringRes
internal fun OpenFailure.message(): Int = when (this) {
    OpenFailure.NotFound -> R.string.chat_open_not_found
    OpenFailure.Offline -> R.string.chat_open_offline
    OpenFailure.Refused -> R.string.chat_open_refused
}

internal fun formatTime(instant: Instant): String =
    DateTimeFormatter.ofLocalizedTime(FormatStyle.SHORT).withZone(ZoneId.systemDefault()).format(instant)

internal fun formatInstant(instant: Instant): String =
    DateTimeFormatter.ofLocalizedDateTime(FormatStyle.MEDIUM, FormatStyle.SHORT)
        .withZone(ZoneId.systemDefault())
        .format(instant)
