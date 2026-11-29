package io.systemprompt.mobile.feature.approvals

/** The ids the tests and the screenshot tour look for; the iOS app uses the same ones. */
object ApprovalsTags {
    const val RECENT = "approvals.recent"
    const val RECENT_LOADING = "approvals.recent.loading"
    const val RECENT_EMPTY = "approvals.recent.empty"
    const val RECENT_ERROR = "approvals.recent.error"
    const val RECENT_WAITING = "approvals.recent.waiting"
    const val RECENT_DECIDED = "approvals.recent.decided"
    const val REFRESH = "approvals.refresh"
    const val STALE = "approvals.stale"

    const val REQUEST = "approvals.request"
    const val REQUEST_LOADING = "approvals.request.loading"
    const val PENDING = "approvals.request.pending"
    const val DECIDED = "approvals.request.decided"
    const val DECIDED_ELSEWHERE = "approvals.request.decided_elsewhere"
    const val TIMED_OUT = "approvals.request.timed_out"
    const val NOT_FOUND = "approvals.request.not_found"
    const val ERROR = "approvals.request.error"
    const val REFUSED_BY_POLICY = "approvals.request.refused_by_policy"
    const val DECISION_FAULT = "approvals.request.decision_fault"
    const val WIDENING = "approvals.request.widening"
    const val SUMMARY = "approvals.request.summary"
    const val FACTS = "approvals.request.facts"
    const val DECIDING = "approvals.request.deciding"
    const val DENY = "approvals.request.deny"
    const val REASON = "approvals.request.reason"
    const val ALLOW_ONCE = "approvals.request.allow_once"
    const val ALLOW_SESSION = "approvals.request.allow_session"
    const val CONFIRM = "approvals.request.confirm"
    const val CANCEL = "approvals.request.cancel"
    const val OPEN_ALL = "approvals.request.open_all"

    fun row(callId: String): String = "approvals.recent.row.$callId"
}
