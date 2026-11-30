package io.systemprompt.mobile.feature.documents

import androidx.lifecycle.ViewModel
import androidx.lifecycle.ViewModelProvider
import androidx.lifecycle.viewModelScope
import androidx.lifecycle.viewmodel.initializer
import androidx.lifecycle.viewmodel.viewModelFactory
import kotlinx.coroutines.flow.MutableStateFlow
import kotlinx.coroutines.flow.StateFlow
import kotlinx.coroutines.flow.asStateFlow
import kotlinx.coroutines.launch
import uniffi.systemprompt_mobile.DocumentListInterface
import uniffi.systemprompt_mobile.DocumentListListener
import uniffi.systemprompt_mobile.DocumentListSnapshot
import uniffi.systemprompt_mobile.FeatureWatch
import uniffi.systemprompt_mobile.MobileException

/**
 * Holds the shared library's document list for the signed-in session, follows its snapshot and forwards the
 * person's refreshes, searches and requests for the next page. What is listed, matched and in what order is the
 * library's; this keeps only whether a pull to refresh is running.
 */
class DocumentListViewModel(private val list: DocumentListInterface) : ViewModel() {
    private val mutable = MutableStateFlow(list.state())
    val state: StateFlow<DocumentListSnapshot> = mutable.asStateFlow()

    private val refreshingNow = MutableStateFlow(false)

    /** Whether a refresh the person asked for is running (the pull-to-refresh indicator). */
    val refreshing: StateFlow<Boolean> = refreshingNow.asStateFlow()

    private var watch: FeatureWatch? = null

    init {
        viewModelScope.launch {
            watch = list.watch(
                object : DocumentListListener {
                    // Why: called on a runtime worker thread; the state is handed to the main dispatcher.
                    override fun changed(state: DocumentListSnapshot) {
                        viewModelScope.launch { mutable.value = state }
                    }
                }
            )
            act { list.refresh() }
        }
    }

    /** A pull to refresh, or the retry of a failed load. */
    fun refresh() {
        viewModelScope.launch {
            refreshingNow.value = true
            act { list.refresh() }
            refreshingNow.value = false
        }
    }

    /** Matches documents by name; null or blank lists everything again (the library treats blank as none). */
    fun search(query: String?) {
        viewModelScope.launch { act { list.search(query) } }
    }

    /** Reads the listing's next page onto it; the library knows whether there is one. */
    fun nextPage() {
        viewModelScope.launch { act { list.nextPage() } }
    }

    private suspend fun act(action: suspend () -> Unit) {
        try {
            action()
        } catch (_: MobileException) {
            // Why: a failed action is reported in the snapshot's phase; the thrown error carries nothing more.
            mutable.value = list.state()
        }
    }

    override fun onCleared() {
        watch?.cancel()
        watch = null
    }

    companion object {
        /** The key the list's ViewModel is kept by, in the session's scope. */
        const val KEY = "documents.list"

        fun factory(list: () -> DocumentListInterface): ViewModelProvider.Factory = viewModelFactory {
            initializer { DocumentListViewModel(list()) }
        }
    }
}
