package io.systemprompt.mobile.feature.runs

import uniffi.systemprompt_mobile.CreateScheduleRequest
import uniffi.systemprompt_mobile.RunFilter
import uniffi.systemprompt_mobile.StartRemoteSessionRequest

/** What runs.list can ask: open a run, start one, open the schedules, set the filter, refresh, read on. */
data class RunListActions(
    val onOpen: (String) -> Unit,
    val onStart: () -> Unit,
    val onSchedules: () -> Unit,
    val onFilter: (RunFilter) -> Unit,
    val onRefresh: () -> Unit,
    val onNextPage: () -> Unit
)

/** What runs.schedules can ask: create, pause, resume, run now, open a run, refresh. */
data class SchedulesActions(
    val onCreate: (CreateScheduleRequest) -> Unit,
    val onPause: (String) -> Unit,
    val onResume: (String) -> Unit,
    val onRunNow: (String) -> Unit,
    val onOpenRun: (String) -> Unit,
    val onRefresh: () -> Unit
)

/** What runs.start can ask: start a run, open the one it started, read the instance's modes again. */
data class StartRunActions(
    val onStart: (StartRemoteSessionRequest) -> Unit,
    val onOpen: (String) -> Unit,
    val onRefresh: () -> Unit
)

/** What a run's screen can ask: refresh, cancel, steer, open the approvals, open the run again. */
data class RunDetailActions(
    val onRefresh: () -> Unit,
    val onCancel: () -> Unit,
    val onSteer: (String) -> Unit,
    val onApprovals: () -> Unit,
    val onReopen: () -> Unit
)

/** Which view of the run is shown: runs.events or runs.outputs. */
enum class RunTab { Events, Outputs }
