package io.systemprompt.mobile.feature.home

import androidx.lifecycle.ViewModel
import androidx.lifecycle.ViewModelProvider
import androidx.lifecycle.viewModelScope
import androidx.lifecycle.viewmodel.initializer
import androidx.lifecycle.viewmodel.viewModelFactory
import kotlinx.coroutines.flow.MutableStateFlow
import kotlinx.coroutines.flow.StateFlow
import kotlinx.coroutines.flow.asStateFlow
import kotlinx.coroutines.launch
import uniffi.systemprompt_mobile.FeatureWatch
import uniffi.systemprompt_mobile.HomeInterface
import uniffi.systemprompt_mobile.HomeListener
import uniffi.systemprompt_mobile.HomeSnapshot
import uniffi.systemprompt_mobile.MobileException

/**
 * Holds the shared library's Home, follows its snapshot and forwards a refresh. What home holds, and when a
 * part is loaded, empty or stale, is the library's.
 */
class HomeViewModel(private val home: HomeInterface) : ViewModel() {
    private val mutable = MutableStateFlow(home.state())
    val state: StateFlow<HomeSnapshot> = mutable.asStateFlow()
    private var watch: FeatureWatch? = null

    init {
        viewModelScope.launch {
            watch = home.watch(
                object : HomeListener {
                    // Why: called on a runtime worker thread; the state is handed to the main dispatcher.
                    override fun changed(state: HomeSnapshot) {
                        viewModelScope.launch { mutable.value = state }
                    }
                }
            )
            refresh()
        }
    }

    fun refresh() {
        viewModelScope.launch {
            try {
                home.refresh()
            } catch (_: MobileException) {
                // Why: a refresh that fails is reported in the snapshot's phase (stale or error); the thrown
                // error carries nothing more to draw, so the snapshot is read again.
                mutable.value = home.state()
            }
        }
    }

    override fun onCleared() {
        watch?.cancel()
        watch = null
    }

    companion object {
        fun factory(home: HomeInterface): ViewModelProvider.Factory = viewModelFactory {
            initializer { HomeViewModel(home) }
        }
    }
}
