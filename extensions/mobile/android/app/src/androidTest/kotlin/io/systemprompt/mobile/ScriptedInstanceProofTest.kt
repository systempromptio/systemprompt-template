package io.systemprompt.mobile

import androidx.test.ext.junit.runners.AndroidJUnit4
import java.util.Collections
import kotlinx.coroutines.TimeoutCancellationException
import kotlinx.coroutines.runBlocking
import org.junit.Assert.assertEquals
import org.junit.Assert.assertTrue
import org.junit.Test
import org.junit.runner.RunWith
import uniffi.systemprompt_mobile.Feature
import uniffi.systemprompt_mobile.KeyTrust
import uniffi.systemprompt_mobile.RunDetailListener
import uniffi.systemprompt_mobile.RunDetailSnapshot
import uniffi.systemprompt_mobile.SignInStep
import uniffi.systemprompt_mobile.StreamPhase
import uniffi.systemprompt_mobile.SyncState
import uniffi.systemprompt_mobile.VersionCheck

/**
 * The app process, through the generated Kotlin alone, against core's
 * scripted instance (extensions/mobile/shared/phone-script.json): discovery,
 * sign-in by pairing code, the key accepted and the first sync, the feature
 * admission, home, and one run's stream followed to its end.
 */
@RunWith(AndroidJUnit4::class)
class ScriptedInstanceProofTest {
    private class Seen : RunDetailListener {
        val states: MutableList<RunDetailSnapshot> = Collections.synchronizedList(mutableListOf())

        override fun changed(state: RunDetailSnapshot) {
            states.add(state)
        }
    }

    @Test
    fun aPairedPhoneSyncsAndFollowsARunToItsEnd() = runBlocking {
        val app = TestInstance.app
        app.foreground()

        val discovery = app.instances().discover(TestInstance.address)
        assertEquals(TestInstance.DISPLAY_NAME, discovery.displayName)
        // Why: the script offers a release for io.systemprompt.mobile; a build installed under a suffixed id
        // (-Pmobile.applicationIdSuffix) is another app, which the instance offers nothing.
        val offered = TestInstance.application.packageName == SCRIPTED_APP_ID
        assertEquals(if (offered) VersionCheck.Supported else VersionCheck.NotOffered, app.checkVersion(discovery))
        TestInstance.log("proof: discovered ${discovery.address} (${discovery.displayName})")

        val signIn = TestInstance.pairWith(app, "PAIR-PROOF")
        assertEquals(SignInStep.SignedIn, signIn.state().step)
        val session = app.session()
        if (session.state().trust is KeyTrust.Prompt) session.acceptKey()
        val sync = TestInstance.await(TIMEOUT_MILLIS, { session.state().sync }) { it is SyncState.Synced }
        assertEquals(TestInstance.USER_NAME, session.state().user?.displayName)
        TestInstance.log("proof: signed in by pairing code as ${session.state().user?.displayName}; $sync")

        val admission = app.featureAdmission()
        assertTrue("runs is admitted: $admission", Feature.RUNS in admission.admitted)
        TestInstance.log("proof: admitted ${admission.admitted}, disabled ${admission.disabled}")

        val home = session.home()
        home.refresh()
        val runs = TestInstance.await(TIMEOUT_MILLIS, { home.state().activeRuns }) { it != null }.orEmpty()
        assertEquals(admission.admitted, home.state().admitted)
        assertTrue("home lists the scripted run: $runs", runs.any { it.contextId == TestInstance.CONTEXT_ID })
        TestInstance.log("proof: home lists ${runs.size} active run(s): ${runs.map { it.title }}")

        val detail = app.runs().open(TestInstance.CONTEXT_ID)
        val seen = Seen()
        val watch = detail.watch(seen)
        val finished = try {
            TestInstance.await(TIMEOUT_MILLIS, { detail.state() }) {
                it.stream is StreamPhase.Finished || it.stream is StreamPhase.Failed
            }
        } catch (timeout: TimeoutCancellationException) {
            val last = detail.state()
            TestInstance.log(
                "proof: the stream did not end: ${last.stream}, ${last.events.size} event(s), ${last.phase}"
            )
            throw AssertionError("the run's stream did not end: $last", timeout)
        }
        watch.cancel()

        assertEquals(StreamPhase.Finished, finished.stream)
        assertEquals(TestInstance.SCRIPTED_EVENTS, finished.events.size)
        assertEquals(finished.events.map { it.seq }.sorted(), finished.events.map { it.seq })
        assertTrue("the listener saw the stream", seen.states.isNotEmpty())
        TestInstance.log(
            "proof: run ${TestInstance.CONTEXT_ID} streamed ${finished.events.map { it.kind }} " +
                "to ${finished.stream}; the listener saw ${seen.states.size} state(s)"
        )
    }

    private companion object {
        const val TIMEOUT_MILLIS = 30_000L
        const val SCRIPTED_APP_ID = "io.systemprompt.mobile"
    }
}
