package io.systemprompt.mobile.feature.inbox

import androidx.lifecycle.ViewModelProvider
import androidx.lifecycle.ViewModelStore
import androidx.lifecycle.viewmodel.initializer
import androidx.lifecycle.viewmodel.viewModelFactory
import kotlinx.coroutines.Dispatchers
import kotlinx.coroutines.ExperimentalCoroutinesApi
import kotlinx.coroutines.test.StandardTestDispatcher
import kotlinx.coroutines.test.TestDispatcher
import kotlinx.coroutines.test.resetMain
import kotlinx.coroutines.test.runCurrent
import kotlinx.coroutines.test.runTest
import kotlinx.coroutines.test.setMain
import org.junit.After
import org.junit.Assert.assertEquals
import org.junit.Assert.assertFalse
import org.junit.Assert.assertNull
import org.junit.Assert.assertTrue
import org.junit.Before
import org.junit.Test
import uniffi.systemprompt_mobile.Destination
import uniffi.systemprompt_mobile.FeatureFault
import uniffi.systemprompt_mobile.FeaturePhase
import uniffi.systemprompt_mobile.PushProvider
import uniffi.systemprompt_mobile.PushState
import uniffi.systemprompt_mobile.PushTokenRefusal
import uniffi.systemprompt_mobile.ResolutionOutcome
import uniffi.systemprompt_mobile.TransportFailure

@OptIn(ExperimentalCoroutinesApi::class)
class InboxViewModelTest {
    private val dispatcher: TestDispatcher = StandardTestDispatcher()
    private val store = ViewModelStore()
    private val token = object : PushTokenSource {
        override suspend fun token(): PushToken = PushToken(PushProvider.FCM, "fcm-token-1")
    }

    @Before
    fun main() = Dispatchers.setMain(dispatcher)

    @After
    fun reset() {
        store.clear()
        Dispatchers.resetMain()
    }

    private fun model(inbox: FakeInbox, tokens: PushTokenSource? = null): InboxViewModel = ViewModelProvider.create(
        store,
        viewModelFactory { initializer { InboxViewModel(inbox, tokens) } }
    )[InboxViewModel::class]

    @Test
    fun theFeedIsFollowedAndRefreshedOnceWhenOpened() = runTest(dispatcher) {
        val inbox = FakeInbox()
        val model = model(inbox)
        runCurrent()
        assertEquals(listOf("refresh"), inbox.actions)
        val content = snapshot(notifications = listOf(notification()))
        inbox.listener?.changed(content)
        runCurrent()
        assertEquals(content, model.state.value)
    }

    @Test
    fun aPlacedNotificationIsMarkedReadAndAnUnknownOneIsNot() = runTest(dispatcher) {
        val inbox = FakeInbox(snapshot())
        val model = model(inbox)
        runCurrent()
        assertEquals(ResolutionOutcome.Leads(Destination.Approval("call-1")), model.resolve("n-1"))
        runCurrent()
        assertTrue(inbox.actions.contains("read [n-1]"))
        inbox.places = ResolutionOutcome.Leads(Destination.Unknown)
        assertEquals(ResolutionOutcome.Leads(Destination.Unknown), model.resolve("n-2"))
        runCurrent()
        assertFalse(inbox.actions.contains("read [n-2]"))
    }

    @Test
    fun aResolutionIsClearedOnceReadAndAFailedOneMarksNothing() = runTest(dispatcher) {
        val inbox = FakeInbox(snapshot())
        val model = model(inbox)
        runCurrent()
        inbox.places = ResolutionOutcome.Failed(FeatureFault.Network(TransportFailure.Connect))
        assertEquals(ResolutionOutcome.Failed(FeatureFault.Network(TransportFailure.Connect)), model.resolve("n-3"))
        runCurrent()
        assertTrue(inbox.actions.contains("clear n-3"))
        assertNull(inbox.snapshot.resolved)
        assertFalse(inbox.actions.contains("read [n-3]"))
    }

    @Test
    fun aGrantedPermissionRegistersTheTokenOnceWhenNoneIsHeld() = runTest(dispatcher) {
        val inbox = FakeInbox(snapshot())
        val model = model(inbox, token)
        runCurrent()
        model.permissionGranted()
        model.permissionGranted()
        runCurrent()
        assertEquals(1, inbox.actions.count { it == "register FCM fcm-token-1" })
    }

    @Test
    fun aRegisteredDeviceIsNotRegisteredAgainAndABuildWithoutAProviderNever() = runTest(dispatcher) {
        val registered = FakeInbox(snapshot(push = PushState.Revoked))
        model(registered, token).permissionGranted()
        runCurrent()
        assertTrue(registered.actions.none { it.startsWith("register") })
        store.clear()
        val bare = FakeInbox(snapshot())
        val model = model(bare)
        model.permissionGranted()
        model.register()
        runCurrent()
        assertFalse(model.canRegister)
        assertTrue(bare.actions.none { it.startsWith("register") })
    }

    @Test
    fun aRefusedTokenIsTheLibrarysPushStateAndTheNextRegistrationReplacesIt() = runTest(dispatcher) {
        val inbox = FakeInbox(snapshot()).apply { refusesToken = true }
        val model = model(inbox, token)
        runCurrent()
        model.register()
        runCurrent()
        assertEquals(PushState.Refused(PushTokenRefusal.Empty), model.state.value.push)
        inbox.refusesToken = false
        model.register()
        runCurrent()
        assertEquals(PushState.Registering, model.state.value.push)
    }

    @Test
    fun theOtherActionsAreForwardedAsGiven() = runTest(dispatcher) {
        val inbox = FakeInbox(snapshot(FeaturePhase.Empty))
        val model = model(inbox, token)
        runCurrent()
        model.nextPage()
        model.markAllRead()
        model.seen(listOf("n-1"))
        model.seen(emptyList())
        model.revoke()
        model.refresh()
        runCurrent()
        assertEquals(listOf("refresh", "next", "read all", "seen [n-1]", "revoke", "refresh"), inbox.actions)
        assertFalse(model.refreshing.value)
    }

    @Test
    fun clearingTheSessionCancelsTheWatch() = runTest(dispatcher) {
        val inbox = FakeInbox()
        model(inbox)
        runCurrent()
        store.clear()
        assertTrue(inbox.watch?.cancelled == true)
    }
}
