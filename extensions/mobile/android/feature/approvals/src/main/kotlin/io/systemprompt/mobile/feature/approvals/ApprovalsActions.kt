package io.systemprompt.mobile.feature.approvals

import uniffi.systemprompt_mobile.ApprovalDecision

/** What approvals.recent can ask: open a call, refresh, go back. */
data class RecentActions(val onOpen: (String) -> Unit, val onRefresh: () -> Unit, val onBack: (() -> Unit)?)

/** What approvals.request can ask: decide, read the call again, refresh the queue, go to the list, go back. */
data class RequestActions(
    val onDecide: (ApprovalDecision) -> Unit,
    val onRetry: () -> Unit,
    val onRefresh: () -> Unit,
    val onOpenAll: () -> Unit,
    val onBack: (() -> Unit)?
)
