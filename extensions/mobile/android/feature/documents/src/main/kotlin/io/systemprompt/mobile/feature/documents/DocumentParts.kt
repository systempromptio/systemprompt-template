package io.systemprompt.mobile.feature.documents

import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.padding
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.platform.testTag
import androidx.compose.ui.res.stringResource
import androidx.compose.ui.semantics.LiveRegionMode
import androidx.compose.ui.semantics.heading
import androidx.compose.ui.semantics.liveRegion
import androidx.compose.ui.semantics.semantics
import io.systemprompt.mobile.design.AgentAvatar
import io.systemprompt.mobile.design.AppButton
import io.systemprompt.mobile.design.AppCard
import io.systemprompt.mobile.design.AppIcons
import io.systemprompt.mobile.design.AppTextField
import io.systemprompt.mobile.design.AppTheme
import io.systemprompt.mobile.design.Banner
import io.systemprompt.mobile.design.BannerTone
import io.systemprompt.mobile.design.ButtonOptions
import io.systemprompt.mobile.design.ButtonVariant
import io.systemprompt.mobile.design.FieldOptions
import io.systemprompt.mobile.design.LabelledValue
import io.systemprompt.mobile.design.Notice
import io.systemprompt.mobile.design.NoticeTone
import io.systemprompt.mobile.design.RunStatus
import io.systemprompt.mobile.design.StatusChip
import io.systemprompt.mobile.design.UiAction
import uniffi.systemprompt_mobile.DriveComment
import uniffi.systemprompt_mobile.DriveDetail
import uniffi.systemprompt_mobile.DrivePerson
import uniffi.systemprompt_mobile.FeatureFault

/** The document's facts as the Drive serves them: name, format, where it is, the access held, its last change. */
@Composable
internal fun DocumentFacts(detail: DriveDetail, people: List<DrivePerson>) {
    val document = detail.document
    AppCard(modifier = Modifier.testTag(DocumentsTags.FACTS)) {
        Column(verticalArrangement = Arrangement.spacedBy(AppTheme.spacing.x3)) {
            Text(
                text = document.name,
                style = MaterialTheme.typography.titleLarge,
                modifier = Modifier.semantics { heading() }
            )
            LabelledValue(
                label = stringResource(R.string.documents_fact_format),
                value = stringResource(R.string.documents_fact_format_value, document.format, document.mimeType)
            )
            detail.folderPath?.let {
                LabelledValue(label = stringResource(R.string.documents_fact_folder), value = it)
            }
            LabelledValue(label = stringResource(R.string.documents_fact_access), value = detail.myAccess)
            LabelledValue(
                label = stringResource(R.string.documents_fact_owner),
                value = nameOf(people, document.ownerUserId),
                monospace = nameOf(people, document.ownerUserId) == document.ownerUserId
            )
            LabelledValue(
                label = stringResource(R.string.documents_fact_updated),
                value = servedTime(document.updatedAt)
            )
            document.sizeBytes?.let {
                LabelledValue(label = stringResource(R.string.documents_fact_size), value = sizeText(it))
            }
            LabelledValue(
                label = stringResource(R.string.documents_fact_changed_by),
                value = stringResource(
                    R.string.documents_fact_changed_by_value,
                    nameOf(people, detail.head.authorUserId),
                    detail.head.actorKind
                )
            )
            detail.head.message?.takeIf { it.isNotBlank() }?.let {
                LabelledValue(label = stringResource(R.string.documents_fact_change_note), value = it)
            }
        }
    }
}

/** The library carries a document's facts and comments, not its text: said, not hidden. */
@Composable
internal fun TextNotShown() {
    Notice(
        tone = NoticeTone.Info,
        title = stringResource(R.string.documents_text_not_shown_title),
        body = stringResource(R.string.documents_text_not_shown_body),
        modifier = Modifier.testTag(DocumentsTags.TEXT_NOT_SHOWN)
    )
}

/** One comment of the thread, in the library's order: who, when, what it answers or points at, and reply. */
@Composable
internal fun CommentRow(
    comment: DriveComment,
    parent: DriveComment?,
    people: List<DrivePerson>,
    onReply: (DriveComment) -> Unit
) {
    Column(
        modifier = Modifier
            .fillMaxWidth()
            .padding(vertical = AppTheme.spacing.x3)
            .testTag(DocumentsTags.comment(comment.id)),
        verticalArrangement = Arrangement.spacedBy(AppTheme.spacing.x2)
    ) {
        Row(
            horizontalArrangement = Arrangement.spacedBy(AppTheme.spacing.x3),
            verticalAlignment = Alignment.CenterVertically
        ) {
            val author = nameOf(people, comment.authorUserId)
            AgentAvatar(name = author)
            Column(modifier = Modifier.weight(1f)) {
                Text(text = author, style = MaterialTheme.typography.titleSmall)
                Text(
                    text = servedTime(comment.createdAt),
                    style = MaterialTheme.typography.bodySmall,
                    color = MaterialTheme.colorScheme.onSurfaceVariant
                )
            }
        }
        CommentContext(comment, parent, people)
        Text(text = comment.body, style = MaterialTheme.typography.bodyLarge)
        if (comment.resolvedAt != null) {
            StatusChip(status = RunStatus.Succeeded, label = stringResource(R.string.documents_comment_resolved))
        }
        AppButton(
            text = stringResource(R.string.documents_comment_reply),
            onClick = { onReply(comment) },
            variant = ButtonVariant.Text,
            modifier = Modifier.testTag(DocumentsTags.reply(comment.id))
        )
    }
}

@Composable
private fun CommentContext(comment: DriveComment, parent: DriveComment?, people: List<DrivePerson>) {
    val style = MaterialTheme.typography.bodySmall
    val colour = MaterialTheme.colorScheme.onSurfaceVariant
    if (comment.parentId != null) {
        Text(
            text = parent?.let { stringResource(R.string.documents_comment_reply_to, nameOf(people, it.authorUserId)) }
                ?: stringResource(R.string.documents_comment_reply_to_unknown),
            style = style,
            color = colour
        )
    }
    comment.anchor?.let { anchor ->
        Text(
            text = stringResource(R.string.documents_comment_anchor, anchor.find ?: anchor.node),
            style = style,
            color = colour
        )
    }
}

/**
 * Where a comment is written: what it answers, the field, and send. While one is in flight the library sends no
 * other, so the field and send wait; a refused comment is said with its fault, and the draft is kept.
 */
@Composable
internal fun Composer(draft: CommentDraft, screen: DocumentScreen.Shown, actions: ComposerActions) {
    val commenting = screen.commenting
    val fault = screen.commentFault
    AppCard(modifier = Modifier.testTag(DocumentsTags.COMPOSER)) {
        Column(verticalArrangement = Arrangement.spacedBy(AppTheme.spacing.x3)) {
            Text(
                text = stringResource(R.string.documents_composer_title),
                style = MaterialTheme.typography.titleMedium,
                modifier = Modifier.semantics { heading() }
            )
            draft.replyTo?.let { ReplyingTo(it, nameOf(screen.people, it.authorUserId), actions.onCancelReply) }
            fault?.let {
                Notice(
                    tone = NoticeTone.Critical,
                    title = stringResource(R.string.documents_comment_fault_title),
                    body = faultText(it),
                    modifier = Modifier.testTag(DocumentsTags.COMMENT_FAULT)
                )
            }
            AppTextField(
                value = draft.body,
                onValueChange = actions.onEdit,
                label = stringResource(R.string.documents_composer_label),
                options = FieldOptions(
                    placeholder = stringResource(R.string.documents_composer_placeholder),
                    enabled = !commenting,
                    maxLines = COMPOSER_LINES,
                    inputModifier = Modifier.testTag(DocumentsTags.COMMENT_FIELD)
                )
            )
            if (commenting) {
                Text(
                    text = stringResource(R.string.documents_commenting),
                    style = MaterialTheme.typography.bodySmall,
                    color = MaterialTheme.colorScheme.onSurfaceVariant,
                    modifier = Modifier
                        .semantics { liveRegion = LiveRegionMode.Polite }
                        .testTag(DocumentsTags.COMMENTING)
                )
            }
            AppButton(
                text = stringResource(
                    if (draft.replyTo == null) R.string.documents_send else R.string.documents_send_reply
                ),
                onClick = actions.onSend,
                options = ButtonOptions(
                    enabled = draft.body.isNotBlank(),
                    loading = commenting,
                    leadingIcon = AppIcons.Send
                ),
                modifier = Modifier.fillMaxWidth().testTag(DocumentsTags.SEND)
            )
        }
    }
}

@Composable
private fun ReplyingTo(comment: DriveComment, author: String, onCancel: () -> Unit) {
    Column(
        modifier = Modifier.testTag(DocumentsTags.REPLYING),
        verticalArrangement = Arrangement.spacedBy(AppTheme.spacing.x1)
    ) {
        Text(
            text = stringResource(R.string.documents_replying_to, author, comment.body),
            style = MaterialTheme.typography.bodyMedium,
            color = MaterialTheme.colorScheme.onSurfaceVariant
        )
        AppButton(
            text = stringResource(R.string.documents_cancel_reply),
            onClick = onCancel,
            variant = ButtonVariant.Text,
            modifier = Modifier.testTag(DocumentsTags.CANCEL_REPLY)
        )
    }
}

/** The last refresh failed with [stale]'s fault: what is shown is what was current at its time. */
@Composable
internal fun StaleBanner(stale: Stale, onRefresh: () -> Unit) {
    Banner(
        tone = if (stale.fault.isOffline()) BannerTone.Offline else BannerTone.SyncError,
        message = stringResource(R.string.documents_stale, formatInstant(stale.since), staleCause(stale.fault)),
        action = UiAction(stringResource(R.string.documents_refresh), onRefresh),
        modifier = Modifier
            .fillMaxWidth()
            .testTag(DocumentsTags.STALE)
    )
}

private const val COMPOSER_LINES = 6
