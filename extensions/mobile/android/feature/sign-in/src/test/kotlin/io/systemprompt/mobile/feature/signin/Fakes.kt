package io.systemprompt.mobile.feature.signin

import uniffi.systemprompt_mobile.Appearance
import uniffi.systemprompt_mobile.AppearanceSource
import uniffi.systemprompt_mobile.FeaturePhase
import uniffi.systemprompt_mobile.FeatureWatch
import uniffi.systemprompt_mobile.InstanceFacts
import uniffi.systemprompt_mobile.KeyTrust
import uniffi.systemprompt_mobile.MobileException
import uniffi.systemprompt_mobile.NoHandle
import uniffi.systemprompt_mobile.SessionInterface
import uniffi.systemprompt_mobile.SessionListener
import uniffi.systemprompt_mobile.SessionSnapshot
import uniffi.systemprompt_mobile.SignInInterface
import uniffi.systemprompt_mobile.SignInListener
import uniffi.systemprompt_mobile.SignInPath
import uniffi.systemprompt_mobile.SignInPhase
import uniffi.systemprompt_mobile.SignInSnapshot
import uniffi.systemprompt_mobile.SignInStep
import uniffi.systemprompt_mobile.SyncState
import uniffi.systemprompt_mobile.VersionFloors

val instanceFacts = InstanceFacts(
    address = "https://demo.systemprompt.io",
    displayName = "Enterprise Demo",
    signInHint = null,
    attachments = null,
    floors = VersionFloors(ios = null, android = null)
)

fun signInSnapshot(
    step: SignInStep = SignInStep.EnterAddress,
    phase: SignInPhase = SignInPhase.Empty,
    passkeyOffered: Boolean = false
) = SignInSnapshot(
    passkeyOffered = passkeyOffered,
    step = step,
    phase = phase,
    lockedInstance = null,
    instance = null,
    signedOut = null
)

fun sessionSnapshot(trust: KeyTrust = KeyTrust.Checking, sync: SyncState = SyncState.NotStarted) = SessionSnapshot(
    phase = FeaturePhase.Loading,
    instance = instanceFacts,
    user = null,
    trust = trust,
    sync = sync,
    features = null,
    signedOut = null,
    appearance = Appearance(AppearanceSource.DISCOVERY, null, null, null, null, null, null, null, null)
)

/** The generated SignIn interface, standing in for the shared library: it records the actions it is sent. */
class FakeSignIn(var snapshot: SignInSnapshot = signInSnapshot()) : SignInInterface {
    var listener: SignInListener? = null
    val actions = mutableListOf<String>()
    var failWith: MobileException? = null

    fun report(state: SignInSnapshot) {
        snapshot = state
        listener?.changed(state)
    }

    private fun record(action: String) {
        actions += action
        failWith?.let { throw it }
    }

    override suspend fun back() = record("back")

    override suspend fun browserRedirect(redirect: String) = record("redirect $redirect")

    override suspend fun choosePath(path: SignInPath) = record("path $path")

    override suspend fun enterAddress(address: String) = record("address $address")

    override suspend fun pairingCode(code: String) = record("code $code")

    override suspend fun restore(address: String) = record("restore $address")

    override fun state(): SignInSnapshot = snapshot

    override suspend fun watch(listener: SignInListener): FeatureWatch {
        this.listener = listener
        listener.changed(snapshot)
        return FeatureWatch(NoHandle)
    }
}

/** The generated Session interface, standing in for the shared library. */
class FakeSession(var snapshot: SessionSnapshot = sessionSnapshot()) : SessionInterface {
    var listener: SessionListener? = null
    val actions = mutableListOf<String>()

    fun report(state: SessionSnapshot) {
        snapshot = state
        listener?.changed(state)
    }

    override suspend fun acceptChangedKey() {
        actions += "accept changed key"
    }

    override suspend fun acceptKey() {
        actions += "accept key"
    }

    override fun appearance(): Appearance = snapshot.appearance

    override fun home() = error("home is not part of these tests")

    override suspend fun signOut() {
        actions += "sign out"
    }

    override fun state(): SessionSnapshot = snapshot

    override suspend fun sync() {
        actions += "sync"
    }

    override suspend fun watch(listener: SessionListener): FeatureWatch {
        this.listener = listener
        listener.changed(snapshot)
        return FeatureWatch(NoHandle)
    }
}
