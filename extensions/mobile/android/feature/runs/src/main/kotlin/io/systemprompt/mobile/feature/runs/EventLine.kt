package io.systemprompt.mobile.feature.runs

import io.systemprompt.mobile.design.AppIcons
import uniffi.systemprompt_mobile.AgUiEventType
import uniffi.systemprompt_mobile.SessionEvent

/**
 * What one served event shows, read from its AG-UI JSON for display only: the message text, a tool call's name
 * and its (redacted) arguments, a tool's result, a step, and how the run ended. An event whose body cannot be
 * read, or whose type this build does not draw, is a neutral line naming its type; nothing here throws. Each
 * line knows how it is drawn ([look]).
 */
sealed interface EventLine {
    fun look(): EventLook

    data class MessageStarted(val role: String?) : EventLine {
        override fun look() = EventLook(R.string.runs_event_message_started, supporting = role, icon = AppIcons.Chat)
    }

    data class MessageText(val text: String) : EventLine {
        override fun look() = EventLook(R.string.runs_event_message, supporting = text, icon = AppIcons.Chat)
    }

    data object MessageEnded : EventLine {
        override fun look() = EventLook(R.string.runs_event_message_ended, icon = AppIcons.Chat)
    }

    data class ToolStarted(val name: String?) : EventLine {
        override fun look() = name?.let { EventLook(R.string.runs_event_tool_named, it, icon = AppIcons.Code) }
            ?: EventLook(R.string.runs_event_tool_started, icon = AppIcons.Code)
    }

    data class ToolArguments(val arguments: String) : EventLine {
        override fun look() = EventLook(R.string.runs_event_tool_arguments, served = arguments, icon = AppIcons.Code)
    }

    data object ToolEnded : EventLine {
        override fun look() = EventLook(R.string.runs_event_tool_ended, icon = AppIcons.Code)
    }

    data class ToolResult(val content: String) : EventLine {
        override fun look() =
            EventLook(R.string.runs_event_tool_result, served = content.ifEmpty { null }, icon = AppIcons.Document)
    }

    data object RunStarted : EventLine {
        override fun look() = EventLook(R.string.runs_event_run_started, icon = AppIcons.Runs)
    }

    data object RunFinished : EventLine {
        override fun look() = EventLook(R.string.runs_event_run_finished, icon = AppIcons.Check)
    }

    data class RunFailed(val message: String?) : EventLine {
        override fun look() = EventLook(R.string.runs_event_run_failed, supporting = message, icon = AppIcons.Alert)
    }

    data class StepStarted(val name: String?) : EventLine {
        override fun look() = name?.let { EventLook(R.string.runs_event_step_started_named, it, icon = AppIcons.Runs) }
            ?: EventLook(R.string.runs_event_step_started, icon = AppIcons.Runs)
    }

    data class StepFinished(val name: String?) : EventLine {
        override fun look() =
            name?.let { EventLook(R.string.runs_event_step_finished_named, it, icon = AppIcons.Check) }
                ?: EventLook(R.string.runs_event_step_finished, icon = AppIcons.Check)
    }

    data class Messages(val count: Int, val last: String?) : EventLine {
        override fun look() = EventLook(
            R.string.runs_event_message,
            supporting = last,
            icon = AppIcons.Chat,
            count = count,
            plural = R.plurals.runs_event_messages
        )
    }

    data class Neutral(val type: String) : EventLine {
        override fun look() = EventLook(R.string.runs_event_other, type, icon = AppIcons.Info)
    }
}

/** The fields of a served event's AG-UI object, for display. */
private class Fields(private val values: Map<*, *>?) {
    fun text(name: String): String? = (values?.get(name) as? String)?.takeIf { it.isNotBlank() }

    operator fun get(name: String): Any? = values?.get(name)
}

/** How each AG-UI type this build draws is read; a type not here, or a reader that finds nothing, is neutral. */
private val readers: Map<AgUiEventType, (Fields) -> EventLine?> = mapOf(
    AgUiEventType.TEXT_MESSAGE_START to { f -> EventLine.MessageStarted(f.text("role")) },
    AgUiEventType.TEXT_MESSAGE_CONTENT to { f -> f.text("delta")?.let { EventLine.MessageText(it) } },
    AgUiEventType.TEXT_MESSAGE_END to { _ -> EventLine.MessageEnded },
    AgUiEventType.TOOL_CALL_START to { f -> EventLine.ToolStarted(f.text("toolCallName")) },
    AgUiEventType.TOOL_CALL_ARGS to { f -> f.text("delta")?.let { EventLine.ToolArguments(it) } },
    AgUiEventType.TOOL_CALL_END to { _ -> EventLine.ToolEnded },
    AgUiEventType.TOOL_CALL_RESULT to { f -> EventLine.ToolResult(shown(f["content"])) },
    AgUiEventType.RUN_STARTED to { _ -> EventLine.RunStarted },
    AgUiEventType.RUN_FINISHED to { _ -> EventLine.RunFinished },
    AgUiEventType.RUN_ERROR to { f -> EventLine.RunFailed(f.text("message")) },
    AgUiEventType.STEP_STARTED to { f -> EventLine.StepStarted(f.text("stepName")) },
    AgUiEventType.STEP_FINISHED to { f -> EventLine.StepFinished(f.text("stepName")) },
    AgUiEventType.MESSAGES_SNAPSHOT to { f ->
        (f["messages"] as? List<*>)?.let { messages ->
            EventLine.Messages(messages.size, (messages.lastOrNull() as? Map<*, *>)?.get("content") as? String)
        }
    }
)

/** The line [event] is drawn as. */
fun describe(event: SessionEvent): EventLine {
    val fields = Fields(fieldsOf(event.body))
    return readers[event.kind]?.invoke(fields) ?: EventLine.Neutral(fields.text("type") ?: event.kind.name)
}

/** The served text of a tool result: a string as it is, anything else as compact JSON. */
private fun shown(value: Any?): String = when (value) {
    null -> ""
    is String -> value
    is Map<*, *> -> value.entries.joinToString(", ", "{", "}") { "\"${it.key}\": ${shown(it.value)}" }
    is List<*> -> value.joinToString(", ", "[", "]") { shown(it) }
    else -> value.toString()
}

// Why: the body is the event as the instance served it; when the AG-UI fields sit one object down (an envelope),
// that object is read instead.
private fun fieldsOf(body: String): Map<*, *>? = (ServedJson.parse(body) as? Map<*, *>)?.let { root ->
    if (root.containsKey("type")) {
        root
    } else {
        root.values.filterIsInstance<Map<*, *>>().firstOrNull { it.containsKey("type") } ?: root
    }
}
