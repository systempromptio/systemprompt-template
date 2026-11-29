package io.systemprompt.mobile.feature.chat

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
import org.junit.Assert.assertTrue
import org.junit.Before
import org.junit.Test
import uniffi.systemprompt_mobile.FeaturePhase

@OptIn(ExperimentalCoroutinesApi::class)
class AgentsViewModelTest {
    private val dispatcher: TestDispatcher = StandardTestDispatcher()
    private val store = ViewModelStore()

    @Before
    fun main() = Dispatchers.setMain(dispatcher)

    @After
    fun reset() {
        store.clear()
        Dispatchers.resetMain()
    }

    private fun model(library: FakeDirectory): AgentsViewModel = ViewModelProvider.create(
        store,
        viewModelFactory { initializer { AgentsViewModel(library) } }
    )[AgentsViewModel::class]

    @Test
    fun theDirectoryIsFollowedAndRefreshedOnceWhenOpened() = runTest(dispatcher) {
        val library = FakeDirectory()
        val model = model(library)
        runCurrent()
        assertEquals(1, library.refreshes)
        val listed = directory(agents = listOf(agent(), agent("release-notes")))
        library.listener?.changed(listed)
        runCurrent()
        assertEquals("drawn as the library lists them", listed, model.state.value)
    }

    @Test
    fun aRefreshIsForwardedAndShownWhileItRuns() = runTest(dispatcher) {
        val library = FakeDirectory(directory(FeaturePhase.Empty))
        val model = model(library)
        runCurrent()
        model.refresh()
        assertTrue(model.refreshing.value)
        runCurrent()
        assertFalse(model.refreshing.value)
        assertEquals(2, library.refreshes)
    }

    @Test
    fun clearingTheSessionCancelsTheWatch() = runTest(dispatcher) {
        val library = FakeDirectory()
        model(library)
        runCurrent()
        store.clear()
        assertTrue(library.watch?.cancelled == true)
    }
}
