package io.systemprompt.mobile.feature.chat

import androidx.annotation.StringRes
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.Spacer
import androidx.compose.foundation.layout.WindowInsets
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.ime
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.widthIn
import androidx.compose.foundation.text.KeyboardOptions
import androidx.compose.material3.HorizontalDivider
import androidx.compose.material3.LinearProgressIndicator
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.Surface
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableIntStateOf
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.setValue
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.layout.boundsInWindow
import androidx.compose.ui.layout.onGloballyPositioned
import androidx.compose.ui.platform.LocalDensity
import androidx.compose.ui.platform.LocalView
import androidx.compose.ui.platform.testTag
import androidx.compose.ui.res.stringResource
import androidx.compose.ui.text.input.KeyboardCapitalization
import androidx.compose.ui.text.style.TextOverflow
import io.systemprompt.mobile.design.AppButton
import io.systemprompt.mobile.design.AppIconButton
import io.systemprompt.mobile.design.AppIcons
import io.systemprompt.mobile.design.AppTextField
import io.systemprompt.mobile.design.AppTheme
import io.systemprompt.mobile.design.ButtonOptions
import io.systemprompt.mobile.design.ButtonVariant
import io.systemprompt.mobile.design.FieldOptions
import io.systemprompt.mobile.design.IconTile
import io.systemprompt.mobile.design.Notice
import io.systemprompt.mobile.design.NoticeTone
import io.systemprompt.mobile.design.RunStatus
import io.systemprompt.mobile.design.StatusChip
import kotlin.math.roundToInt
import uniffi.systemprompt_mobile.AttachmentProgress
import uniffi.systemprompt_mobile.ChatSendFault
import uniffi.systemprompt_mobile.ComposerAttachment
import uniffi.systemprompt_mobile.ConversationSnapshot

/**
 * chat.composer: why the last send sent nothing (with a retry when the instance refused it), the attachments with
 * where each is, dictation while it listens, the text, and the attach, dictate and send actions.
 */
@Composable
internal fun Composer(snapshot: ConversationSnapshot, actions: ComposerActions) {
    Surface(
        modifier = Modifier.fillMaxWidth().testTag(ChatTags.COMPOSER),
        color = MaterialTheme.colorScheme.surfaceContainerLow
    ) {
        Column {
            HorizontalDivider(thickness = AppTheme.sizes.hairline, color = MaterialTheme.colorScheme.outlineVariant)
            Column(
                modifier = Modifier
                    .widthIn(max = AppTheme.spacing.contentMaxWidth)
                    .fillMaxWidth()
                    .align(Alignment.CenterHorizontally)
                    .padding(horizontal = AppTheme.spacing.x4, vertical = AppTheme.spacing.x3),
                verticalArrangement = Arrangement.spacedBy(AppTheme.spacing.x2)
            ) {
                snapshot.sendFault?.let { SendFault(it, actions.onSend) }
                snapshot.composer.attachments.forEachIndexed { index, attachment ->
                    AttachmentRow(index, attachment, actions.onDetach)
                }
                DictationLine(actions.dictation)
                ComposerField(snapshot, actions.onEdit)
                ComposerButtons(snapshot.sending, actions)
            }
        }
    }
}

@Composable
private fun SendFault(fault: ChatSendFault, onSend: () -> Unit) {
    Column(
        modifier = Modifier.testTag(ChatTags.SEND_FAULT),
        verticalArrangement = Arrangement.spacedBy(AppTheme.spacing.x2)
    ) {
        val refused = fault as? ChatSendFault.Refused
        Notice(
            tone = if (refused == null) NoticeTone.Info else NoticeTone.Critical,
            title = stringResource(R.string.chat_send_refused_title),
            body = refused?.let { faultText(it.fault) } ?: fault.message()?.let { stringResource(it) }.orEmpty()
        )
        if (refused != null) {
            AppButton(
                text = stringResource(R.string.chat_try_again),
                onClick = onSend,
                variant = ButtonVariant.Secondary,
                options = ButtonOptions(leadingIcon = AppIcons.Refresh),
                modifier = Modifier.fillMaxWidth().testTag(ChatTags.RETRY)
            )
        }
    }
}

@Composable
private fun AttachmentRow(index: Int, attachment: ComposerAttachment, onDetach: (Int) -> Unit) {
    val spec = attachment.spec
    Row(
        modifier = Modifier.fillMaxWidth().testTag(ChatTags.attachment(index)),
        horizontalArrangement = Arrangement.spacedBy(AppTheme.spacing.x3),
        verticalAlignment = Alignment.CenterVertically
    ) {
        IconTile(icon = if (spec.mime.startsWith(IMAGE_TYPES)) AppIcons.Photo else AppIcons.Document)
        Column(modifier = Modifier.weight(1f), verticalArrangement = Arrangement.spacedBy(AppTheme.spacing.x1)) {
            Text(
                text = spec.name,
                style = MaterialTheme.typography.titleSmall,
                maxLines = 2,
                overflow = TextOverflow.Ellipsis
            )
            val progress = attachment.progress
            Text(
                text = when (progress) {
                    AttachmentProgress.Opening, is AttachmentProgress.Uploaded -> stringResource(
                        R.string.chat_attachment_line,
                        sizeText(spec.size),
                        progressText(progress)
                    )

                    else -> progressText(progress)
                },
                style = MaterialTheme.typography.bodySmall,
                color = if (progress.blocks()) {
                    MaterialTheme.colorScheme.error
                } else {
                    MaterialTheme.colorScheme.onSurfaceVariant
                },
                modifier = Modifier.testTag(ChatTags.attachmentState(index, progress.tagName()))
            )
            progress.fraction()?.let { sent ->
                LinearProgressIndicator(
                    progress = { sent },
                    modifier = Modifier.fillMaxWidth(),
                    color = MaterialTheme.colorScheme.primary,
                    trackColor = MaterialTheme.colorScheme.surfaceContainerHighest
                )
            }
        }
        AppIconButton(
            icon = AppIcons.Close,
            contentDescription = stringResource(R.string.chat_detach, spec.name),
            onClick = { onDetach(index) },
            modifier = Modifier.testTag(ChatTags.detach(index))
        )
    }
}

@Composable
private fun DictationLine(dictation: DictationUi) {
    when (val state = dictation.state) {
        DictationState.Idle -> Unit

        is DictationState.Listening -> Row(
            modifier = Modifier.fillMaxWidth().testTag(ChatTags.DICTATING),
            horizontalArrangement = Arrangement.spacedBy(AppTheme.spacing.x3),
            verticalAlignment = Alignment.CenterVertically
        ) {
            StatusChip(status = RunStatus.Running, label = stringResource(R.string.chat_dictating))
            Text(
                text = state.heard.ifEmpty { stringResource(R.string.chat_dictating_hint) },
                style = MaterialTheme.typography.bodyMedium,
                color = MaterialTheme.colorScheme.onSurfaceVariant,
                modifier = Modifier.weight(1f)
            )
            AppButton(
                text = stringResource(R.string.chat_stop_dictating),
                onClick = dictation.onStop,
                variant = ButtonVariant.Text,
                modifier = Modifier.testTag(ChatTags.STOP_DICTATING)
            )
        }

        is DictationState.Stopped -> Text(
            text = stringResource(state.reason.message()),
            style = MaterialTheme.typography.bodyMedium,
            color = MaterialTheme.colorScheme.onSurfaceVariant,
            modifier = Modifier.testTag(ChatTags.DICTATION_STOPPED)
        )
    }
}

@Composable
private fun ComposerField(snapshot: ConversationSnapshot, onEdit: (String) -> Unit) {
    val reported = snapshot.composer.text
    val tracker = remember { ComposerText(reported) }
    var text by remember { mutableStateOf(tracker.current) }
    LaunchedEffect(reported) { tracker.reported(reported)?.let { text = it } }
    AppTextField(
        value = text,
        onValueChange = { next ->
            tracker.typed(next)?.let {
                text = it
                onEdit(it)
            }
        },
        label = stringResource(R.string.chat_composer_label),
        options = FieldOptions(
            placeholder = stringResource(R.string.chat_composer_placeholder, snapshot.agent),
            maxLines = COMPOSER_LINES,
            labelVisible = false,
            keyboardOptions = KeyboardOptions(capitalization = KeyboardCapitalization.Sentences),
            inputModifier = Modifier.testTag(ChatTags.INPUT)
        )
    )
    if (snapshot.composer.dictated) {
        Text(
            text = stringResource(R.string.chat_dictated),
            style = MaterialTheme.typography.bodySmall,
            color = MaterialTheme.colorScheme.onSurfaceVariant,
            modifier = Modifier.testTag(ChatTags.DICTATED)
        )
    }
}

@Composable
private fun ComposerButtons(sending: Boolean, actions: ComposerActions) {
    Row(modifier = Modifier.fillMaxWidth(), verticalAlignment = Alignment.CenterVertically) {
        AppIconButton(
            icon = AppIcons.Attach,
            contentDescription = stringResource(R.string.chat_attach_file),
            onClick = actions.pickers.pickFile,
            modifier = Modifier.testTag(ChatTags.ATTACH_FILE)
        )
        AppIconButton(
            icon = AppIcons.Photo,
            contentDescription = stringResource(R.string.chat_attach_photo),
            onClick = actions.pickers.pickPhoto,
            modifier = Modifier.testTag(ChatTags.ATTACH_PHOTO)
        )
        AppIconButton(
            icon = AppIcons.Camera,
            contentDescription = stringResource(R.string.chat_attach_camera),
            onClick = actions.pickers.takePhoto,
            modifier = Modifier.testTag(ChatTags.ATTACH_CAMERA)
        )
        AppIconButton(
            icon = AppIcons.Microphone,
            contentDescription = stringResource(R.string.chat_dictate),
            onClick = actions.dictation.onStart,
            modifier = Modifier.testTag(ChatTags.DICTATE)
        )
        Spacer(modifier = Modifier.weight(1f))
        AppButton(
            text = stringResource(R.string.chat_send),
            onClick = actions.onSend,
            options = ButtonOptions(loading = sending, leadingIcon = AppIcons.Send),
            modifier = Modifier.testTag(ChatTags.SEND)
        )
    }
}

/**
 * Keeps [content] above the keyboard. The shell draws the bottom bar below this destination and the keyboard
 * covers both, so the content is lifted by the part of the keyboard that rises above its own bottom edge.
 */
@Composable
internal fun KeyboardClearance(content: @Composable () -> Unit) {
    val density = LocalDensity.current
    val window = LocalView.current.rootView
    val keyboard = WindowInsets.ime.getBottom(density)
    var below by remember { mutableIntStateOf(0) }
    val lift = with(density) { (keyboard - below).coerceAtLeast(0).toDp() }
    Box(
        modifier = Modifier
            .onGloballyPositioned { below = (window.height - it.boundsInWindow().bottom).roundToInt() }
            .padding(bottom = lift)
    ) {
        content()
    }
}

@StringRes
private fun DictationStop.message(): Int = when (this) {
    DictationStop.NothingHeard -> R.string.chat_dictation_nothing
    DictationStop.NotAvailable -> R.string.chat_dictation_unavailable
    DictationStop.NoPermission -> R.string.chat_dictation_permission
}

private const val COMPOSER_LINES = 5
private const val IMAGE_TYPES = "image/"
