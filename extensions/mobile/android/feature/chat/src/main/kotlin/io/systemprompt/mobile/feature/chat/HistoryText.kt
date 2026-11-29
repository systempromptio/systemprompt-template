package io.systemprompt.mobile.feature.chat

import androidx.annotation.StringRes
import io.systemprompt.mobile.design.RunStatus
import uniffi.systemprompt_mobile.ConversationStatus

/** Where a past conversation's session is, as its chip. */
internal fun ConversationStatus.status(): RunStatus = when (this) {
    ConversationStatus.RUNNING -> RunStatus.Running
    ConversationStatus.AWAITING_APPROVAL, ConversationStatus.IDLE, ConversationStatus.OFFLINE -> RunStatus.Waiting
    ConversationStatus.COMPLETED -> RunStatus.Succeeded
    ConversationStatus.FAILED -> RunStatus.Failed
    ConversationStatus.CANCELLED -> RunStatus.Denied
}

@StringRes
internal fun ConversationStatus.label(): Int = when (this) {
    ConversationStatus.RUNNING -> R.string.chat_status_running
    ConversationStatus.AWAITING_APPROVAL -> R.string.chat_status_awaiting_approval
    ConversationStatus.IDLE -> R.string.chat_status_idle
    ConversationStatus.OFFLINE -> R.string.chat_status_offline
    ConversationStatus.COMPLETED -> R.string.chat_status_completed
    ConversationStatus.FAILED -> R.string.chat_status_failed
    ConversationStatus.CANCELLED -> R.string.chat_status_cancelled
}
