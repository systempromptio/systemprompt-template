package io.systemprompt.mobile.feature.inbox

import java.time.Instant
import java.time.ZoneOffset
import java.util.Locale
import org.junit.Assert.assertEquals
import org.junit.Assert.assertFalse
import org.junit.Assert.assertNull
import org.junit.Assert.assertTrue
import org.junit.Test
import uniffi.systemprompt_mobile.Attention
import uniffi.systemprompt_mobile.CertificateRefusal
import uniffi.systemprompt_mobile.DeliveryState
import uniffi.systemprompt_mobile.Destination
import uniffi.systemprompt_mobile.FeatureFault
import uniffi.systemprompt_mobile.FeaturePhase
import uniffi.systemprompt_mobile.PushProvider
import uniffi.systemprompt_mobile.PushState
import uniffi.systemprompt_mobile.PushTokenRegistration
import uniffi.systemprompt_mobile.TransportFailure

class InboxModelTest {
    private val offline = FeatureFault.Network(TransportFailure.Connect)

    @Test
    fun aRowCarriesWhatTheLibrarySaysAndNothingElse() {
        val row = notificationRow(notification())
        assertEquals(
            NotificationRow(
                id = "n-1",
                title = "An approval is waiting",
                body = null,
                unread = true,
                sender = Sender.Agent("scripted-agent"),
                at = AT,
                needsYou = true,
                events = null,
                heldUntil = null,
                escalation = null
            ),
            row
        )
        assertFalse(notificationRow(notification(readAt = AT)).unread)
    }

    @Test
    fun foldedHeldAndEscalatedNotificationsSaySo() {
        val until = Instant.parse("2026-11-29T08:00:00Z")
        val row = notificationRow(
            notification().copy(
                coalesceCount = 3,
                deliveryState = DeliveryState.HELD,
                heldUntil = until,
                escalatedFrom = Attention.AGENT,
                escalationNote = "No answer in 30 minutes",
                attention = Attention.AGENT
            )
        )
        assertEquals(3, row.events)
        assertEquals(until, row.heldUntil)
        assertEquals("No answer in 30 minutes", row.escalation)
        assertFalse(row.needsYou)
        // A hold the instance has delivered is no longer drawn as held.
        assertNull(notificationRow(notification().copy(heldUntil = until)).heldUntil)
    }

    @Test
    fun theSenderIsThePersonTheAgentOrThePersonThroughTheAgent() {
        val person = notification().copy(actorIsAgent = false, viaAgent = null, actor = "ada")
        assertEquals(Sender.Person("ada"), notificationRow(person).sender)
        assertEquals(
            Sender.Through("ada", "scripted-agent"),
            notificationRow(person.copy(viaAgent = "scripted-agent")).sender
        )
        assertEquals(Sender.Agent("bot"), notificationRow(person.copy(actorIsAgent = true, actor = "bot")).sender)
    }

    @Test
    fun thePermissionComesBeforeTheToken() {
        val registered = PushState.Registered(PushTokenRegistration("device-1", PushProvider.FCM, AT))
        assertEquals(PushCard.Ask, pushCard(NotificationPermission.NotAsked, registered, true, false))
        assertEquals(PushCard.Denied, pushCard(NotificationPermission.Denied, registered, true, false))
        assertEquals(
            PushCard.Registered(registered.registration),
            pushCard(NotificationPermission.Granted, registered, true, false)
        )
    }

    @Test
    fun eachTokenStateIsItsOwnCard() {
        val granted = NotificationPermission.Granted
        assertEquals(PushCard.Unavailable, pushCard(granted, PushState.Unregistered, false, false))
        assertEquals(PushCard.Ready, pushCard(granted, PushState.Unregistered, true, false))
        assertEquals(PushCard.Registering, pushCard(granted, PushState.Registering, true, true))
        assertEquals(PushCard.Revoked(false), pushCard(granted, PushState.Revoked, false, false))
        assertEquals(PushCard.Failed(offline, true), pushCard(granted, PushState.Failed(offline), true, false))
        assertEquals(PushCard.Refused, pushCard(granted, PushState.Unregistered, true, true))
    }

    @Test
    fun eachDestinationOpensItsRoute() {
        assertEquals("runs/run/ctx-1", Destination.Run("ctx-1").route())
        assertEquals("approvals/request/call-1", Destination.Approval("call-1").route())
        assertEquals("documents/document/doc-1", Destination.Document("doc-1").route())
        assertEquals("inbox", Destination.Feed.route())
        assertNull(Destination.Unknown.route())
    }

    @Test
    fun anOpeningGoesWhereTheShellCanOpenAndSaysWhyNotOtherwise() {
        val all = { _: String -> true }
        val none = { _: String -> false }
        assertEquals(Opening.Resolving, opening(null, FeaturePhase.Content, all))
        assertEquals(
            Opening.Go("approvals/request/call-1"),
            opening(Destination.Approval("call-1"), FeaturePhase.Content, all)
        )
        assertEquals(
            Opening.Unavailable("documents/document/doc-1"),
            opening(Destination.Document("doc-1"), FeaturePhase.Content, none)
        )
        assertEquals(Opening.Unknown, opening(Destination.Unknown, FeaturePhase.Content, all))
        assertEquals(Opening.Failed(offline), opening(Destination.Unknown, FeaturePhase.Error(offline), all))
    }

    @Test
    fun aTimeIsDrawnToTheMinuteNeverTheSecond() {
        val text = formatMinute(Instant.parse("2026-11-28T10:01:42Z"), ZoneOffset.UTC, Locale.UK)
        assertTrue(text, text.contains("10:01"))
        assertFalse(text, text.contains("10:01:"))
        assertTrue(text, text.contains("2026"))
    }

    @Test
    fun onlyAnUnreachableInstanceIsOffline() {
        assertTrue(offline.isOffline())
        assertFalse(FeatureFault.Network(TransportFailure.Certificate(CertificateRefusal.UNTRUSTED)).isOffline())
        assertFalse(FeatureFault.Protocol(502u).isOffline())
    }
}
