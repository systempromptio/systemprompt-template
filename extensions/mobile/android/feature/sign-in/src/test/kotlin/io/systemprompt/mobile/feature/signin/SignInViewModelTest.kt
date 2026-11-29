package io.systemprompt.mobile.feature.signin

import java.time.Instant
import kotlinx.coroutines.Dispatchers
import kotlinx.coroutines.ExperimentalCoroutinesApi
import kotlinx.coroutines.test.UnconfinedTestDispatcher
import kotlinx.coroutines.test.resetMain
import kotlinx.coroutines.test.runTest
import kotlinx.coroutines.test.setMain
import org.junit.After
import org.junit.Assert.assertEquals
import org.junit.Assert.assertNull
import org.junit.Before
import org.junit.Test
import uniffi.systemprompt_mobile.KeyTrust
import uniffi.systemprompt_mobile.MobileException
import uniffi.systemprompt_mobile.SignInFault
import uniffi.systemprompt_mobile.SignInPath
import uniffi.systemprompt_mobile.SignInPhase
import uniffi.systemprompt_mobile.SignInStep
import uniffi.systemprompt_mobile.SyncState

@OptIn(ExperimentalCoroutinesApi::class)
class SignInViewModelTest {
    @Before
    fun main() = Dispatchers.setMain(UnconfinedTestDispatcher())

    @After
    fun reset() = Dispatchers.resetMain()

    @Test
    fun theStateIsTheLibrarysSnapshotAsItReportsIt() = runTest {
        val signIn = FakeSignIn()
        val model = SignInViewModel(signIn)
        val options = signInSnapshot(step = SignInStep.Options(listOf(SignInPath.BROWSER)), phase = SignInPhase.Content)
        signIn.report(options)
        assertEquals(options, model.state.value.snapshot)
    }

    @Test
    fun actionsAreForwardedAndNothingElse() = runTest {
        val signIn = FakeSignIn()
        val model = SignInViewModel(signIn)
        model.enterAddress("https://demo.systemprompt.io")
        model.choosePath(SignInPath.PAIRING_CODE)
        model.pairingCode("PAIR-1")
        model.back()
        assertEquals(
            listOf("address https://demo.systemprompt.io", "path PAIRING_CODE", "code PAIR-1", "back"),
            signIn.actions
        )
    }

    @Test
    fun aRefusedPlainHttpAddressIsAnActionFault() = runTest {
        val signIn = FakeSignIn().apply { failWith = MobileException.CleartextRefused() }
        val model = SignInViewModel(signIn)
        model.enterAddress("http://demo.systemprompt.io")
        assertEquals(ActionFault.CleartextRefused, model.state.value.actionFault)
        val screen = signInScreen(model.state.value) as SignInScreen.Instance
        assertEquals(true, screen.fault?.isAboutTheAddress)
    }

    @Test
    fun aRestoreDrawsNoSignInScreenUntilItAnswers() = runTest {
        val model = SignInViewModel(FakeSignIn())
        assertEquals(SignInScreen.Restoring, signInScreen(model.state.value.copy(restoring = true)))
        model.restore("https://demo.systemprompt.io")
        assertEquals(false, model.state.value.restoring)
    }

    @Test
    fun everySignInStepMapsToItsScreen() {
        fun screen(step: SignInStep, phase: SignInPhase = SignInPhase.Content, passkey: Boolean = false) =
            signInScreen(SignInUiState(signInSnapshot(step, phase, passkey)))
        assertEquals(
            SignInScreen.Instance(null, null, busy = false),
            screen(SignInStep.EnterAddress, SignInPhase.Empty)
        )
        val discovering = screen(SignInStep.Discovering("https://x"), SignInPhase.Waiting) as SignInScreen.Instance
        assertEquals(true, discovering.busy)
        assertEquals("https://x", discovering.entered)
        assertEquals(
            SignInScreen.BelowMinimum("1.0.0", "0.1.0", null),
            screen(SignInStep.BelowMinimumVersion("1.0.0", "0.1.0", null))
        )
        val all = listOf(SignInPath.BROWSER, SignInPath.PASSKEY, SignInPath.PAIRING_CODE)
        assertEquals(
            listOf(SignInPath.BROWSER, SignInPath.PAIRING_CODE),
            (screen(SignInStep.Options(all)) as SignInScreen.Options).paths
        )
        assertEquals(all, (screen(SignInStep.Options(all), passkey = true) as SignInScreen.Options).paths)
        assertEquals(SignInScreen.Pairing(null, busy = false), screen(SignInStep.Pairing))
        assertEquals(SignInScreen.Browser("https://x"), screen(SignInStep.Browser("https://x")))
        assertEquals(SignInScreen.Exchanging, screen(SignInStep.Exchanging(null)))
        assertEquals(SignInScreen.SignedIn, screen(SignInStep.SignedIn))
    }

    @Test
    fun aRefusedPairingCodeIsThePairingScreensFault() {
        val screen =
            signInScreen(SignInUiState(signInSnapshot(SignInStep.Pairing, SignInPhase.Error(SignInFault.Refused))))
        assertEquals(SignInScreen.Pairing(Fault.OfSignIn(SignInFault.Refused), busy = false), screen)
        assertEquals(
            R.string.sign_in_error_pairing_refused,
            (screen as SignInScreen.Pairing).fault?.message(pairing = true)?.id
        )
    }

    @Test
    fun aStaleStepIsDrawnWithWhyItsLastAttemptFailed() {
        val stale = SignInPhase.Stale(Instant.EPOCH, SignInFault.Refused)
        val screen = signInScreen(SignInUiState(signInSnapshot(SignInStep.Pairing, stale)))
        assertEquals(SignInScreen.Pairing(Fault.OfSignIn(SignInFault.Refused), busy = false), screen)
    }

    @Test
    fun nothingKeptAfterARestoreIsNotAFailure() {
        val screen = signInScreen(
            SignInUiState(signInSnapshot(SignInStep.EnterAddress, SignInPhase.Error(SignInFault.NothingKept)))
        )
        assertNull((screen as SignInScreen.Instance).fault)
    }

    @Test
    fun theSessionMapsToKeyTrustSyncAndReady() {
        assertEquals(SessionScreen.Syncing, sessionScreen(sessionSnapshot()))
        assertEquals(SessionScreen.KeyPrompt("sha256:ab"), sessionScreen(sessionSnapshot(KeyTrust.Prompt("sha256:ab"))))
        assertEquals(
            SessionScreen.KeyChanged("sha256:aa", "sha256:bb"),
            sessionScreen(sessionSnapshot(KeyTrust.Changed("sha256:aa", "sha256:bb")))
        )
        val trusted = KeyTrust.Trusted("sha256:aa")
        assertEquals(
            SessionScreen.SyncFailed(uniffi.systemprompt_mobile.SyncFault.PinUnreadable, null),
            sessionScreen(
                sessionSnapshot(trusted, SyncState.Failed(uniffi.systemprompt_mobile.SyncFault.PinUnreadable, null))
            )
        )
        val missing = listOf(uniffi.systemprompt_mobile.PhoneFeature.CHAT)
        assertEquals(
            SessionScreen.BuildRefused(missing),
            sessionScreen(
                sessionSnapshot(trusted, SyncState.Stopped(uniffi.systemprompt_mobile.SyncStop.BuildRefused(missing)))
            )
        )
        assertEquals(
            SessionScreen.Ready,
            sessionScreen(sessionSnapshot(trusted, SyncState.Synced(java.time.Instant.EPOCH, null)))
        )
    }
}
