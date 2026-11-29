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
import org.junit.Assert.assertTrue
import org.junit.Before
import org.junit.Test
import uniffi.systemprompt_mobile.FeaturePhase

@OptIn(ExperimentalCoroutinesApi::class)
class HistoryViewModelTest {
    private val dispatcher: TestDispatcher = StandardTestDispatcher()
    private val store = ViewModelStore()

    @Before
    fun main() = Dispatchers.setMain(dispatcher)

    @After
    fun reset() {
        store.clear()
        Dispatchers.resetMain()
    }

    private fun model(history: FakeHistory): HistoryViewModel = ViewModelProvider.create(
        store,
        viewModelFactory { initializer { HistoryViewModel(history) } }
    )[HistoryViewModel::class]

    @Test
    fun theFirstPageIsLoadedAndTheSnapshotFollowed() = runTest(dispatcher) {
        val library = FakeHistory()
        val model = model(library)
        runCurrent()
        assertEquals(listOf("refresh"), library.actions)
        val listed = history(FeaturePhase.Content, listOf(past("ctx_0000000000000001")), hasMore = true)
        library.listener?.changed(listed)
        runCurrent()
        assertEquals(listed, model.state.value)
    }

    @Test
    fun theNextPageAndARefreshAreForwardedAndClearingCancelsTheWatch() = runTest(dispatcher) {
        val library = FakeHistory()
        val model = model(library)
        runCurrent()
        model.nextPage()
        model.refresh()
        runCurrent()
        assertEquals(listOf("refresh", "next page", "refresh"), library.actions)
        store.clear()
        assertTrue(library.watch?.cancelled == true)
    }
}
