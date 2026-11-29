package io.systemprompt.mobile.feature.chat

/**
 * The transcript's keys for its entries, by their position in the library's lists, so the tests can scroll to one (a list draws only what is on
 * screen). The library only appends to each list, so a position names the same entry while the conversation is
 * drawn.
 */
object TranscriptKeys {
    fun message(index: Int): String = "message-$index"

    fun tool(index: Int): String = "tool-$index"

    fun sent(index: Int): String = "sent-$index"

    /** A held call's row, by its call id (a held call is drawn once). */
    fun held(callId: String): String = "held-$callId"
}
