package io.systemprompt.mobile.feature.chat

import org.junit.Assert.assertEquals
import org.junit.Assert.assertNull
import org.junit.Test

class ComposerTextTest {
    @Test
    fun anEditIsForwardedOnceAndItsEchoKeepsWhatWasTypedSince() {
        val text = ComposerText("")
        assertEquals("T", text.typed("T"))
        assertEquals("Ti", text.typed("Ti"))
        assertNull("an unchanged field forwards nothing", text.typed("Ti"))
        assertNull("the echo of the first edit does not undo the second", text.reported("T"))
        assertEquals("Ti", text.current)
        assertNull(text.reported("Ti"))
    }

    @Test
    fun textTheLibraryWroteItselfReplacesTheField() {
        val text = ComposerText("Tidy")
        assertEquals("recognised speech appended by the library", "Tidy the docs", text.reported("Tidy the docs"))
        assertEquals("a send clears the composer", "", text.reported(""))
        assertEquals("", text.current)
    }

    @Test
    fun aRepeatedReportOfTheSameTextChangesNothing() {
        val text = ComposerText("")
        text.typed("Ti")
        assertNull("a snapshot for another reason repeats the composer", text.reported(""))
        assertEquals("Ti", text.current)
    }
}
