package io.systemprompt.mobile.feature.runs

import androidx.lifecycle.ViewModel
import androidx.lifecycle.ViewModelProvider
import androidx.lifecycle.viewModelScope
import androidx.lifecycle.viewmodel.initializer
import androidx.lifecycle.viewmodel.viewModelFactory
import kotlinx.coroutines.flow.MutableStateFlow
import kotlinx.coroutines.flow.StateFlow
import kotlinx.coroutines.flow.asStateFlow
import kotlinx.coroutines.launch
import uniffi.systemprompt_mobile.CreateScheduleRequest
import uniffi.systemprompt_mobile.FeatureWatch
import uniffi.systemprompt_mobile.MobileException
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
import uniffi.systemprompt_mobile.StartRemoteSessionRequest

/**
 * Why the library refused a request before sending it: the workspace's repository address carries a user name
 * or password (MobileException.InvalidAddress). Every other outcome is in the machine's snapshot.
 */
enum class RequestRefusal { AddressHasCredentials }

private fun refusalOf(error: MobileException): RequestRefusal? =
    if (error is MobileException.InvalidAddress) RequestRefusal.AddressHasCredentials else null

/**
 * Holds the library's RunList (runs.list and runs.start draw it): follows its snapshot and forwards a refresh,
 * a filter, the next page and a start. Which runs a filter yields, and whether a start may be sent, is the
 * library's.
 */
class RunListViewModel(private val list: RunListInterface) : ViewModel() {
    private val mutable = MutableStateFlow(list.state())
    val state: StateFlow<RunListSnapshot> = mutable.asStateFlow()
    private val refused = MutableStateFlow<RequestRefusal?>(null)
    val refusal: StateFlow<RequestRefusal?> = refused.asStateFlow()
    private var watch: FeatureWatch? = null

    init {
        viewModelScope.launch {
            watch = list.watch(
                object : RunListListener {
                    // Why: called on a runtime worker thread; the state is handed to the main dispatcher.
                    override fun changed(state: RunListSnapshot) {
                        viewModelScope.launch { mutable.value = state }
                    }
                }
            )
            act { list.refresh() }
        }
    }

    fun refresh() = launchAct { list.refresh() }

    fun setFilter(filter: RunFilter) = launchAct { list.setFilter(filter) }

    fun nextPage() = launchAct { list.nextPage() }

    fun start(request: StartRemoteSessionRequest) {
        refused.value = null
        launchAct { list.start(request) }
    }

    private fun launchAct(action: suspend () -> Unit) {
        viewModelScope.launch { act(action) }
    }

    private suspend fun act(action: suspend () -> Unit) {
        try {
            action()
        } catch (error: MobileException) {
            // Why: a failed action is reported in the snapshot (its phase or its start outcome); only a request
            // the library refused before sending carries something of its own to draw.
            refused.value = refusalOf(error)
            mutable.value = list.state()
        }
    }

    override fun onCleared() {
        watch?.cancel()
        watch = null
    }

    companion object {
        /** The one key runs.list and runs.start share, so a start is reported on the list that sent it. */
        const val KEY = "runs.list"

        fun factory(list: () -> RunListInterface): ViewModelProvider.Factory = viewModelFactory {
            initializer { RunListViewModel(list()) }
        }
    }
}

/** Where a run's detail is: being opened, refused at opening, or followed. */
sealed interface RunOpening {
    data object Opening : RunOpening

    data class Refused(val error: MobileException) : RunOpening

    data class Open(val snapshot: RunDetailSnapshot) : RunOpening
}

/**
 * Opens one run with the library (Runs.open) and follows its RunDetail: the events, the stream's phase, the
 * outputs, a cancel and a steer. The stream is the library's; releasing this closes it.
 */
class RunDetailViewModel(private val open: suspend () -> RunDetailInterface) : ViewModel() {
    private val mutable = MutableStateFlow<RunOpening>(RunOpening.Opening)
    val state: StateFlow<RunOpening> = mutable.asStateFlow()
    private var detail: RunDetailInterface? = null
    private var watch: FeatureWatch? = null

    init {
        reopen()
    }

    /** Opens the run again after the library refused to open it. */
    fun reopen() {
        if (detail != null) return
        mutable.value = RunOpening.Opening
        viewModelScope.launch {
            val opened = try {
                open()
            } catch (error: MobileException) {
                mutable.value = RunOpening.Refused(error)
                return@launch
            }
            detail = opened
            mutable.value = RunOpening.Open(opened.state())
            watch = opened.watch(
                object : RunDetailListener {
                    // Why: called on a runtime worker thread; the state is handed to the main dispatcher.
                    override fun changed(state: RunDetailSnapshot) {
                        viewModelScope.launch { mutable.value = RunOpening.Open(state) }
                    }
                }
            )
        }
    }

    fun refresh() = act { it.refresh() }

    fun cancel() = act { it.cancel() }

    fun steer(text: String) = act { it.steer(text) }

    private fun act(action: suspend (RunDetailInterface) -> Unit) {
        val opened = detail ?: return
        viewModelScope.launch {
            try {
                action(opened)
            } catch (_: MobileException) {
                // Why: a failed action is reported in the snapshot (its phase or control_fault).
                mutable.value = RunOpening.Open(opened.state())
            }
        }
    }

    override fun onCleared() {
        watch?.cancel()
        watch = null
        detail = null
    }

    companion object {
        fun key(contextId: String): String = "runs.run.$contextId"

        fun factory(open: suspend () -> RunDetailInterface): ViewModelProvider.Factory = viewModelFactory {
            initializer { RunDetailViewModel(open) }
        }
    }
}

/** Holds the library's RunSchedules (runs.schedules): follows it and forwards create, pause, resume, run now. */
class RunSchedulesViewModel(private val schedules: RunSchedulesInterface) : ViewModel() {
    private val mutable = MutableStateFlow(schedules.state())
    val state: StateFlow<RunSchedulesSnapshot> = mutable.asStateFlow()
    private val refused = MutableStateFlow<RequestRefusal?>(null)
    val refusal: StateFlow<RequestRefusal?> = refused.asStateFlow()
    private var watch: FeatureWatch? = null

    init {
        viewModelScope.launch {
            watch = schedules.watch(
                object : RunSchedulesListener {
                    // Why: called on a runtime worker thread; the state is handed to the main dispatcher.
                    override fun changed(state: RunSchedulesSnapshot) {
                        viewModelScope.launch { mutable.value = state }
                    }
                }
            )
            act { schedules.refresh() }
        }
    }

    fun refresh() = launchAct { schedules.refresh() }

    fun create(request: CreateScheduleRequest) {
        refused.value = null
        launchAct { schedules.create(request) }
    }

    fun pause(id: String) = launchAct { schedules.pause(id) }

    fun resume(id: String) = launchAct { schedules.resume(id) }

    fun runNow(id: String) = launchAct { schedules.runNow(id) }

    private fun launchAct(action: suspend () -> Unit) {
        viewModelScope.launch { act(action) }
    }

    private suspend fun act(action: suspend () -> Unit) {
        try {
            action()
        } catch (error: MobileException) {
            // Why: as on the run list, only a request refused before sending has something of its own to draw.
            refused.value = refusalOf(error)
            mutable.value = schedules.state()
        }
    }

    override fun onCleared() {
        watch?.cancel()
        watch = null
    }

    companion object {
        const val KEY = "runs.schedules"

        fun factory(schedules: () -> RunSchedulesInterface): ViewModelProvider.Factory = viewModelFactory {
            initializer { RunSchedulesViewModel(schedules()) }
        }
    }
}
