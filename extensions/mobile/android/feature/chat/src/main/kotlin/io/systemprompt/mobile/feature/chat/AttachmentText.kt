package io.systemprompt.mobile.feature.chat

import android.text.format.Formatter
import androidx.compose.runtime.Composable
import androidx.compose.ui.platform.LocalContext
import androidx.compose.ui.res.stringResource
import uniffi.systemprompt_mobile.AttachmentProgress

/** Where an attachment is, as the line under its name. */
@Composable
internal fun progressText(progress: AttachmentProgress): String = when (progress) {
    AttachmentProgress.Opening -> stringResource(R.string.chat_attachment_opening)

    is AttachmentProgress.Uploading -> stringResource(
        R.string.chat_attachment_uploading,
        sizeText(progress.sentBytes),
        sizeText(progress.totalBytes)
    )

    is AttachmentProgress.Uploaded -> stringResource(R.string.chat_attachment_uploaded)

    is AttachmentProgress.Refused -> stringResource(R.string.chat_attachment_refused, limitText(progress.limit))

    is AttachmentProgress.Failed -> stringResource(R.string.chat_attachment_failed, faultText(progress.fault))
}

internal fun AttachmentProgress.tagName(): String = when (this) {
    AttachmentProgress.Opening -> "opening"
    is AttachmentProgress.Uploading -> "uploading"
    is AttachmentProgress.Uploaded -> "uploaded"
    is AttachmentProgress.Refused -> "refused"
    is AttachmentProgress.Failed -> "failed"
}

/** A refused or failed attachment blocks the send until it is removed. */
internal fun AttachmentProgress.blocks(): Boolean =
    this is AttachmentProgress.Refused || this is AttachmentProgress.Failed

/** The share of an upload sent, from 0 to 1, or null when nothing is uploading. */
internal fun AttachmentProgress.fraction(): Float? = (this as? AttachmentProgress.Uploading)?.let {
    if (it.totalBytes == 0uL) 1f else (it.sentBytes.toDouble() / it.totalBytes.toDouble()).toFloat().coerceIn(0f, 1f)
}

@Composable
internal fun sizeText(bytes: ULong): String = Formatter.formatShortFileSize(LocalContext.current, bytes.toLong())
