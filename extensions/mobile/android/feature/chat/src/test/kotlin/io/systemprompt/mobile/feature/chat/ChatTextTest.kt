package io.systemprompt.mobile.feature.chat

import io.systemprompt.mobile.design.RunStatus
import org.junit.Assert.assertEquals
import org.junit.Assert.assertNull
import org.junit.Test
import uniffi.systemprompt_mobile.ChatSendFault
import uniffi.systemprompt_mobile.FeatureFault
import uniffi.systemprompt_mobile.MessageRole
import uniffi.systemprompt_mobile.MobileException
import uniffi.systemprompt_mobile.StreamPhase
import uniffi.systemprompt_mobile.ToolActivity
import uniffi.systemprompt_mobile.TransportFailure

class ChatTextTest {
    @Test
    fun everyStreamPhaseHasItsLineAndNothingIsFollowedWhileIdle() {
        assertNull(StreamPhase.Idle.status())
        assertEquals(RunStatus.Running to "live", StreamPhase.Live.status()?.let { it.status to it.name })
        assertEquals("paused", StreamPhase.Paused.status()?.name)
        assertEquals("connecting", StreamPhase.Connecting.status()?.name)
        assertEquals(RunStatus.Succeeded, StreamPhase.Finished.status()?.status)
        val failed = StreamPhase.Failed(FeatureFault.Network(TransportFailure.Connect)).status()
        assertEquals(R.string.chat_stream_failed, failed?.label)
    }

    @Test
    fun aToolIsRunningUntilItsArgumentsEndThenWaitsForItsResult() {
        val tool = ToolActivity("tool-1", "read_file", "{}", finished = false, hasResult = false)
        assertEquals(ToolState.Running, tool.state())
        assertEquals(ToolState.Waiting, tool.copy(finished = true).state())
        assertEquals(ToolState.Done, tool.copy(finished = true, hasResult = true).state())
    }

    @Test
    fun anInstanceRefusalIsDrawnWithItsFaultAndTheRestWithASentence() {
        assertEquals(R.string.chat_send_empty, ChatSendFault.Empty.message())
        assertEquals(R.string.chat_send_attachments_opening, ChatSendFault.AttachmentsOpening.message())
        assertEquals(R.string.chat_send_attachments_after_start, ChatSendFault.AttachmentsAfterStart.message())
        assertNull(ChatSendFault.Refused(FeatureFault.Forbidden(null)).message())
    }

    @Test
    fun theAgentsMessagesAreLabelledWithItsNameAndTheRestByRole() {
        assertNull(MessageRole.ASSISTANT.label())
        assertEquals(R.string.chat_role_you, MessageRole.USER.label())
        assertEquals(R.string.chat_role_tool, MessageRole.TOOL.label())
    }

    @Test
    fun aFailedOpenSaysWhy() {
        assertEquals(OpenFailure.NotFound, MobileException.NotFound().openFailure())
        assertEquals(OpenFailure.Offline, MobileException.Network().openFailure())
        assertEquals(OpenFailure.Refused, MobileException.Forbidden().openFailure())
        assertEquals(R.string.chat_open_offline, OpenFailure.Offline.message())
    }

    @Test
    fun aFileIsDescribedByItsSizeAndLowerCaseSha256() {
        val (size, sha256) = digest("abc".byteInputStream())
        assertEquals(3L, size)
        assertEquals("ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad", sha256)
    }
}
