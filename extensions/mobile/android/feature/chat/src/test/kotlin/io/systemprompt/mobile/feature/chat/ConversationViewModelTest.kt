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
import uniffi.systemprompt_mobile.ChatConversationInterface
import uniffi.systemprompt_mobile.FeatureFault
import uniffi.systemprompt_mobile.FeaturePhase
import uniffi.systemprompt_mobile.MobileException
import uniffi.systemprompt_mobile.StreamPhase

@OptIn(ExperimentalCoroutinesApi::class)
class ConversationViewModelTest {
    private val dispatcher: TestDispatcher = StandardTestDispatcher()
    private val store = ViewModelStore()

    @Before
    fun main() = Dispatchers.setMain(dispatcher)

    @After
    fun reset() {
        store.clear()
        Dispatchers.resetMain()
    }

    private fun model(open: suspend () -> ChatConversationInterface): ConversationViewModel = ViewModelProvider.create(
        store,
        viewModelFactory { initializer { ConversationViewModel(open) } }
    )[ConversationViewModel::class]

    @Test
    fun theConversationIsOpenedAndItsSnapshotFollowedAsTheLibraryReportsIt() = runTest(dispatcher) {
        val library = FakeConversation()
        val model = model { library }
        assertEquals(ConversationScreen.Opening, model.screen.value)
        runCurrent()
        val streaming = conversation(FeaturePhase.Content, listOf(reply("Reading", complete = false)), StreamPhase.Live)
        library.listener?.changed(streaming)
        runCurrent()
        assertEquals(ConversationScreen.Open(streaming), model.screen.value)
    }

    @Test
    fun aFailedOpenIsDrawnWithWhyAndReopenTriesAgain() = runTest(dispatcher) {
        var attempts = 0
        val library = FakeConversation()
        val model = model {
            attempts += 1
            if (attempts == 1) throw MobileException.NotFound() else library
        }
        runCurrent()
        assertEquals(ConversationScreen.Unavailable(OpenFailure.NotFound), model.screen.value)
        model.reopen()
        runCurrent()
        assertEquals(2, attempts)
        assertTrue(model.screen.value is ConversationScreen.Open)
        model.reopen()
        runCurrent()
        assertEquals("an open conversation is not opened again", 2, attempts)
    }

    @Test
    fun actionsAreForwardedOneAtATimeInTheOrderTheyWereMade() = runTest(dispatcher) {
        val library = FakeConversation()
        val model = model { library }
        runCurrent()
        model.edit("Tidy")
        model.edit("Tidy the docs")
        model.dictated(" now")
        model.attach("notes.txt", "text/plain", "notes".toByteArray())
        model.detach(0)
        model.send()
        model.stop()
        model.retry()
        model.send()
        runCurrent()
        assertEquals(
            listOf(
                "edit Tidy",
                "edit Tidy the docs",
                "dictated  now",
                "attach notes.txt text/plain 5",
                "detach 0",
                "send",
                "stop",
                "retry",
                "send"
            ),
            library.actions
        )
    }

    @Test
    fun anOpenTheInstanceRefusedIsDrawnWithItsTypedFault() = runTest(dispatcher) {
        val fault = FeatureFault.Forbidden("session_forbidden")
        val model = model { throw MobileException.Faulted(fault) }
        runCurrent()
        assertEquals(ConversationScreen.Unavailable(OpenFailure.Faulted(fault)), model.screen.value)
    }

    @Test
    fun nothingIsForwardedBeforeTheConversationIsOpen() = runTest(dispatcher) {
        val model = model { throw MobileException.Network() }
        runCurrent()
        model.send()
        runCurrent()
        assertEquals(ConversationScreen.Unavailable(OpenFailure.Offline), model.screen.value)
    }

    @Test
    fun clearingTheSessionCancelsTheWatch() = runTest(dispatcher) {
        val library = FakeConversation()
        model { library }
        runCurrent()
        store.clear()
        assertTrue(library.watch?.cancelled == true)
    }
}
