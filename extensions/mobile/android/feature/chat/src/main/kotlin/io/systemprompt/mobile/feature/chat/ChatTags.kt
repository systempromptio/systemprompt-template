package io.systemprompt.mobile.feature.chat

/** The ids the tests and the screenshot tour look for; the iOS app uses the same ones. */
object ChatTags {
    const val AGENTS = "chat.agents"
    const val AGENTS_LOADING = "chat.agents.loading"
    const val AGENTS_EMPTY = "chat.agents.empty"
    const val AGENTS_ERROR = "chat.agents.error"
    const val AGENTS_LIST = "chat.agents.list"
    const val AGENTS_STALE = "chat.agents.stale"
    const val REFRESH = "chat.refresh"

    const val CONVERSATION = "chat.conversation"
    const val CONVERSATION_LOADING = "chat.conversation.loading"
    const val CONVERSATION_ERROR = "chat.conversation.error"
    const val CONVERSATION_FAULT = "chat.conversation.fault"
    const val CONVERSATION_EMPTY = "chat.conversation.empty"
    const val TRANSCRIPT = "chat.conversation.transcript"
    const val STOP = "chat.conversation.stop"
    const val STOPPING = "chat.conversation.stopping"
    const val STOPPED = "chat.conversation.stopped"
    const val CONTROL_FAULT = "chat.conversation.control_fault"
    const val RETRY_STREAM = "chat.conversation.retry"

    const val HISTORY = "chat.history"
    const val OPEN_HISTORY = "chat.agents.history"
    const val HISTORY_LOADING = "chat.history.loading"
    const val HISTORY_EMPTY = "chat.history.empty"
    const val HISTORY_LIST = "chat.history.list"
    const val HISTORY_ERROR = "chat.history.error"
    const val HISTORY_STALE = "chat.history.stale"
    const val HISTORY_MORE = "chat.history.more"
    const val HISTORY_REFRESH = "chat.history.refresh"

    const val COMPOSER = "chat.composer"
    const val INPUT = "chat.composer.input"
    const val SEND = "chat.composer.send"
    const val SEND_FAULT = "chat.composer.send_fault"
    const val RETRY = "chat.composer.retry"
    const val DICTATED = "chat.composer.dictated"
    const val ATTACH_FILE = "chat.composer.attach_file"
    const val ATTACH_PHOTO = "chat.composer.attach_photo"
    const val ATTACH_CAMERA = "chat.composer.attach_camera"
    const val DICTATE = "chat.composer.dictate"
    const val DICTATING = "chat.composer.dictating"
    const val DICTATION_STOPPED = "chat.composer.dictation_stopped"
    const val STOP_DICTATING = "chat.composer.stop_dictating"

    fun agent(name: String): String = "chat.agents.agent.$name"

    /** The stream's state line: [state] is connecting, reconnecting, live, paused, finished or failed. */
    fun stream(state: String): String = "chat.conversation.stream.$state"

    fun message(messageId: String): String = "chat.conversation.message.$messageId"

    fun sent(index: Int): String = "chat.conversation.sent.$index"

    fun tool(toolCallId: String): String = "chat.conversation.tool.$toolCallId"

    /** A tool's state chip: [state] is running, waiting or done. */
    fun toolState(toolCallId: String, state: String): String = "chat.conversation.tool.$toolCallId.$state"

    /** A held call's row in the transcript, and its link to the approval. */
    fun held(callId: String): String = "chat.conversation.held.$callId"

    fun heldOpen(callId: String): String = "chat.conversation.held.$callId.open"

    fun pastConversation(contextId: String): String = "chat.history.conversation.$contextId"

    fun attachment(index: Int): String = "chat.composer.attachment.$index"

    /** An attachment's progress line: [state] is opening, uploading, uploaded, refused or failed. */
    fun attachmentState(index: Int, state: String): String = "chat.composer.attachment.$index.$state"

    fun detach(index: Int): String = "chat.composer.detach.$index"
}
