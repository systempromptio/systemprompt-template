package io.systemprompt.mobile.feature.preferences

import androidx.lifecycle.ViewModel
import androidx.lifecycle.ViewModelProvider
import androidx.lifecycle.viewModelScope
import androidx.lifecycle.viewmodel.initializer
import androidx.lifecycle.viewmodel.viewModelFactory
import kotlinx.coroutines.CoroutineScope
import kotlinx.coroutines.Dispatchers
import kotlinx.coroutines.SupervisorJob
import kotlinx.coroutines.flow.MutableStateFlow
import kotlinx.coroutines.flow.StateFlow
import kotlinx.coroutines.flow.asStateFlow
import kotlinx.coroutines.launch
import uniffi.systemprompt_mobile.FeatureWatch
import uniffi.systemprompt_mobile.MobileException
import uniffi.systemprompt_mobile.PreferencesInterface
import uniffi.systemprompt_mobile.PreferencesListener
import uniffi.systemprompt_mobile.PreferencesSnapshot
import uniffi.systemprompt_mobile.ThemeChoice

/**
 * Holds the shared library's preferences for the signed-in session, follows its snapshot and forwards the
 * person's changes. Whether a setting was kept, and whether a sign-out is in flight, are the library's. A theme
 * the library kept is handed to the platform ([applyTheme]); a sign-out runs in [signOutScope], which outlives
 * this ViewModel, because signing out ends the session that holds it.
 */
class PreferencesViewModel(
    private val preferences: PreferencesInterface,
    private val applyTheme: (ThemeChoice) -> Unit,
    private val signOutScope: CoroutineScope = processScope
) : ViewModel() {
    private val mutable = MutableStateFlow(preferences.state())
    val state: StateFlow<PreferencesSnapshot> = mutable.asStateFlow()

    private var watch: FeatureWatch? = null

    init {
        viewModelScope.launch {
            watch = preferences.watch(
                object : PreferencesListener {
                    // Why: called on a runtime worker thread; the state is handed to the main dispatcher.
                    override fun changed(state: PreferencesSnapshot) {
                        viewModelScope.launch { mutable.value = state }
                    }
                }
            )
        }
    }

    fun setTheme(choice: ThemeChoice) {
        viewModelScope.launch {
            act { preferences.setTheme(choice) }
            val now = preferences.state()
            mutable.value = now
            if (!now.saveFailed) applyTheme(now.settings.theme)
        }
    }

    fun setNotifications(on: Boolean) {
        viewModelScope.launch {
            act { preferences.setNotifications(on) }
            mutable.value = preferences.state()
        }
    }

    fun signOut() {
        signOutScope.launch { act { preferences.signOut() } }
    }

    private suspend fun act(action: suspend () -> Unit) {
        try {
            action()
        } catch (_: MobileException) {
            // Why: a failed action is reported in the snapshot (save_failed, or the session's sign-out).
            mutable.value = preferences.state()
        }
    }

    override fun onCleared() {
        watch?.cancel()
        watch = null
    }

    companion object {
        /** The key the settings' ViewModel is kept by, in the session's scope. */
        const val KEY = "preferences"

        /** Where a sign-out runs: the process's main thread, not the session it ends. */
        private val processScope = CoroutineScope(SupervisorJob() + Dispatchers.Main.immediate)

        fun factory(
            preferences: () -> PreferencesInterface,
            applyTheme: (ThemeChoice) -> Unit
        ): ViewModelProvider.Factory = viewModelFactory {
            initializer { PreferencesViewModel(preferences(), applyTheme) }
        }
    }
}
