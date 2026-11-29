package io.systemprompt.mobile.feature.runs

import uniffi.systemprompt_mobile.StreamPhase

/** The ids the tests and the screenshot tour look for (screens.yaml names the screens). */
object RunsTags {
    const val LIST = "runs.list"
    const val LIST_LOADING = "runs.list.loading"
    const val LIST_EMPTY = "runs.list.empty"
    const val LIST_ERROR = "runs.list.error"
    const val LIST_STALE = "runs.list.stale"
    const val LIST_CONTENT = "runs.list.content"
    const val LIST_REFRESH = "runs.list.refresh"
    const val FILTERS = "runs.list.filters"
    const val FILTERS_STATE = "runs.list.filters.state"
    const val FILTERS_MODE = "runs.list.filters.mode"
    const val NEXT_PAGE = "runs.list.next_page"
    const val OPEN_START = "runs.list.start"
    const val OPEN_SCHEDULES = "runs.list.schedules"

    const val DETAIL = "runs.events"
    const val DETAIL_LOADING = "runs.events.loading"
    const val DETAIL_ERROR = "runs.events.error"
    const val DETAIL_STALE = "runs.events.stale"
    const val SUMMARY = "runs.events.summary"
    const val RUN_STATE = "runs.events.state"
    const val STREAM = "runs.events.stream"
    const val EVENTS_LIST = "runs.events.list"
    const val EVENTS_EMPTY = "runs.events.empty"
    const val OUTPUTS_EMPTY = "runs.outputs.empty"
    const val TAB_EVENTS = "runs.events.tab"
    const val TAB_OUTPUTS = "runs.outputs.tab"
    const val FOLLOW = "runs.events.follow"
    const val AWAITING_APPROVAL = "runs.events.awaiting_approval"
    const val OPEN_APPROVALS = "runs.events.open_approvals"
    const val CANCEL = "runs.start.cancel"
    const val CANCELLED = "runs.start.cancelled"
    const val CONTROL_FAULT = "runs.events.control_fault"
    const val STEER_FIELD = "runs.events.steer"
    const val STEER_SEND = "runs.events.steer_send"

    const val START = "runs.start"
    const val START_LOADING = "runs.start.loading"
    const val START_UNKNOWN = "runs.start.unknown"
    const val START_UNAVAILABLE = "runs.start.unavailable"
    const val START_AGENT = "runs.start.agent"
    const val START_PROMPT = "runs.start.prompt"
    const val START_WORKSPACE = "runs.start.workspace"
    const val START_SEND = "runs.start.send"
    const val START_STARTED = "runs.start.started"
    const val START_OPEN_STARTED = "runs.start.open_started"
    const val START_REFUSED = "runs.start.refused"

    const val SCHEDULES = "runs.schedules"
    const val SCHEDULES_LOADING = "runs.schedules.loading"
    const val SCHEDULES_EMPTY = "runs.schedules.empty"
    const val SCHEDULES_ERROR = "runs.schedules.error"
    const val SCHEDULES_STALE = "runs.schedules.stale"
    const val SCHEDULES_REFRESH = "runs.schedules.refresh"
    const val SCHEDULE_SAVED = "runs.schedules.saved"
    const val SCHEDULE_FIRED = "runs.schedules.fired"
    const val SCHEDULE_OPEN_RUN = "runs.schedules.open_run"
    const val SCHEDULE_REFUSED = "runs.schedules.refused"
    const val SCHEDULE_NEW = "runs.schedules.new"
    const val SCHEDULE_FORM = "runs.schedules.form"
    const val SCHEDULE_NAME = "runs.schedules.name"
    const val SCHEDULE_AGENT = "runs.schedules.agent"
    const val SCHEDULE_PROMPT = "runs.schedules.prompt"
    const val SCHEDULE_CRON = "runs.schedules.cron"
    const val SCHEDULE_WORKSPACE = "runs.schedules.workspace"
    const val SCHEDULE_CREATE = "runs.schedules.create"

    fun row(contextId: String): String = "runs.list.row.$contextId"

    fun stateFilter(state: String): String = "runs.list.filter.state.${state.lowercase()}"

    fun modeFilter(mode: String): String = "runs.list.filter.mode.${mode.lowercase()}"

    fun event(seq: ULong): String = "runs.events.event.$seq"

    fun output(seq: ULong): String = "runs.outputs.output.$seq"

    fun stream(phase: StreamPhase): String = "runs.events.stream." + when (phase) {
        StreamPhase.Idle -> "idle"
        StreamPhase.Connecting -> "connecting"
        is StreamPhase.Reconnecting -> "reconnecting"
        StreamPhase.Live -> "live"
        StreamPhase.Paused -> "paused"
        StreamPhase.Finished -> "finished"
        is StreamPhase.Failed -> "failed"
    }

    fun schedule(id: String): String = "runs.schedules.schedule.$id"

    fun schedulePaused(id: String): String = "runs.schedules.paused.$id"

    fun schedulePause(id: String): String = "runs.schedules.pause.$id"

    fun scheduleRunNow(id: String): String = "runs.schedules.run_now.$id"

    /** Why the last change to schedule [id] (pause, resume, run now) was refused, on its card. */
    fun scheduleRefused(id: String): String = "runs.schedules.refused.$id"
}
