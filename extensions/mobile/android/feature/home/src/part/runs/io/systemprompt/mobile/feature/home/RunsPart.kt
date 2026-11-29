package io.systemprompt.mobile.feature.home

import io.systemprompt.mobile.design.RunStatus
import io.systemprompt.mobile.feature.api.Routes
import uniffi.systemprompt_mobile.SessionState

/** Home's runs part: each run that has not ended, opening its events. */
internal val runsPart: HomePart? = HomePart { snapshot ->
    snapshot.activeRuns?.let { runs ->
        HomeSection(
            HomeSectionKind.Runs,
            runs.map { run ->
                HomeRow(
                    key = run.contextId,
                    title = RowText.Raw(run.title),
                    supporting = RowText.Raw(run.agent),
                    status = run.state.status(),
                    statusLabel = run.state.label(),
                    route = Routes.run(run.contextId)
                )
            }
        )
    }
}

private fun SessionState.status(): RunStatus = when (this) {
    SessionState.RUNNING -> RunStatus.Running
    SessionState.AWAITING_APPROVAL, SessionState.IDLE, SessionState.OFFLINE -> RunStatus.Waiting
    SessionState.COMPLETED -> RunStatus.Succeeded
    SessionState.FAILED -> RunStatus.Failed
    SessionState.CANCELLED -> RunStatus.Denied
}

private fun SessionState.label(): Int = when (this) {
    SessionState.RUNNING -> R.string.home_status_running
    SessionState.AWAITING_APPROVAL -> R.string.home_status_awaiting_approval
    SessionState.IDLE -> R.string.home_status_idle
    SessionState.OFFLINE -> R.string.home_status_offline
    SessionState.COMPLETED -> R.string.home_status_completed
    SessionState.FAILED -> R.string.home_status_failed
    SessionState.CANCELLED -> R.string.home_status_cancelled
}
