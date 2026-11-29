package io.systemprompt.mobile.feature.chat

/**
 * The composer's text as the field draws it, kept in step with the library's. An edit is drawn at once and
 * forwarded; the text the library reports next replaces the field's only when it changed and is not the echo of
 * an edit still on its way, which is text the library wrote itself (recognised speech, or the composer cleared by
 * a send). The text itself is the library's: nothing here composes it.
 */
internal class ComposerText(initial: String) {
    /** The text the field draws. */
    var current: String = initial
        private set

    private var lastReported: String = initial
    private val inFlight = ArrayDeque<String>()

    /** The person changed the field to [text]: the edit to forward, or null when the text did not change. */
    fun typed(text: String): String? {
        if (text == current) return null
        current = text
        inFlight.addLast(text)
        return text
    }

    /** The library reports its composer holds [text]: the text the field takes on, or null to keep its own. */
    fun reported(text: String): String? {
        if (text == lastReported) return null
        lastReported = text
        val echo = inFlight.indexOf(text)
        val adopted = if (echo >= 0) {
            repeat(echo + 1) { inFlight.removeFirst() }
            null
        } else {
            inFlight.clear()
            text.takeIf { it != current }
        }
        adopted?.let { current = it }
        return adopted
    }
}
