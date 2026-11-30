package io.systemprompt.mobile.feature.runs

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
import org.junit.Assert.assertTrue
import org.junit.Before
import org.junit.Test
import uniffi.systemprompt_mobile.CreateScheduleRequest
import uniffi.systemprompt_mobile.ExecutionMode
import uniffi.systemprompt_mobile.FeatureFault
import uniffi.systemprompt_mobile.FeaturePhase
import uniffi.systemprompt_mobile.FeatureWatch
import uniffi.systemprompt_mobile.MobileException
import uniffi.systemprompt_mobile.NoHandle
import uniffi.systemprompt_mobile.RepositoryCheckout
import uniffi.systemprompt_mobile.RunDetailInterface
import uniffi.systemprompt_mobile.RunDetailListener
import uniffi.systemprompt_mobile.RunDetailSnapshot
import uniffi.systemprompt_mobile.RunFilter
import uniffi.systemprompt_mobile.RunListInterface
import uniffi.systemprompt_mobile.RunListListener
import uniffi.systemprompt_mobile.RunListSnapshot
import uniffi.systemprompt_mobile.RunSchedulesInterface
import uniffi.systemprompt_mobile.RunSchedulesListener
import uniffi.systemprompt_mobile.RunSchedulesSnapshot
import uniffi.systemprompt_mobile.ScheduleCadence
import uniffi.systemprompt_mobile.SessionState
import uniffi.systemprompt_mobile.StartRemoteSessionRequest
import uniffi.systemprompt_mobile.StreamPhase
import uniffi.systemprompt_mobile.TransportFailure
import uniffi.systemprompt_mobile.WorkspaceSource

private val noFilter = RunFilter(states = emptyList(), modes = emptyList())

private fun listSnapshot(phase: FeaturePhase = FeaturePhase.Loading, filter: RunFilter = noFilter) = RunListSnapshot(
    phase = phase,
    filter = filter,
    runs = emptyList(),
    hasNextPage = false,
    startAvailability = null,
    starting = false,
    started = null,
    refreshedAt = null
)

private class FakeList(var snapshot: RunListSnapshot) : RunListInterface {
    var listener: RunListListener? = null
    val calls = mutableListOf<String>()
    var filter: RunFilter? = null
    var refuseStart = false

    override suspend fun nextPage() {
        calls += "next"
    }

    override suspend fun refresh() {
        calls += "refresh"
    }

    override suspend fun setFilter(filter: RunFilter) {
        this.filter = filter
    }

    override suspend fun start(request: StartRemoteSessionRequest) {
        calls += "start"
        if (refuseStart) throw MobileException.InvalidAddress()
    }

    override fun state(): RunListSnapshot = snapshot

    override suspend fun watch(listener: RunListListener): FeatureWatch {
        this.listener = listener
        listener.changed(snapshot)
        return FeatureWatch(NoHandle)
    }
}

private fun detailSnapshot(stream: StreamPhase = StreamPhase.Live) = RunDetailSnapshot(
    phase = FeaturePhase.Content,
    contextId = "ctx-1",
    summary = null,
    events = emptyList(),
    stream = stream,
    outputs = emptyList(),
    cancelling = false,
    controlFault = null
)

private class FakeDetail : RunDetailInterface {
    var listener: RunDetailListener? = null
    val calls = mutableListOf<String>()

    override suspend fun cancel() {
        calls += "cancel"
    }

    override suspend fun refresh() {
        calls += "refresh"
    }

    override fun state(): RunDetailSnapshot = detailSnapshot(StreamPhase.Paused)

    override suspend fun steer(text: String) {
        calls += "steer:$text"
    }

    override suspend fun watch(listener: RunDetailListener): FeatureWatch {
        this.listener = listener
        return FeatureWatch(NoHandle)
    }
}

private class FakeSchedules : RunSchedulesInterface {
    val calls = mutableListOf<String>()

    override suspend fun create(request: CreateScheduleRequest) {
        calls += "create"
        if (request.workspace is WorkspaceSource.RepositoryCheckout) throw MobileException.InvalidAddress()
    }

    override suspend fun pause(schedule: String) {
        calls += "pause:$schedule"
    }

    override suspend fun refresh() {
        calls += "refresh"
    }

    override suspend fun resume(schedule: String) {
        calls += "resume:$schedule"
    }

    override suspend fun runNow(schedule: String) {
        calls += "run:$schedule"
    }

    override fun state(): RunSchedulesSnapshot =
        RunSchedulesSnapshot(FeaturePhase.Loading, emptyList(), emptyList(), null, null)

    override suspend fun watch(listener: RunSchedulesListener): FeatureWatch = FeatureWatch(NoHandle)
}

@OptIn(ExperimentalCoroutinesApi::class)
class RunsViewModelsTest {
    @Before
    fun main() = Dispatchers.setMain(UnconfinedTestDispatcher())

    @After
    fun reset() = Dispatchers.resetMain()

    @Test
    fun theListFollowsTheLibraryAndForwardsTheFilterUntouched() = runTest {
        val list = FakeList(listSnapshot())
        val model = RunListViewModel(list)
        assertEquals(listOf("refresh"), list.calls)
        val stale = listSnapshot(FeaturePhase.Stale(Instant.EPOCH, FeatureFault.Network(TransportFailure.Connect)))
        list.listener?.changed(stale)
        assertEquals(stale, model.state.value)
        val filter = RunFilter(states = listOf(SessionState.FAILED), modes = listOf(ExecutionMode.REMOTE))
        model.setFilter(filter)
        assertEquals(filter, list.filter)
        model.nextPage()
        assertEquals(listOf("refresh", "next"), list.calls)
    }

    @Test
    fun aStartTheLibraryRefusesBeforeSendingIsDrawnAsTheAddressFault() = runTest {
        val list = FakeList(listSnapshot(FeaturePhase.Content))
        val model = RunListViewModel(list)
        list.refuseStart = true
        val checkout = WorkspaceSource.RepositoryCheckout(RepositoryCheckout("https://u:p@example.com/r", "main"))
        model.start(StartRemoteSessionRequest("agent", "prompt", checkout))
        assertEquals(RequestRefusal.AddressHasCredentials, model.refusal.value)
        list.refuseStart = false
        model.start(StartRemoteSessionRequest("agent", "prompt", WorkspaceSource.None))
        assertNull(model.refusal.value)
    }

    @Test
    fun aRunIsOpenedFollowedAndActedOn() = runTest {
        val detail = FakeDetail()
        val model = RunDetailViewModel { detail }
        assertEquals(RunOpening.Open(detail.state()), model.state.value)
        val live = detailSnapshot(StreamPhase.Live)
        detail.listener?.changed(live)
        assertEquals(RunOpening.Open(live), model.state.value)
        model.steer("also fix the links")
        model.cancel()
        assertEquals(listOf("steer:also fix the links", "cancel"), detail.calls)
    }

    @Test
    fun aRunTheLibraryWillNotOpenIsDrawnAndCanBeOpenedAgain() = runTest {
        var refuse = true
        val detail = FakeDetail()
        val model = RunDetailViewModel { if (refuse) throw MobileException.NotFound() else detail }
        assertTrue(model.state.value is RunOpening.Refused)
        refuse = false
        model.reopen()
        assertTrue(model.state.value is RunOpening.Open)
    }

    @Test
    fun schedulesForwardEachChangeAndDrawARefusedAddress() = runTest {
        val schedules = FakeSchedules()
        val model = RunSchedulesViewModel(schedules)
        model.pause("s1")
        model.resume("s1")
        model.runNow("s1")
        val checkout = WorkspaceSource.RepositoryCheckout(RepositoryCheckout("https://u:p@example.com/r", "main"))
        model.create(CreateScheduleRequest("n", "a", "p", checkout, ScheduleCadence("0 2 * * *")))
        assertEquals(listOf("refresh", "pause:s1", "resume:s1", "run:s1", "create"), schedules.calls)
        assertEquals(RequestRefusal.AddressHasCredentials, model.refusal.value)
    }
}
