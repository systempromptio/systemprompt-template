package io.systemprompt.mobile.feature.approvals

import androidx.lifecycle.ViewModelProvider
import androidx.lifecycle.ViewModelStore
import androidx.lifecycle.viewmodel.initializer
import androidx.lifecycle.viewmodel.viewModelFactory
import kotlinx.coroutines.Dispatchers
import kotlinx.coroutines.ExperimentalCoroutinesApi
import kotlinx.coroutines.test.StandardTestDispatcher
import kotlinx.coroutines.test.TestDispatcher
import kotlinx.coroutines.test.TestScope
import kotlinx.coroutines.test.advanceTimeBy
import kotlinx.coroutines.test.resetMain
import kotlinx.coroutines.test.runCurrent
import kotlinx.coroutines.test.runTest
import kotlinx.coroutines.test.setMain
import org.junit.After
import org.junit.Assert.assertEquals
import org.junit.Assert.assertFalse
import org.junit.Assert.assertTrue
import org.junit.Before
import org.junit.Test
import uniffi.systemprompt_mobile.ApprovalDecision
import uniffi.systemprompt_mobile.FeaturePhase

@OptIn(ExperimentalCoroutinesApi::class)
class ApprovalsViewModelTest {
    private val dispatcher: TestDispatcher = StandardTestDispatcher()
    private val store = ViewModelStore()

    @Before
    fun main() = Dispatchers.setMain(dispatcher)

    @After
    fun reset() {
        // Why: clearing the store cancels the ViewModel's scope, and with it the tick loop.
        store.clear()
        Dispatchers.resetMain()
    }

    /** Runs [body], then clears the store, cancelling the ViewModel's tick loop before the test scheduler drains. */
    private fun test(body: suspend TestScope.() -> Unit) = runTest(dispatcher) {
        try {
            body()
        } finally {
            store.clear()
        }
    }

    private fun model(approvals: FakeApprovals): ApprovalsViewModel = ViewModelProvider.create(
        store,
        viewModelFactory { initializer { ApprovalsViewModel(approvals, TICK) } }
    )[ApprovalsViewModel::class]

    @Test
    fun theQueueIsFollowedAndRefreshedOnceWhenOpened() = test {
        val approvals = FakeApprovals()
        val model = model(approvals)
        runCurrent()
        assertEquals(listOf("refresh"), approvals.actions)
        val content = snapshot(pending = listOf(view()))
        approvals.listener?.changed(content)
        runCurrent()
        assertEquals(content, model.state.value)
    }

    @Test
    fun aCallIsOpenedAfterTheFirstRefreshAndMarkedAnsweredWhenTheLibraryReplies() = test {
        val approvals = FakeApprovals()
        val model = model(approvals)
        model.open("call-9")
        runCurrent()
        assertEquals(listOf("refresh", "open call-9"), approvals.actions.filter { it != "tick" })
        assertTrue("call-9" in model.opened.value)
        model.open("call-9")
        assertFalse("a second open is not answered yet", "call-9" in model.opened.value)
        runCurrent()
        assertEquals(2, approvals.actions.count { it == "open call-9" })
    }

    @Test
    fun aDecisionIsForwardedAsGiven() = test {
        val approvals = FakeApprovals(snapshot(pending = listOf(view())))
        val model = model(approvals)
        model.decide("call-1", ApprovalDecision.Deny("not now"))
        runCurrent()
        assertTrue(approvals.actions.contains("decide call-1 ${ApprovalDecision.Deny("not now")}"))
    }

    @Test
    fun theLibraryIsToldTheTimeMovedOn() = test {
        val approvals = FakeApprovals()
        model(approvals)
        runCurrent()
        advanceTimeBy(TICK * 2 + 1)
        assertEquals(2, approvals.actions.count { it == "tick" })
    }

    @Test
    fun aPullToRefreshShowsWhileItRuns() = test {
        val approvals = FakeApprovals(snapshot(FeaturePhase.Empty))
        val model = model(approvals)
        runCurrent()
        model.refresh()
        runCurrent()
        assertEquals(false, model.refreshing.value)
        assertEquals(2, approvals.actions.count { it == "refresh" })
    }

    @Test
    fun clearingTheSessionCancelsTheWatch() = test {
        val approvals = FakeApprovals()
        model(approvals)
        runCurrent()
        store.clear()
        assertTrue(approvals.watch?.cancelled == true)
    }

    private companion object {
        const val TICK = 1_000L
    }
}
