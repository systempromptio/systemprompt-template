package io.systemprompt.mobile.feature.chat

/** What chat.agents can ask: open a conversation with an agent, refresh, go back. */
data class AgentsActions(val onOpen: (String) -> Unit, val onRefresh: () -> Unit, val onBack: (() -> Unit)?)

/**
 * What a conversation is drawn around: the [title] to show before the library has named the agent (the route's
 * agent, or none for a conversation reopened by its id), a retry of an open that failed, and back.
 */
data class ConversationChrome(val title: String?, val onReopen: () -> Unit, val onBack: (() -> Unit)?)

/**
 * What chat.composer can ask: the person's edit of the text, removing the attachment at an index, and send (also
 * the retry of a send that was refused, since the composer keeps what was not sent). [dictation] and [pickers] are
 * the platform's: the recogniser that fills the composer, and the camera, photo and file pickers.
 */
data class ComposerActions(
    val onEdit: (String) -> Unit,
    val onDetach: (Int) -> Unit,
    val onSend: () -> Unit,
    val dictation: DictationUi,
    val pickers: AttachmentPickers
)
