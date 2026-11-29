package io.systemprompt.mobile.feature.approvals

import io.systemprompt.mobile.design.ButtonVariant
import java.time.Instant
import org.junit.Assert.assertEquals
import org.junit.Test
import uniffi.systemprompt_mobile.ApprovalDecision
import uniffi.systemprompt_mobile.FeatureFault
import uniffi.systemprompt_mobile.FeaturePhase
import uniffi.systemprompt_mobile.Recording
import uniffi.systemprompt_mobile.TransportFailure

class RequestScreenTest {
    @Test
    fun aPendingCallIsDrawnWithItsFlightAndItsLastFault() {
        val refused = FeatureFault.Forbidden("forbidden")
        val screen = requestScreen(
            snapshot(
                FeaturePhase.Waiting,
                pending = listOf(view()),
                deciding = listOf("call-1"),
                fault = "call-1" to refused
            ),
            "call-1",
            opened = true
        )
        assertEquals(RequestScreen.Pending(view(), deciding = true, fault = refused, stale = null), screen)
    }

    @Test
    fun aFaultOfAnotherCallIsNotThisOnes() {
        val screen = requestScreen(
            snapshot(pending = listOf(view()), fault = "call-2" to FeatureFault.CredentialRefused),
            "call-1",
            opened = true
        )
        assertEquals(RequestScreen.Pending(view(), deciding = false, fault = null, stale = null), screen)
    }

    @Test
    fun eachRecordingIsItsOwnDecidedState() {
        val kinds = listOf(Recording.RECORDED, Recording.DECIDED_ELSEWHERE, Recording.EXPIRED, Recording.TIMED_OUT)
            .map {
                (
                    requestScreen(
                        snapshot(decided = listOf(decided(recording = it))),
                        "call-1",
                        true
                    ) as RequestScreen.Decided
                    ).kind
            }
        assertEquals(
            listOf(DecidedKind.Recorded, DecidedKind.Elsewhere, DecidedKind.TimedOut, DecidedKind.TimedOut),
            kinds
        )
    }

    @Test
    fun aStaleQueueCarriesItsTime() {
        val since = Instant.ofEpochSecond(SINCE)
        val screen = requestScreen(snapshot(FeaturePhase.Stale(since), pending = listOf(view())), "call-1", true)
        assertEquals(since, (screen as RequestScreen.Pending).stale)
    }

    @Test
    fun anUnknownCallIsLoadingUntilItsOpenIsAnsweredThenNotFound() {
        assertEquals(RequestScreen.Loading, requestScreen(snapshot(), "call-1", opened = false))
        assertEquals(RequestScreen.NotFound, requestScreen(snapshot(), "call-1", opened = true))
        assertEquals(
            RequestScreen.NotFound,
            requestScreen(snapshot(fault = "call-1" to FeatureFault.NotFound("unscripted")), "call-1", opened = true)
        )
    }

    @Test
    fun anOpenThatFailedIsAnErrorWithItsFault() {
        val offline = FeatureFault.Network(TransportFailure.Connect)
        assertEquals(
            RequestScreen.Failed(offline),
            requestScreen(snapshot(fault = "call-1" to offline), "call-1", opened = true)
        )
        assertEquals(
            RequestScreen.Failed(offline),
            requestScreen(snapshot(FeaturePhase.Error(offline)), "call-1", opened = true)
        )
    }

    @Test
    fun aDenyCarriesItsReasonOnlyWhenOneIsTyped() {
        assertEquals(ApprovalDecision.Deny(null), decisionOf(Choice.Deny, "  "))
        assertEquals(ApprovalDecision.Deny("too wide"), decisionOf(Choice.Deny, " too wide "))
        assertEquals(ApprovalDecision.Allow, decisionOf(Choice.Once, "ignored"))
        assertEquals(ApprovalDecision.AllowForSession, decisionOf(Choice.Session, ""))
    }

    @Test
    fun allowOnceIsNotTheFilledAnswerWhenItWidensAccess() {
        assertEquals(ButtonVariant.Secondary, allowOnceVariant(widening = true))
        assertEquals(ButtonVariant.Primary, allowOnceVariant(widening = false))
    }

    @Test
    fun onlyAPolicyRefusalTakesTheAllowsAway() {
        assertEquals(true, allowRefusal(FeatureFault.Forbidden("forbidden")))
        assertEquals(false, allowRefusal(FeatureFault.CredentialRefused))
        assertEquals(false, allowRefusal(null))
    }

    private companion object {
        const val SINCE = 1_000L
    }
}
