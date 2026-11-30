package io.systemprompt.mobile.feature.inbox

import io.systemprompt.mobile.feature.api.Routes
import java.time.Instant
import uniffi.systemprompt_mobile.Attention
import uniffi.systemprompt_mobile.DeliveryState
import uniffi.systemprompt_mobile.Destination
import uniffi.systemprompt_mobile.FeatureFault
import uniffi.systemprompt_mobile.FeaturePhase
import uniffi.systemprompt_mobile.Notification
import uniffi.systemprompt_mobile.PushState
import uniffi.systemprompt_mobile.PushTokenRegistration

/** Who a notification comes from, as the instance named them. */
sealed interface Sender {
    data class Person(val id: String) : Sender

    data class Agent(val name: String) : Sender

    /** A person's action carried out by an agent. */
    data class Through(val person: String, val agent: String) : Sender
}

/**
 * One notification of the feed shaped for drawing: the library's record with nothing decided but its wording.
 * The order, what is unread and where it leads are the library's.
 */
data class NotificationRow(
    val id: String,
    val title: String,
    val body: String?,
    val unread: Boolean,
    val sender: Sender,
    val at: Instant,
    val needsYou: Boolean,
    val events: Int?,
    val heldUntil: Instant?,
    val escalation: String?
)

fun notificationRow(notification: Notification): NotificationRow = NotificationRow(
    id = notification.id,
    title = notification.title,
    body = notification.body.takeIf { it.isNotBlank() },
    unread = notification.readAt == null,
    sender = sender(notification),
    at = notification.lastEventAt,
    needsYou = notification.attention == Attention.HUMAN,
    events = notification.coalesceCount.takeIf { it > 1 },
    heldUntil = notification.heldUntil.takeIf { notification.deliveryState == DeliveryState.HELD },
    escalation = notification.escalationNote?.takeIf { notification.escalatedFrom != null && it.isNotBlank() }
)

private fun sender(notification: Notification): Sender {
    val agent = notification.viaAgent
    return when {
        agent != null && !notification.actorIsAgent -> Sender.Through(notification.actor, agent)
        notification.actorIsAgent -> Sender.Agent(agent ?: notification.actor)
        else -> Sender.Person(notification.actor)
    }
}

/** Whether the phone may post notifications: allowed, not asked yet, or refused by the person. */
enum class NotificationPermission { Granted, NotAsked, Denied }

/** What the push part of the feed draws: the permission first, then where the library says the token stands. */
sealed interface PushCard {
    data object Ask : PushCard

    data object Denied : PushCard

    /** Allowed, but this build has no push provider to obtain a token from. */
    data object Unavailable : PushCard

    data object Ready : PushCard

    data object Registering : PushCard

    data class Registered(val registration: PushTokenRegistration) : PushCard

    data class Revoked(val canRegister: Boolean) : PushCard

    data class Failed(val fault: FeatureFault, val canRegister: Boolean) : PushCard

    /** The library refused the token the system gave (thrown as InvalidPushToken); nothing reached the instance. */
    data object Refused : PushCard
}

fun pushCard(
    permission: NotificationPermission,
    push: PushState,
    canRegister: Boolean,
    tokenRefused: Boolean
): PushCard = when {
    permission == NotificationPermission.NotAsked -> PushCard.Ask

    permission == NotificationPermission.Denied -> PushCard.Denied

    tokenRefused && push !is PushState.Registered && push != PushState.Registering -> PushCard.Refused

    else -> when (push) {
        PushState.Unregistered -> if (canRegister) PushCard.Ready else PushCard.Unavailable
        PushState.Registering -> PushCard.Registering
        is PushState.Registered -> PushCard.Registered(push.registration)
        PushState.Revoked -> PushCard.Revoked(canRegister)
        is PushState.Failed -> PushCard.Failed(push.fault, canRegister)
    }
}

/** The route a resolved destination opens, through the navigation contract; null for one the library cannot place. */
fun Destination.route(): String? = when (this) {
    is Destination.Run -> Routes.run(v1)
    is Destination.Approval -> Routes.approval(v1)
    is Destination.Document -> Routes.document(v1)
    Destination.Feed -> Routes.INBOX
    Destination.Unknown -> null
}

/** Where opening one notification stands. */
sealed interface Opening {
    data object Resolving : Opening

    /** The library placed it at [route]; the screen gives way to it. */
    data class Go(val route: String) : Opening

    /** The instance holds no such notification. */
    data object Unknown : Opening

    /** It leads to [route], which no feature this build includes and the instance admits draws. */
    data class Unavailable(val route: String) : Opening

    /** The feed could not be read to find it. */
    data class Failed(val fault: FeatureFault) : Opening
}

/**
 * Where opening a notification goes once the library has resolved it ([destination] null until then): a
 * destination another feature draws when the shell can open it, why not otherwise.
 */
fun opening(destination: Destination?, phase: FeaturePhase, canOpen: (String) -> Boolean): Opening {
    val route = destination?.route()
    return when {
        destination == null -> Opening.Resolving
        route != null && canOpen(route) -> Opening.Go(route)
        route != null -> Opening.Unavailable(route)
        phase is FeaturePhase.Error -> Opening.Failed(phase.fault)
        else -> Opening.Unknown
    }
}
