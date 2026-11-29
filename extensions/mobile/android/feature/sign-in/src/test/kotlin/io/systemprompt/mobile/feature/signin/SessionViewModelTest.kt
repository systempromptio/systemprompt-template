package io.systemprompt.mobile.feature.signin

import kotlinx.coroutines.Dispatchers
import kotlinx.coroutines.ExperimentalCoroutinesApi
import kotlinx.coroutines.test.UnconfinedTestDispatcher
import kotlinx.coroutines.test.resetMain
import kotlinx.coroutines.test.runTest
import kotlinx.coroutines.test.setMain
import org.junit.After
import org.junit.Assert.assertEquals
import org.junit.Before
import org.junit.Test
import uniffi.systemprompt_mobile.KeyTrust

@OptIn(ExperimentalCoroutinesApi::class)
class SessionViewModelTest {
    @Before
    fun main() = Dispatchers.setMain(UnconfinedTestDispatcher())

    @After
    fun reset() = Dispatchers.resetMain()

    @Test
    fun theSessionStateFollowsTheLibrary() = runTest {
        val session = FakeSession()
        val model = SessionViewModel(session)
        val prompt = sessionSnapshot(KeyTrust.Prompt("sha256:ab"))
        session.report(prompt)
        assertEquals(prompt, model.state.value.snapshot)
    }

    @Test
    fun theKeyDecisionSyncAndSignOutAreForwarded() = runTest {
        val session = FakeSession()
        val model = SessionViewModel(session, signOutScope = this)
        model.acceptKey()
        model.acceptChangedKey()
        model.sync()
        model.signOut()
        testScheduler.advanceUntilIdle()
        assertEquals(listOf("accept key", "accept changed key", "sync", "sign out"), session.actions)
    }
}
