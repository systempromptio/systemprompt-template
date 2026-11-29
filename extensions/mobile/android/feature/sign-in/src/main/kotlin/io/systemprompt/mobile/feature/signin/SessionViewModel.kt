package io.systemprompt.mobile.feature.signin

import androidx.lifecycle.ViewModel
import androidx.lifecycle.ViewModelProvider
import androidx.lifecycle.viewModelScope
import androidx.lifecycle.viewmodel.initializer
import androidx.lifecycle.viewmodel.viewModelFactory
import kotlinx.coroutines.CoroutineScope
import kotlinx.coroutines.flow.MutableStateFlow
import kotlinx.coroutines.flow.StateFlow
import kotlinx.coroutines.flow.asStateFlow
import kotlinx.coroutines.flow.update
import kotlinx.coroutines.launch
import uniffi.systemprompt_mobile.FeatureWatch
import uniffi.systemprompt_mobile.MobileException
import uniffi.systemprompt_mobile.SessionInterface
import uniffi.systemprompt_mobile.SessionListener
import uniffi.systemprompt_mobile.SessionSnapshot

/** What the key-trust and sync screens draw: the session's snapshot and the error an action threw. */
data class SessionUiState(val snapshot: SessionSnapshot, val actionFault: ActionFault? = null)

/**
 * Holds the shared library's Session, follows its state and forwards the key decision, a sync and sign-out.
 * The pin, the manifest check and the policy are the library's.
 */
class SessionViewModel(
    private val session: SessionInterface,
    private val signOutScope: CoroutineScope? = null
) : ViewModel() {
    private val mutable = MutableStateFlow(SessionUiState(snapshot = session.state()))
    val state: StateFlow<SessionUiState> = mutable.asStateFlow()
    private var watch: FeatureWatch? = null

    init {
        viewModelScope.launch {
            watch = session.watch(
                object : SessionListener {
                    // Why: called on a runtime worker thread; the state is handed to the main dispatcher.
                    override fun changed(state: SessionSnapshot) {
                        viewModelScope.launch { mutable.update { it.copy(snapshot = state) } }
                    }
                }
            )
        }
    }

    fun acceptKey() = act { session.acceptKey() }

    fun acceptChangedKey() = act { session.acceptChangedKey() }

    fun sync() = act { session.sync() }

    /**
     * Signs out in [signOutScope] when one is given: signing out ends the session this ViewModel belongs to,
     * which clears it, and the sign-out must not be cancelled with it.
     */
    fun signOut() = act(signOutScope ?: viewModelScope) { session.signOut() }

    private fun act(scope: CoroutineScope = viewModelScope, action: suspend () -> Unit) {
        mutable.update { it.copy(actionFault = null) }
        scope.launch {
            try {
                action()
            } catch (error: MobileException) {
                mutable.update { it.copy(actionFault = error.toActionFault()) }
            } finally {
                mutable.update { it.copy(snapshot = session.state()) }
            }
        }
    }

    override fun onCleared() {
        watch?.cancel()
        watch = null
    }

    companion object {
        fun factory(session: SessionInterface, signOutScope: CoroutineScope? = null): ViewModelProvider.Factory =
            viewModelFactory {
                initializer { SessionViewModel(session, signOutScope) }
            }
    }
}
