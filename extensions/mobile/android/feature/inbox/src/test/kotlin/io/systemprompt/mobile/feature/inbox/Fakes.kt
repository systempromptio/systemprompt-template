package io.systemprompt.mobile.feature.inbox

import java.time.Instant
import uniffi.systemprompt_mobile.ActionPrompt
import uniffi.systemprompt_mobile.Attention
import uniffi.systemprompt_mobile.AttentionReason
import uniffi.systemprompt_mobile.DeliveryState
import uniffi.systemprompt_mobile.Destination
import uniffi.systemprompt_mobile.FeaturePhase
import uniffi.systemprompt_mobile.FeatureWatch
import uniffi.systemprompt_mobile.InboxInterface
import uniffi.systemprompt_mobile.InboxListener
import uniffi.systemprompt_mobile.InboxSnapshot
import uniffi.systemprompt_mobile.MarkFault
import uniffi.systemprompt_mobile.MobileException
import uniffi.systemprompt_mobile.NoHandle
import uniffi.systemprompt_mobile.Notification
import uniffi.systemprompt_mobile.PushProvider
import uniffi.systemprompt_mobile.PushState
import uniffi.systemprompt_mobile.PushTokenRefusal
import uniffi.systemprompt_mobile.Resolution
import uniffi.systemprompt_mobile.ResolutionOutcome

internal val AT: Instant = Instant.parse("2026-11-28T10:01:00Z")

internal fun notification(id: String = "n-1", readAt: Instant? = null) = Notification(
    id = id,
    recipient = "scripted-user",
    kind = "approval.requested",
    stream = null,
    actor = "scripted-user",
    actorIsAgent = true,
    viaAgent = "scripted-agent",
    subjects = emptyList(),
    attention = Attention.HUMAN,
    attentionReason = AttentionReason.Default,
    action = ActionPrompt("Review the call", null, null, null, "approval.requested", "scripted-user"),
    title = "An approval is waiting",
    body = "",
    coalesceCount = 1,
    firstEventAt = AT,
    lastEventAt = AT,
    createdAt = AT,
    readAt = readAt,
    escalatedFrom = null,
    escalationNote = null,
    heldUntil = null,
    deliveryState = DeliveryState.DELIVERED
)

internal fun snapshot(
    phase: FeaturePhase = FeaturePhase.Content,
    notifications: List<Notification> = emptyList(),
    push: PushState = PushState.Unregistered,
    resolved: Resolution? = null,
    fault: MarkFault? = null
) = InboxSnapshot(
    phase = phase,
    notifications = notifications,
    unread = notifications.count { it.readAt == null }.toLong(),
    unreadCapped = false,
    hasNextPage = false,
    push = push,
    resolved = resolved,
    marking = emptyList(),
    actionFault = fault,
    refreshedAt = null
)

/** A watch with no library behind it: cancelling it is recorded. */
internal class FakeWatch : FeatureWatch(NoHandle) {
    var cancelled = false

    override fun cancel() {
        cancelled = true
    }
}

/** The library's inbox, recording every action the ViewModel forwards. */
internal class FakeInbox(var snapshot: InboxSnapshot = snapshot(FeaturePhase.Loading)) : InboxInterface {
    var listener: InboxListener? = null
    var watch: FakeWatch? = null
    val actions = mutableListOf<String>()

    /** What [resolve] comes to, as the library would after reading the feed. */
    var places: ResolutionOutcome = ResolutionOutcome.Leads(Destination.Approval("call-1"))

    /** Whether [registerPushToken] refuses the token, as the library does a blank one (in the push state). */
    var refusesToken = false

    override fun state(): InboxSnapshot = snapshot

    override suspend fun watch(listener: InboxListener): FeatureWatch {
        this.listener = listener
        listener.changed(snapshot)
        return FakeWatch().also { watch = it }
    }

    override suspend fun refresh() {
        actions += "refresh"
    }

    override suspend fun nextPage() {
        actions += "next"
    }

    override suspend fun markRead(ids: List<String>) {
        actions += "read $ids"
    }

    override suspend fun markAllRead() {
        actions += "read all"
    }

    override suspend fun markSeen(ids: List<String>) {
        actions += "seen $ids"
    }

    override suspend fun resolve(notification: String): Resolution {
        actions += "resolve $notification"
        return Resolution(notification, places).also { snapshot = snapshot.copy(resolved = it) }
    }

    override suspend fun clearResolution(notification: String) {
        actions += "clear $notification"
        snapshot = snapshot.copy(resolved = null)
    }

    override suspend fun registerPushToken(provider: PushProvider, token: String) {
        actions += "register $provider $token"
        val push = if (refusesToken) PushState.Refused(PushTokenRefusal.Empty) else PushState.Registering
        snapshot = snapshot.copy(push = push)
        listener?.changed(snapshot)
    }

    override suspend fun revokePushToken() {
        actions += "revoke"
    }
}
