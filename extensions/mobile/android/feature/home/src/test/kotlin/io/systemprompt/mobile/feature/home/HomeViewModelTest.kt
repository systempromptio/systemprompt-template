package io.systemprompt.mobile.feature.home

import io.systemprompt.mobile.feature.api.Routes
import java.time.Instant
import kotlinx.coroutines.Dispatchers
import kotlinx.coroutines.ExperimentalCoroutinesApi
import kotlinx.coroutines.test.UnconfinedTestDispatcher
import kotlinx.coroutines.test.resetMain
import kotlinx.coroutines.test.runTest
import kotlinx.coroutines.test.setMain
import org.junit.After
import org.junit.Assert.assertEquals
import org.junit.Assert.assertTrue
import org.junit.Before
import org.junit.Test
import uniffi.systemprompt_mobile.ApprovalView
import uniffi.systemprompt_mobile.ExecutionMode
import uniffi.systemprompt_mobile.Feature
import uniffi.systemprompt_mobile.FeaturePhase
import uniffi.systemprompt_mobile.FeatureWatch
import uniffi.systemprompt_mobile.HomeInterface
import uniffi.systemprompt_mobile.HomeListener
import uniffi.systemprompt_mobile.HomeSnapshot
import uniffi.systemprompt_mobile.NoHandle
import uniffi.systemprompt_mobile.SessionProvenance
import uniffi.systemprompt_mobile.SessionState
import uniffi.systemprompt_mobile.SessionSummary

private fun snapshot(
    phase: FeaturePhase = FeaturePhase.Loading,
    runs: List<SessionSummary>? = null,
    approvals: List<ApprovalView>? = null,
    unread: Long? = null,
    disabled: List<Feature> = emptyList()
) = HomeSnapshot(
    phase = phase,
    admitted = listOf(Feature.RUNS, Feature.APPROVALS),
    disabled = disabled,
    activeRuns = runs,
    pendingApprovals = approvals,
    agents = null,
    unread = unread
)

private val run = SessionSummary(
    contextId = "ctx-1",
    title = "Tidy the docs",
    agent = "scripted-agent",
    mode = ExecutionMode.REMOTE,
    provenance = SessionProvenance.Instance,
    state = SessionState.AWAITING_APPROVAL,
    pendingApprovals = 1u,
    createdAt = Instant.EPOCH,
    updatedAt = Instant.EPOCH
)

private val approval = ApprovalView(
    callId = "call-1",
    contextId = "ctx-1",
    agent = "scripted-agent",
    mode = ExecutionMode.REMOTE,
    provenance = SessionProvenance.Instance,
    tool = "edit",
    summary = "Edit README.md",
    widening = null,
    requestedAt = Instant.EPOCH,
    expiresAt = Instant.EPOCH
)

private class FakeHome(var snapshot: HomeSnapshot) : HomeInterface {
    var listener: HomeListener? = null
    var refreshes = 0

    override suspend fun refresh() {
        refreshes += 1
    }

    override fun state(): HomeSnapshot = snapshot

    override suspend fun watch(listener: HomeListener): FeatureWatch {
        this.listener = listener
        listener.changed(snapshot)
        return FeatureWatch(NoHandle)
    }
}

@OptIn(ExperimentalCoroutinesApi::class)
class HomeViewModelTest {
    @Before
    fun main() = Dispatchers.setMain(UnconfinedTestDispatcher())

    @After
    fun reset() = Dispatchers.resetMain()

    @Test
    fun homeFollowsTheLibraryAndRefreshesOnceWhenOpened() = runTest {
        val home = FakeHome(snapshot())
        val model = HomeViewModel(home)
        assertEquals(1, home.refreshes)
        val content = snapshot(FeaturePhase.Content, runs = listOf(run))
        home.listener?.changed(content)
        assertEquals(content, model.state.value)
        model.refresh()
        assertEquals(2, home.refreshes)
    }

    @Test
    fun eachPartBecomesASectionInDrawingOrderWithItsRoute() {
        val sections =
            homeSections(snapshot(FeaturePhase.Content, runs = listOf(run), approvals = listOf(approval), unread = 3))
        assertEquals(
            listOf(HomeSectionKind.Approvals, HomeSectionKind.Runs, HomeSectionKind.Inbox),
            sections.map { it.kind }
        )
        assertEquals(Routes.approval("call-1"), sections[0].rows.single().route)
        assertEquals(Routes.run("ctx-1"), sections[1].rows.single().route)
        assertEquals(R.string.home_status_awaiting_approval, sections[1].rows.single().statusLabel)
        assertEquals(RowText.Plural(R.plurals.home_unread, 3), sections[2].rows.single().title)
    }

    @Test
    fun anAbsentOrEmptyPartIsNotDrawn() {
        assertTrue(homeSections(snapshot(FeaturePhase.Empty, runs = emptyList())).isEmpty())
    }

    @Test
    fun aDisabledFeatureHasARouteBackToItsName() {
        assertEquals(Feature.DOCUMENTS, featureOfRoute(Feature.DOCUMENTS.routeName()))
        assertEquals("disabled/documents", Routes.disabled(Feature.DOCUMENTS.routeName()))
    }
}
