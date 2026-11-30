package io.systemprompt.mobile.feature.approvals

import java.time.Instant
import uniffi.systemprompt_mobile.ApprovalView
import uniffi.systemprompt_mobile.ApprovalsSnapshot
import uniffi.systemprompt_mobile.DecidedApproval
import uniffi.systemprompt_mobile.FeatureFault
import uniffi.systemprompt_mobile.FeaturePhase
import uniffi.systemprompt_mobile.Recording

/**
 * What approvals.request draws for one call: the library's snapshot read for that call. Nothing is decided
 * here; each case is where the snapshot holds the call (pending, in flight, decided, with its last fault) or
 * the phase the queue is in.
 */
sealed interface RequestScreen {
    /** The queue has not loaded, or the call is being asked for. */
    data object Loading : RequestScreen

    /** Waiting for the person. [fault] is why the last decision on it failed. */
    data class Pending(val view: ApprovalView, val deciding: Boolean, val fault: FeatureFault?, val stale: Stale?) :
        RequestScreen

    /** Decided: by this device, on another client first, or expired. */
    data class Decided(val decided: DecidedApproval, val stale: Stale?) : RequestScreen {
        val kind: DecidedKind
            get() = when (decided.recording) {
                Recording.RECORDED -> DecidedKind.Recorded
                Recording.DECIDED_ELSEWHERE -> DecidedKind.Elsewhere
                Recording.EXPIRED, Recording.TIMED_OUT -> DecidedKind.TimedOut
            }
    }

    /** The instance holds no such call for this person. */
    data object NotFound : RequestScreen

    /** The call could not be read, and nothing about it is known. */
    data class Failed(val fault: FeatureFault) : RequestScreen
}

/** How a decided call came to be decided, as approvals.request draws it. */
enum class DecidedKind { Recorded, Elsewhere, TimedOut }

/** The queue's last refresh failed at [since] with [fault]; what is drawn is as of then. */
data class Stale(val since: Instant, val fault: FeatureFault)

/**
 * [snapshot] read for [callId]. The library keeps the call it was asked to open ([ApprovalsSnapshot.opened])
 * across refreshes until it is closed, replaced or decided, so a call this screen opened that the queue does not
 * list (decided elsewhere, expired) is still drawn; until the open is answered the request is loading.
 */
fun requestScreen(snapshot: ApprovalsSnapshot, callId: String): RequestScreen {
    val stale = (snapshot.phase as? FeaturePhase.Stale)?.let { Stale(it.since, it.fault) }
    val opened = snapshot.opened == callId
    val fault = snapshot.decisionFault?.takeIf { it.callId == callId }?.fault
    val pending = snapshot.pending.firstOrNull { it.callId == callId }
    val decided = snapshot.decided.firstOrNull { it.callId == callId }
    val phase = snapshot.phase
    return when {
        decided != null -> RequestScreen.Decided(decided, stale)
        pending != null -> RequestScreen.Pending(pending, callId in snapshot.deciding, fault, stale)
        fault is FeatureFault.NotFound -> RequestScreen.NotFound
        fault != null -> RequestScreen.Failed(fault)
        !opened || phase == FeaturePhase.Loading -> RequestScreen.Loading
        phase is FeaturePhase.Error -> RequestScreen.Failed(phase.fault)
        else -> RequestScreen.NotFound
    }
}
