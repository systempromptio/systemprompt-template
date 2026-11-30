package io.systemprompt.mobile.feature.chat

import java.time.Instant
import org.junit.Assert.assertEquals
import org.junit.Test
import uniffi.systemprompt_mobile.HeldCall
import uniffi.systemprompt_mobile.ToolActivity
import uniffi.systemprompt_mobile.TranscriptItem

class TranscriptOrderTest {
    private fun held(tool: String) = HeldCall(
        callId = "call-$tool",
        tool = tool,
        summary = "",
        requestedAt = Instant.EPOCH,
        expiresAt = Instant.EPOCH
    )

    private fun tool(name: String) = ToolActivity("tc-$name", name, "{}", finished = true, hasResult = false)

    @Test
    fun aHeldCallIsPlacedAfterTheLatestCallOfItsToolAndTheRestAtTheEnd() {
        val snapshot = conversation().copy(
            tools = listOf(tool("read_file"), tool("write_file"), tool("read_file")),
            transcript = listOf(
                TranscriptItem.Sent(0u),
                TranscriptItem.Tool(0u),
                TranscriptItem.Tool(1u),
                TranscriptItem.Message(0u),
                TranscriptItem.Tool(2u)
            ),
            held = listOf(held("write_file"), held("read_file"), held("delete_file"))
        )
        val placed = heldPlacement(snapshot)
        assertEquals(listOf("call-write_file"), placed[2]?.map { it.callId })
        assertEquals(listOf("call-read_file"), placed[4]?.map { it.callId })
        assertEquals(listOf("call-delete_file"), placed[UNPLACED]?.map { it.callId })
    }
}
