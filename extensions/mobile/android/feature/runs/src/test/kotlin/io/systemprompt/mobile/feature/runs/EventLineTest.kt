package io.systemprompt.mobile.feature.runs

import java.time.Instant
import org.junit.Assert.assertEquals
import org.junit.Assert.assertNull
import org.junit.Test
import uniffi.systemprompt_mobile.AgUiEventType
import uniffi.systemprompt_mobile.ExecutionMode
import uniffi.systemprompt_mobile.SessionEvent
import uniffi.systemprompt_mobile.SessionState

private fun event(kind: AgUiEventType, body: String) =
    SessionEvent(seq = 1u, turn = 0u, kind = kind, at = Instant.EPOCH, body = body)

class EventLineTest {
    @Test
    fun theServedFieldsOfEachEventAreShown() {
        assertEquals(
            EventLine.MessageText("The docs are tidy."),
            describe(
                event(
                    AgUiEventType.TEXT_MESSAGE_CONTENT,
                    """{"type":"TEXT_MESSAGE_CONTENT","messageId":"m","delta":"The docs are tidy."}"""
                )
            )
        )
        assertEquals(
            EventLine.ToolStarted("edit"),
            describe(
                event(
                    AgUiEventType.TOOL_CALL_START,
                    """{"type":"TOOL_CALL_START","toolCallId":"c","toolCallName":"edit"}"""
                )
            )
        )
        assertEquals(
            EventLine.ToolArguments("[redacted]"),
            describe(
                event(
                    AgUiEventType.TOOL_CALL_ARGS,
                    """{"type":"TOOL_CALL_ARGS","toolCallId":"c","delta":"[redacted]"}"""
                )
            )
        )
        assertEquals(
            EventLine.ToolResult("done \u00e9"),
            describe(event(AgUiEventType.TOOL_CALL_RESULT, """{"type":"TOOL_CALL_RESULT","content":"done \u00e9"}"""))
        )
        assertEquals(
            EventLine.RunFailed("out of time"),
            describe(event(AgUiEventType.RUN_ERROR, """{"type":"RUN_ERROR","message":"out of time"}"""))
        )
        assertEquals(
            EventLine.StepStarted("plan"),
            describe(event(AgUiEventType.STEP_STARTED, """{"type":"STEP_STARTED","stepName":"plan"}"""))
        )
        assertEquals(
            EventLine.Messages(2, "The docs are tidy."),
            describe(
                event(
                    AgUiEventType.MESSAGES_SNAPSHOT,
                    """{"type":"MESSAGES_SNAPSHOT","messages":[{"id":"1","content":"a"},""" +
                        """{"id":"2","content":"The docs are tidy."}]}"""
                )
            )
        )
        assertEquals(EventLine.RunFinished, describe(event(AgUiEventType.RUN_FINISHED, "{}")))
    }

    @Test
    fun anUnreadableOrUndrawnEventIsANeutralLine() {
        assertEquals(
            EventLine.Neutral("CUSTOM"),
            describe(event(AgUiEventType.CUSTOM, """{"type":"CUSTOM","name":"x"}"""))
        )
        assertEquals(
            EventLine.Neutral("TEXT_MESSAGE_CONTENT"),
            describe(event(AgUiEventType.TEXT_MESSAGE_CONTENT, "not json {"))
        )
        assertEquals(EventLine.Neutral("STATE_DELTA"), describe(event(AgUiEventType.STATE_DELTA, "")))
        assertEquals(EventLine.Neutral("TOOL_CALL_ARGS"), describe(event(AgUiEventType.TOOL_CALL_ARGS, "[1, 2]")))
    }

    @Test
    fun anEnvelopedEventIsReadOneObjectDown() {
        assertEquals(
            EventLine.StepFinished("plan"),
            describe(event(AgUiEventType.STEP_FINISHED, """{"event":{"type":"STEP_FINISHED","stepName":"plan"}}"""))
        )
    }

    @Test
    fun theJsonReaderReadsEveryValueAndRefusesBrokenText() {
        assertEquals(
            mapOf("a" to listOf(1L, 2.5, true, false, null), "b" to "x\"y"),
            ServedJson.parse("""{ "a": [1, 2.5, true, false, null], "b": "x\"y" }""")
        )
        assertNull(ServedJson.parse("{\"a\": }"))
        assertNull(ServedJson.parse("{} trailing"))
        assertNull(ServedJson.parse("\"unterminated"))
    }

    @Test
    fun aToggledFilterKeepsTheContractsOrder() {
        val all = SessionState.entries
        assertEquals(
            listOf(SessionState.RUNNING, SessionState.FAILED),
            toggled(all, listOf(SessionState.FAILED), SessionState.RUNNING, on = true)
        )
        assertEquals(
            emptyList<ExecutionMode>(),
            toggled(ExecutionMode.entries, listOf(ExecutionMode.REMOTE), ExecutionMode.REMOTE, on = false)
        )
    }
}
