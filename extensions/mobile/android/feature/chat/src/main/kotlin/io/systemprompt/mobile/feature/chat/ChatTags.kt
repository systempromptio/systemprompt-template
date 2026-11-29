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
    const val TOOLS = "chat.conversation.tools"
    const val SENT = "chat.conversation.sent"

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

    /** The stream's state line: [state] is idle, connecting, live, paused, finished or failed. */
    fun stream(state: String): String = "chat.conversation.stream.$state"

    fun message(messageId: String): String = "chat.conversation.message.$messageId"

    fun sent(index: Int): String = "chat.conversation.sent.$index"

    fun tool(toolCallId: String): String = "chat.conversation.tool.$toolCallId"

    /** A tool's state chip: [state] is running, waiting or done. */
    fun toolState(toolCallId: String, state: String): String = "chat.conversation.tool.$toolCallId.$state"

    /** The transcript's key of the message at [index], to scroll to it (only what is on screen is drawn). */
    fun messageKey(index: Int): String = "message-$index"

    fun toolKey(index: Int): String = "tool-$index"

    fun sentKey(index: Int): String = "sent-$index"

    fun attachment(index: Int): String = "chat.composer.attachment.$index"

    fun detach(index: Int): String = "chat.composer.detach.$index"
}
