package io.systemprompt.mobile

import android.os.Process
import androidx.test.ext.junit.runners.AndroidJUnit4
import java.io.File
import java.security.KeyStore
import kotlinx.coroutines.runBlocking
import org.junit.Assert.assertEquals
import org.junit.Assert.assertNotEquals
import org.junit.Assert.assertTrue
import org.junit.FixMethodOrder
import org.junit.Test
import org.junit.runner.RunWith
import org.junit.runners.MethodSorters
import uniffi.systemprompt_mobile.KeyTrust
import uniffi.systemprompt_mobile.MobileException
import uniffi.systemprompt_mobile.SignInFault
import uniffi.systemprompt_mobile.SignInPhase
import uniffi.systemprompt_mobile.SignInStep
import uniffi.systemprompt_mobile.SyncState

/**
 * The credential a sign-in leaves is sealed under the Android Keystore key of
 * this app, opens again in a new process, and fails closed once that key is
 * gone. The orchestrator runs each test in a process of its own and keeps the
 * app's data between them (app/build.gradle.kts), so the three run in order
 * as three processes: seal, restore after the restart, restore with the key
 * deleted.
 */
@RunWith(AndroidJUnit4::class)
@FixMethodOrder(MethodSorters.NAME_ASCENDING)
class KeystoreSealerTest {
    private val alias = "${TestInstance.application.packageName} sealing key"
    private val pidFile = File(TestInstance.application.filesDir, "keystore-sealer-test.pid")

    private fun keystore(): KeyStore = KeyStore.getInstance("AndroidKeyStore").apply { load(null) }

    @Test
    fun step1_aPairedSignInSealsTheCredentialUnderTheKeystoreKey() = runBlocking {
        val app = TestInstance.app
        val signIn = TestInstance.pairWith(app, "PAIR-SEAL")
        assertEquals(SignInStep.SignedIn, signIn.state().step)
        val session = app.session()
        if (session.state().trust is KeyTrust.Prompt) session.acceptKey()
        val synced = TestInstance.await(TIMEOUT_MILLIS, { session.state().sync }) { it is SyncState.Synced }
        assertTrue(synced is SyncState.Synced)

        assertTrue("the Keystore holds the sealing key \"$alias\"", keystore().containsAlias(alias))
        pidFile.writeText(Process.myPid().toString())
        TestInstance.log("sealer: sealed under \"$alias\" in process ${Process.myPid()}")
    }

    @Test
    fun step2_theSealedCredentialSignsInAgainAfterAProcessRestart() = runBlocking {
        val sealedIn = pidFile.readText().trim().toInt()
        assertNotEquals("this test runs in a new process", sealedIn, Process.myPid())
        val app = TestInstance.app
        val signIn = TestInstance.signIn(app)
        signIn.restore(TestInstance.address)

        assertEquals(SignInStep.SignedIn, signIn.state().step)
        val user = app.session().state().user
        assertEquals(TestInstance.USER_NAME, user?.displayName)
        TestInstance.log("sealer: restored in process ${Process.myPid()} (sealed in $sealedIn)")
    }

    @Test
    fun step3_withTheKeystoreKeyDeletedTheCredentialFailsClosed() = runBlocking {
        keystore().deleteEntry(alias)
        val app = TestInstance.app
        val signIn = TestInstance.signIn(app)
        signIn.restore(TestInstance.address)

        val state = signIn.state()
        assertNotEquals(SignInStep.SignedIn, state.step)
        val phase = state.phase
        val vaultFault = phase is SignInPhase.Error && phase.fault is SignInFault.Vault
        assertTrue("restore fails with a vault fault, not $phase", vaultFault)
        val refused = runCatching { app.session() }.exceptionOrNull()
        assertTrue("no session is handed out: $refused", refused is MobileException.NotSignedIn)
        TestInstance.log("sealer: with the key deleted restore ends in $phase")
    }

    private companion object {
        const val TIMEOUT_MILLIS = 30_000L
    }
}
