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
import uniffi.systemprompt_mobile.AgentDirectoryInterface
import uniffi.systemprompt_mobile.AgentDirectoryListener
import uniffi.systemprompt_mobile.AgentDirectorySnapshot
import uniffi.systemprompt_mobile.FeatureWatch
import uniffi.systemprompt_mobile.MobileException

/**
 * Holds the shared library's agent directory for the signed-in session, follows its snapshot and forwards a
 * refresh. Which agents are listed, and in what order, is the library's; this keeps only whether a refresh the
 * person asked for is running.
 */
class AgentsViewModel(private val directory: AgentDirectoryInterface) : ViewModel() {
    private val mutable = MutableStateFlow(directory.state())
    val state: StateFlow<AgentDirectorySnapshot> = mutable.asStateFlow()

    private val refreshingNow = MutableStateFlow(false)

    /** Whether a refresh the person asked for is running (the pull-to-refresh indicator). */
    val refreshing: StateFlow<Boolean> = refreshingNow.asStateFlow()

    private var watch: FeatureWatch? = null

    init {
        viewModelScope.launch {
            act {
                watch = directory.watch(
                    object : AgentDirectoryListener {
                        // Why: called on a runtime worker thread; the state is handed to the main dispatcher.
                        override fun changed(state: AgentDirectorySnapshot) {
                            viewModelScope.launch { mutable.value = state }
                        }
                    }
                )
            }
            act { directory.refresh() }
        }
    }

    /** A pull to refresh, the top bar's refresh, or the retry of a failed load. */
    fun refresh() {
        viewModelScope.launch {
            refreshingNow.value = true
            act { directory.refresh() }
            refreshingNow.value = false
        }
    }

    private suspend fun act(action: suspend () -> Unit) {
        try {
            action()
        } catch (_: MobileException) {
            // Why: a failed refresh is reported in the snapshot's phase; the thrown error carries nothing more to
            // draw, so the snapshot is read again.
            mutable.value = directory.state()
        }
    }

    override fun onCleared() {
        watch?.cancel()
        watch = null
        (directory as? AutoCloseable)?.close()
    }

    companion object {
        /** The key the agents screen keeps its ViewModel by, in the session's scope. */
        const val KEY = "chat.agents"

        /** [directory] is asked for only when the ViewModel is first made. */
        fun factory(directory: () -> AgentDirectoryInterface): ViewModelProvider.Factory = viewModelFactory {
            initializer { AgentsViewModel(directory()) }
        }
    }
}
