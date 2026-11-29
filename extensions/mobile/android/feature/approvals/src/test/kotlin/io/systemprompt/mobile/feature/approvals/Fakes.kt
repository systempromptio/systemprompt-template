package io.systemprompt.mobile.feature.approvals

import java.time.Instant
import uniffi.systemprompt_mobile.ApprovalDecision
import uniffi.systemprompt_mobile.ApprovalOutcome
import uniffi.systemprompt_mobile.ApprovalView
import uniffi.systemprompt_mobile.ApprovalsInterface
import uniffi.systemprompt_mobile.ApprovalsListener
import uniffi.systemprompt_mobile.ApprovalsSnapshot
import uniffi.systemprompt_mobile.DecidedApproval
import uniffi.systemprompt_mobile.DecisionFault
import uniffi.systemprompt_mobile.ExecutionMode
import uniffi.systemprompt_mobile.FeatureFault
import uniffi.systemprompt_mobile.FeaturePhase
import uniffi.systemprompt_mobile.FeatureWatch
import uniffi.systemprompt_mobile.NoHandle
import uniffi.systemprompt_mobile.Recording
import uniffi.systemprompt_mobile.SessionProvenance

internal fun view(callId: String = "call-1") = ApprovalView(
    callId = callId,
    contextId = "ctx-1",
    agent = "scripted-agent",
    mode = ExecutionMode.REMOTE,
    provenance = SessionProvenance.Instance,
    tool = "edit",
    summary = "Edit README.md",
    widening = null,
    requestedAt = Instant.EPOCH,
    expiresAt = Instant.EPOCH
)

internal fun decided(callId: String = "call-1", recording: Recording = Recording.RECORDED) = DecidedApproval(
    callId = callId,
    view = view(callId),
    recording = recording,
    outcome = ApprovalOutcome.Allowed,
    decidedBy = null,
    decidedAt = Instant.EPOCH
)

internal fun snapshot(
    phase: FeaturePhase = FeaturePhase.Content,
    pending: List<ApprovalView> = emptyList(),
    decided: List<DecidedApproval> = emptyList(),
    deciding: List<String> = emptyList(),
    fault: Pair<String, FeatureFault>? = null,
    opened: String? = null
) = ApprovalsSnapshot(
    phase = phase,
    pending = pending,
    decided = decided,
    deciding = deciding,
    opened = opened,
    decisionFault = fault?.let { DecisionFault(it.first, it.second) },
    refreshedAt = null
)

/** A watch with no library behind it: cancelling it is recorded. */
internal class FakeWatch : FeatureWatch(NoHandle) {
    var cancelled = false

    override fun cancel() {
        cancelled = true
    }
}

/** The library's approval queue, recording every action the ViewModel forwards. */
internal class FakeApprovals(var snapshot: ApprovalsSnapshot = snapshot(FeaturePhase.Loading)) : ApprovalsInterface {
    var listener: ApprovalsListener? = null
    var watch: FakeWatch? = null
    val actions = mutableListOf<String>()

    override fun state(): ApprovalsSnapshot = snapshot

    override suspend fun watch(listener: ApprovalsListener): FeatureWatch {
        this.listener = listener
        listener.changed(snapshot)
        return FakeWatch().also { watch = it }
    }

    override suspend fun refresh() {
        actions += "refresh"
    }

    override suspend fun open(callId: String) {
        actions += "open $callId"
    }

    override suspend fun close() {
        actions += "close"
    }

    override suspend fun decide(callId: String, decision: ApprovalDecision) {
        actions += "decide $callId $decision"
    }

    override suspend fun tick() {
        actions += "tick"
    }
}
