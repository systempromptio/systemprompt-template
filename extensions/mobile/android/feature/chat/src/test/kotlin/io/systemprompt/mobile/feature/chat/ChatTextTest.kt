package io.systemprompt.mobile.feature.chat

import io.systemprompt.mobile.design.RunStatus
import org.junit.Assert.assertEquals
import org.junit.Assert.assertNull
import org.junit.Test
import uniffi.systemprompt_mobile.AttachmentProgress
import uniffi.systemprompt_mobile.ChatSendFault
import uniffi.systemprompt_mobile.FeatureFault
import uniffi.systemprompt_mobile.Limit
import uniffi.systemprompt_mobile.MessageRole
import uniffi.systemprompt_mobile.MobileException
import uniffi.systemprompt_mobile.StreamPhase
import uniffi.systemprompt_mobile.ToolActivity
import uniffi.systemprompt_mobile.TransportFailure
import java.time.Instant

class ChatTextTest {
    @Test
    fun aHeldCallWillBeDeniedBeforeItsExpiryAndWasDeniedAfterIt() {
        val expiresAt = Instant.parse("2026-11-28T10:20:00Z")
        assertEquals(R.string.chat_held_expires, heldExpiryLine(expiresAt, expiresAt.minusSeconds(60)))
        assertEquals(R.string.chat_held_expired, heldExpiryLine(expiresAt, expiresAt))
        assertEquals(R.string.chat_held_expired, heldExpiryLine(expiresAt, expiresAt.plusSeconds(60)))
    }

    @Test
    fun everyStreamPhaseHasItsLineAndNothingIsFollowedWhileIdle() {
        assertNull(StreamPhase.Idle.status())
        assertEquals(RunStatus.Running to "live", StreamPhase.Live.status()?.let { it.status to it.name })
        assertEquals("paused", StreamPhase.Paused.status()?.name)
        assertEquals("connecting", StreamPhase.Connecting.status()?.name)
        assertEquals("reconnecting", StreamPhase.Reconnecting(2u).status()?.name)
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
        assertEquals(R.string.chat_send_attachments_uploading, ChatSendFault.AttachmentsUploading.message())
        assertEquals(R.string.chat_send_attachments_refused, ChatSendFault.AttachmentsRefused.message())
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
        val refused = FeatureFault.Forbidden("session_forbidden")
        assertEquals(OpenFailure.Faulted(refused), MobileException.Faulted(refused).openFailure())
    }

    @Test
    fun stopIsOfferedOnlyWhileAReplyStreams() {
        assertEquals(true, StreamPhase.Live.streaming())
        assertEquals(true, StreamPhase.Reconnecting(1u).streaming())
        assertEquals(false, StreamPhase.Finished.streaming())
        assertEquals(false, StreamPhase.Failed(FeatureFault.Network(TransportFailure.Connect)).streaming())
    }

    @Test
    fun anUploadReportsItsShareAndARefusedOneBlocksTheSend() {
        assertEquals(0.25f, AttachmentProgress.Uploading("up-1", 1uL, 4uL).fraction())
        assertNull(AttachmentProgress.Uploaded("up-1").fraction())
        assertEquals(true, AttachmentProgress.Refused(Limit.AttachmentsDisabled).blocks())
        assertEquals(false, AttachmentProgress.Uploaded("up-1").blocks())
        assertEquals("uploading", AttachmentProgress.Uploading("up-1", 1uL, 4uL).tagName())
    }
}
