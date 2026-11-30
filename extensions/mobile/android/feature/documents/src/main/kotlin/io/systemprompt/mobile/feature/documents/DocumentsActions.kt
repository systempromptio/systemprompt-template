package io.systemprompt.mobile.feature.documents

import uniffi.systemprompt_mobile.DriveComment

/** What documents.list can ask: open a document, search by name (null clears it), refresh, go back, read on. */
data class ListActions(
    val onOpen: (String) -> Unit,
    val onSearch: (String?) -> Unit,
    val onRefresh: () -> Unit,
    val onBack: (() -> Unit)?,
    val onNextPage: () -> Unit
)

/** What documents.document can ask: refresh, go to the list, go back. */
data class DocumentActions(val onRefresh: () -> Unit, val onOpenAll: () -> Unit, val onBack: (() -> Unit)?)

/** What the comment composer can ask: edit the draft, reply to a comment, stop replying, send. */
data class ComposerActions(
    val onEdit: (String) -> Unit,
    val onReply: (DriveComment) -> Unit,
    val onCancelReply: () -> Unit,
    val onSend: () -> Unit
)

/** The comment being written, and the comment it answers, if any. */
data class CommentDraft(val body: String = "", val replyTo: DriveComment? = null)
