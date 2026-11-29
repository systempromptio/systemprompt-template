package io.systemprompt.mobile.feature.signin

import java.time.Instant
import uniffi.systemprompt_mobile.InstanceFacts
import uniffi.systemprompt_mobile.KeyTrust
import uniffi.systemprompt_mobile.PhoneFeature
import uniffi.systemprompt_mobile.SessionSnapshot
import uniffi.systemprompt_mobile.SignInFault
import uniffi.systemprompt_mobile.SignInPath
import uniffi.systemprompt_mobile.SignInPhase
import uniffi.systemprompt_mobile.SignInStep
import uniffi.systemprompt_mobile.SignOutReason
import uniffi.systemprompt_mobile.SyncFault
import uniffi.systemprompt_mobile.SyncState
import uniffi.systemprompt_mobile.SyncStop
import uniffi.systemprompt_mobile.UpdateOffer

/** The sign_in.* screen a sign-in state is drawn as (extensions/mobile/shared/screens.yaml). */
sealed interface SignInScreen {
    /** A sealed credential is being opened: the brand alone, never a sign-in screen. */
    data object Restoring : SignInScreen

    /** sign_in.instance.empty: [locked] is the address a managed configuration fixes. */
    data class Instance(val locked: String?, val fault: Fault?, val busy: Boolean) : SignInScreen

    /** sign_in.instance.below_minimum_version. */
    data class BelowMinimum(val floor: String, val running: String, val update: UpdateOffer?) : SignInScreen

    /** sign_in.options.options, or sign_in.options.refused_credential when [signedOut] is a refused credential. */
    data class Options(
        val instance: InstanceFacts?,
        val paths: List<SignInPath>,
        val signedOut: SignOutReason?,
        val locked: Boolean,
        val fault: Fault?,
        val busy: Boolean
    ) : SignInScreen

    /** sign_in.pairing.scanning: the code entry. */
    data class Pairing(val fault: Fault?, val busy: Boolean) : SignInScreen

    /** The browser sheet is open at [url]; the app waits for its redirect. */
    data class Browser(val url: String) : SignInScreen

    /** The credential is being minted. */
    data object Exchanging : SignInScreen

    /**
     * The exchange was refused (a wrong, used or expired pairing code; a refused browser sign-in). The library
     * keeps the step at Exchanging with the fault in its phase; back returns to the choice of path.
     */
    data class ExchangeFailed(val path: SignInPath?, val fault: Fault) : SignInScreen

    /** Signed in: the session's screens take over. */
    data object SignedIn : SignInScreen
}

/** A failure to draw: the library's sign-in fault, or an error an action threw. */
sealed interface Fault {
    data class OfSignIn(val fault: SignInFault) : Fault

    data class OfAction(val fault: ActionFault) : Fault
}

/** The failure to draw: an action's thrown error first, else the phase's fault. */
private fun SignInUiState.fault(): Fault? = actionFault?.let { Fault.OfAction(it) }
    ?: (snapshot.phase as? SignInPhase.Error)?.fault
        // Why: "nothing kept" is the answer to a restore with no sealed credential, not a failure the
        // person can act on; the instance screen is drawn without a message.
        ?.takeUnless { it == SignInFault.NothingKept }
        ?.let { Fault.OfSignIn(it) }

/** The screen [state] is drawn as. */
fun signInScreen(state: SignInUiState): SignInScreen {
    val snapshot = state.snapshot
    val busy = snapshot.phase == SignInPhase.Waiting
    val fault = state.fault()
    if (state.restoring) return SignInScreen.Restoring
    return when (val step = snapshot.step) {
        SignInStep.EnterAddress -> SignInScreen.Instance(snapshot.lockedInstance, fault, busy)

        is SignInStep.Discovering -> SignInScreen.Instance(snapshot.lockedInstance, fault, busy = true)

        is SignInStep.BelowMinimumVersion -> SignInScreen.BelowMinimum(step.floor, step.running, step.update)

        is SignInStep.Options -> SignInScreen.Options(
            instance = snapshot.instance,
            // Why: the passkey path is drawn only when the library offers it (passkey_offered); no instance
            // serves the ceremony yet, so today it is never drawn.
            paths = step.paths.filter { it != SignInPath.PASSKEY || snapshot.passkeyOffered },
            signedOut = snapshot.signedOut,
            locked = snapshot.lockedInstance != null,
            fault = fault,
            busy = busy
        )

        SignInStep.Pairing -> SignInScreen.Pairing(fault, busy)

        is SignInStep.Browser -> SignInScreen.Browser(step.url)

        is SignInStep.Exchanging -> fault?.let { SignInScreen.ExchangeFailed(step.path, it) } ?: SignInScreen.Exchanging

        is SignInStep.Passkey -> SignInScreen.Exchanging

        SignInStep.SignedIn -> SignInScreen.SignedIn
    }
}

/** The session screen a signed-in state is drawn as: key trust, sync, or the shell. */
sealed interface SessionScreen {
    /** sign_in.sync.syncing (also while the key is being checked). */
    data object Syncing : SessionScreen

    /** sign_in.key_trust.prompt: the first use of this instance's key. */
    data class KeyPrompt(val offered: String) : SessionScreen

    /** sign_in.key_trust.changed_key: the instance serves a key other than the pinned one. */
    data class KeyChanged(val pinned: String, val offered: String) : SessionScreen

    /** sign_in.sync.error: the last sync failed. */
    data class SyncFailed(val fault: SyncFault, val lastSynced: Instant?) : SessionScreen

    /** sign_in.sync.error: the instance requires features this build does not have. */
    data class BuildRefused(val missing: List<PhoneFeature>) : SessionScreen

    /** The session ended; sign-in takes over again. */
    data object SignedOut : SessionScreen

    /** Synced: the shell. */
    data object Ready : SessionScreen
}

/** The screen [snapshot] is drawn as. */
fun sessionScreen(snapshot: SessionSnapshot): SessionScreen {
    val trust = snapshot.trust
    val sync = snapshot.sync
    return when {
        snapshot.signedOut != null -> SessionScreen.SignedOut

        trust is KeyTrust.Changed -> SessionScreen.KeyChanged(trust.pinned, trust.offered)

        trust is KeyTrust.Prompt -> SessionScreen.KeyPrompt(trust.offered)

        sync is SyncState.Failed -> SessionScreen.SyncFailed(sync.fault, sync.lastSynced)

        sync is SyncState.Stopped -> when (val stop = sync.stop) {
            is SyncStop.BuildRefused -> SessionScreen.BuildRefused(stop.missing)
            SyncStop.SignedOut -> SessionScreen.SignedOut
            SyncStop.AwaitingKeyTrust, SyncStop.KeyChanged -> SessionScreen.Syncing
        }

        sync is SyncState.Synced -> SessionScreen.Ready

        else -> SessionScreen.Syncing
    }
}
