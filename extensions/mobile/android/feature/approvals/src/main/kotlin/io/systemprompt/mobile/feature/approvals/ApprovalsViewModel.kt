package io.systemprompt.mobile.feature.approvals

import androidx.lifecycle.ViewModel
import androidx.lifecycle.ViewModelProvider
import androidx.lifecycle.viewModelScope
import androidx.lifecycle.viewmodel.initializer
import androidx.lifecycle.viewmodel.viewModelFactory
import kotlinx.coroutines.CompletableDeferred
import kotlinx.coroutines.delay
import kotlinx.coroutines.flow.MutableStateFlow
import kotlinx.coroutines.flow.StateFlow
import kotlinx.coroutines.flow.asStateFlow
import kotlinx.coroutines.flow.update
import kotlinx.coroutines.isActive
import kotlinx.coroutines.launch
import uniffi.systemprompt_mobile.ApprovalDecision
import uniffi.systemprompt_mobile.ApprovalsInterface
import uniffi.systemprompt_mobile.ApprovalsListener
import uniffi.systemprompt_mobile.ApprovalsSnapshot
import uniffi.systemprompt_mobile.FeatureWatch
import uniffi.systemprompt_mobile.MobileException

/**
 * Holds the shared library's approval queue for the signed-in session (both approvals screens share it), follows
 * its snapshot and forwards the person's actions. Which calls are pending, decided, in flight or refused, and in
 * what order, is the library's; this keeps only what the screens started: the calls it was asked to open, and
 * whether a pull to refresh is running.
 */
class ApprovalsViewModel(private val approvals: ApprovalsInterface, private val tickMillis: Long = TICK_MILLIS) :
    ViewModel() {
    private val mutable = MutableStateFlow(approvals.state())
    val state: StateFlow<ApprovalsSnapshot> = mutable.asStateFlow()

    private val openedCalls = MutableStateFlow<Set<String>>(emptySet())

    /** The calls whose open has been answered (found, or its fault reported in the snapshot). */
    val opened: StateFlow<Set<String>> = openedCalls.asStateFlow()

    private val refreshingNow = MutableStateFlow(false)

    /** Whether a refresh the person asked for is running (the pull-to-refresh indicator). */
    val refreshing: StateFlow<Boolean> = refreshingNow.asStateFlow()

    private var watch: FeatureWatch? = null
    private val loaded = CompletableDeferred<Unit>()

    init {
        viewModelScope.launch {
            watch = approvals.watch(
                object : ApprovalsListener {
                    // Why: called on a runtime worker thread; the state is handed to the main dispatcher.
                    override fun changed(state: ApprovalsSnapshot) {
                        viewModelScope.launch { mutable.value = state }
                    }
                }
            )
            act { approvals.refresh() }
            loaded.complete(Unit)
        }
        viewModelScope.launch {
            // Why: the library reports a pending call whose expiry has passed only when told the time moved on.
            while (isActive) {
                delay(tickMillis)
                act { approvals.tick() }
            }
        }
    }

    /** A pull to refresh, or the retry of a failed load. */
    fun refresh() {
        viewModelScope.launch {
            refreshingNow.value = true
            act { approvals.refresh() }
            refreshingNow.value = false
        }
    }

    /**
     * Asks the instance for [callId] (a notification's, a deep link's, or a row's), each time its screen is shown.
     * Sent after the first refresh has been answered: the library's refresh replaces the pending list with the
     * instance's, which leaves out a call already decided elsewhere or expired, so an open answered before it
     * would be dropped.
     */
    fun open(callId: String) {
        openedCalls.update { it - callId }
        viewModelScope.launch {
            loaded.await()
            act { approvals.open(callId) }
            openedCalls.update { it + callId }
        }
    }

    fun decide(callId: String, decision: ApprovalDecision) {
        viewModelScope.launch { act { approvals.decide(callId, decision) } }
    }

    private suspend fun act(action: suspend () -> Unit) {
        try {
            action()
        } catch (_: MobileException) {
            // Why: a failed action is reported in the snapshot (its phase, or the decision's fault); the thrown
            // error carries nothing more to draw, so the snapshot is read again.
            mutable.value = approvals.state()
        }
    }

    override fun onCleared() {
        watch?.cancel()
        watch = null
    }

    companion object {
        /** How often the library is told the time moved on, so an expired request is shown as expired. */
        const val TICK_MILLIS = 5_000L

        /** The key the approvals screens share their ViewModel by, in the session's scope. */
        const val KEY = "approvals"

        fun factory(approvals: ApprovalsInterface): ViewModelProvider.Factory = viewModelFactory {
            initializer { ApprovalsViewModel(approvals) }
        }
    }
}
