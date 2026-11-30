package io.systemprompt.mobile.feature.documents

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
import uniffi.systemprompt_mobile.FeatureFault
import uniffi.systemprompt_mobile.FeaturePhase

@OptIn(ExperimentalCoroutinesApi::class)
class DocumentViewModelsTest {
    private val dispatcher: TestDispatcher = StandardTestDispatcher()
    private val store = ViewModelStore()

    @Before
    fun main() = Dispatchers.setMain(dispatcher)

    @After
    fun reset() {
        store.clear()
        Dispatchers.resetMain()
    }

    private fun listModel(list: FakeList): DocumentListViewModel = ViewModelProvider.create(
        store,
        viewModelFactory { initializer { DocumentListViewModel(list) } }
    )[DocumentListViewModel::class]

    private fun documentModel(view: FakeDocument): DocumentViewModel = ViewModelProvider.create(
        store,
        viewModelFactory { initializer { DocumentViewModel(view) } }
    )[DocumentViewModel::class]

    @Test
    fun theListIsFollowedRefreshedOnceAndSearchedAsAsked() = runTest(dispatcher) {
        val list = FakeList()
        val model = listModel(list)
        runCurrent()
        assertEquals(listOf("refresh"), list.actions)
        model.search("plan")
        model.search(null)
        runCurrent()
        assertEquals(listOf("refresh", "search:plan", "search:null"), list.actions)
        store.clear()
        assertTrue(checkNotNull(list.watch).cancelled)
    }

    @Test
    fun aReplyIsSentWithItsParentAndTheDraftClearsOnceTheLibraryAddedIt() = runTest(dispatcher) {
        val first = comment("c1")
        val view = FakeDocument(answer = documentSnapshot(comments = listOf(first, comment("c2", "c1"))))
        val model = documentModel(view)
        runCurrent()
        assertEquals(listOf("refresh"), view.actions)
        model.reply(first)
        model.edit("  Yes, it is.  ")
        model.send()
        runCurrent()
        assertEquals("Yes, it is.", view.sent.single().body)
        assertEquals("c1", view.sent.single().parentId)
        assertEquals(CommentDraft(), model.draft.value)
    }

    @Test
    fun aRefusedCommentKeepsTheDraftAndABlankOneIsNotSent() = runTest(dispatcher) {
        val view = FakeDocument(answer = documentSnapshot(fault = FeatureFault.PolicyDenied))
        val model = documentModel(view)
        runCurrent()
        model.edit("   ")
        model.send()
        runCurrent()
        assertTrue(view.sent.isEmpty())
        model.edit("Looks right")
        model.send()
        runCurrent()
        assertEquals("Looks right", model.draft.value.body)
        assertEquals(FeaturePhase.Content, view.state().phase)
    }
}
