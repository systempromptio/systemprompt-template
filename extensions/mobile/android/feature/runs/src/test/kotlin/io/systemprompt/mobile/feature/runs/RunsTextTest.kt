package io.systemprompt.mobile.feature.runs

import io.systemprompt.mobile.design.RunStatus
import org.junit.Assert.assertEquals
import org.junit.Test
import uniffi.systemprompt_mobile.ModeUnavailable
import uniffi.systemprompt_mobile.StreamPhase

class RunsTextTest {
    @Test
    fun everyReasonARemoteRunCannotStartHasItsOwnSentence() {
        val sentences = ModeUnavailable.entries.map { it.explanation() }
        assertEquals(ModeUnavailable.entries.size, sentences.toSet().size)
    }

    @Test
    fun aDroppedStreamIsDrawnAsReconnectingWithItsTag() {
        val look = StreamPhase.Reconnecting(3u).look()
        assertEquals(RunStatus.Waiting to R.string.runs_stream_reconnecting, look.status to look.label)
        assertEquals("runs.events.stream.reconnecting", RunsTags.stream(StreamPhase.Reconnecting(3u)))
        assertEquals(R.string.runs_stream_connecting, StreamPhase.Connecting.look().label)
    }
}
