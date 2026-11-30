package io.systemprompt.mobile.feature.chat

import androidx.lifecycle.ViewModel
import androidx.lifecycle.ViewModelProvider
import androidx.lifecycle.viewModelScope
import androidx.lifecycle.viewmodel.initializer
import androidx.lifecycle.viewmodel.viewModelFactory
import kotlinx.coroutines.flow.MutableStateFlow
import kotlinx.coroutines.flow.StateFlow
import kotlinx.coroutines.flow.asStateFlow
import kotlinx.coroutines.launch
import uniffi.systemprompt_mobile.ChatHistoryInterface
import uniffi.systemprompt_mobile.ChatHistoryListener
import uniffi.systemprompt_mobile.ChatHistorySnapshot
import uniffi.systemprompt_mobile.FeatureWatch
import uniffi.systemprompt_mobile.MobileException

/**
 * Holds the shared library's chat history for the signed-in session: follows its snapshot, loads the first page,
 * and forwards a refresh and the next page. The order (newest first) and the paging are the library's.
 */
class HistoryViewModel(private val history: ChatHistoryInterface) : ViewModel() {
    private val mutable = MutableStateFlow(history.state())
    val state: StateFlow<ChatHistorySnapshot> = mutable.asStateFlow()

    private var watch: FeatureWatch? = null

    init {
        viewModelScope.launch {
            act {
                watch = history.watch(
                    object : ChatHistoryListener {
                        // Why: called on a runtime worker thread; the state is handed to the main dispatcher.
                        override fun changed(state: ChatHistorySnapshot) {
                            viewModelScope.launch { mutable.value = state }
                        }
                    }
                )
            }
            act { history.refresh() }
        }
    }

    /** The top bar's refresh, or the retry of a failed or stale load. */
    fun refresh() {
        viewModelScope.launch { act { history.refresh() } }
    }

    /** The next page of older conversations, when the snapshot says there is one. */
    fun nextPage() {
        viewModelScope.launch { act { history.nextPage() } }
    }

    private suspend fun act(action: suspend () -> Unit) {
        try {
            action()
        } catch (_: MobileException) {
            // Why: a failed load is reported in the snapshot's phase; the thrown error carries nothing more to draw.
            mutable.value = history.state()
        }
    }

    override fun onCleared() {
        watch?.cancel()
        watch = null
        (history as? AutoCloseable)?.close()
    }

    companion object {
        /** The key the history keeps its ViewModel by, in the session's scope. */
        const val KEY = "chat.history"

        /** [history] is asked for only when the ViewModel is first made. */
        fun factory(history: () -> ChatHistoryInterface): ViewModelProvider.Factory = viewModelFactory {
            initializer { HistoryViewModel(history()) }
        }
    }
}
