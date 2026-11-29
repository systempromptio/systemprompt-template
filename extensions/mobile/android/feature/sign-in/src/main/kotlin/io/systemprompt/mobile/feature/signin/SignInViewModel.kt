package io.systemprompt.mobile.feature.signin

import androidx.lifecycle.ViewModel
import androidx.lifecycle.ViewModelProvider
import androidx.lifecycle.viewModelScope
import androidx.lifecycle.viewmodel.initializer
import androidx.lifecycle.viewmodel.viewModelFactory
import kotlinx.coroutines.flow.MutableStateFlow
import kotlinx.coroutines.flow.StateFlow
import kotlinx.coroutines.flow.asStateFlow
import kotlinx.coroutines.flow.update
import kotlinx.coroutines.launch
import uniffi.systemprompt_mobile.FeatureWatch
import uniffi.systemprompt_mobile.MobileException
import uniffi.systemprompt_mobile.SignInInterface
import uniffi.systemprompt_mobile.SignInListener
import uniffi.systemprompt_mobile.SignInPath
import uniffi.systemprompt_mobile.SignInSnapshot

/**
 * What the sign-in screens draw: the shared library's sign-in snapshot as it last reported it, whether the
 * app is restoring a sealed credential (so no sign-in screen flashes), and the error an action threw, which the
 * library reports outside its snapshot (a refused plain-HTTP address, an internal error).
 */
data class SignInUiState(
    val snapshot: SignInSnapshot,
    val restoring: Boolean = false,
    val actionFault: ActionFault? = null,
    val entered: String? = null
)

/** An error an action threw instead of reporting it in the snapshot. */
sealed interface ActionFault {
    data object CleartextRefused : ActionFault

    data object ManagedLock : ActionFault

    data class Internal(val correlationId: String) : ActionFault

    data object Unexpected : ActionFault
}

/** The action fault each error of the shared library is drawn as. */
fun MobileException.toActionFault(): ActionFault = when (this) {
    is MobileException.CleartextRefused -> ActionFault.CleartextRefused
    is MobileException.ManagedLock -> ActionFault.ManagedLock
    is MobileException.Internal -> ActionFault.Internal(correlationId)
    else -> ActionFault.Unexpected
}

/**
 * Holds the shared library's SignIn, follows its state and forwards the person's actions. It decides nothing:
 * discovery, the exchange, the sealed credential and every fault are the library's.
 */
class SignInViewModel(private val signIn: SignInInterface) : ViewModel() {
    private val mutable = MutableStateFlow(SignInUiState(snapshot = signIn.state()))
    val state: StateFlow<SignInUiState> = mutable.asStateFlow()
    private var watch: FeatureWatch? = null

    init {
        viewModelScope.launch {
            watch = signIn.watch(
                object : SignInListener {
                    // Why: the library calls this on a runtime worker thread; the state is handed to the main
                    // dispatcher, where the screens read it, and the callback returns at once.
                    override fun changed(state: SignInSnapshot) {
                        viewModelScope.launch { mutable.update { it.copy(snapshot = state) } }
                    }
                }
            )
        }
    }

    /** Opens the sealed credential kept for [address]; until it answers the app draws no sign-in screen. */
    fun restore(address: String) {
        mutable.update { it.copy(restoring = true) }
        act({ signIn.restore(address) }) { mutable.update { it.copy(restoring = false) } }
    }

    fun enterAddress(address: String) {
        entered(address)
        act({ signIn.enterAddress(address) })
    }

    /** The address last entered, kept in the field while the library works on it or reports why it failed. */
    fun entered(address: String) = mutable.update { it.copy(entered = address) }

    /** Draws an error a sequence of actions run outside this ViewModel threw (the debug launch arguments). */
    fun report(error: MobileException) = mutable.update { it.copy(actionFault = error.toActionFault()) }

    fun choosePath(path: SignInPath) = act({ signIn.choosePath(path) })

    fun pairingCode(code: String) = act({ signIn.pairingCode(code) })

    fun browserRedirect(redirect: String) = act({ signIn.browserRedirect(redirect) })

    fun back() = act({ signIn.back() })

    private fun act(action: suspend () -> Unit, after: () -> Unit = {}) {
        mutable.update { it.copy(actionFault = null) }
        viewModelScope.launch {
            try {
                action()
            } catch (error: MobileException) {
                mutable.update { it.copy(actionFault = error.toActionFault()) }
            } finally {
                mutable.update { it.copy(snapshot = signIn.state()) }
                after()
            }
        }
    }

    override fun onCleared() {
        watch?.cancel()
        watch = null
    }

    companion object {
        fun factory(signIn: SignInInterface): ViewModelProvider.Factory = viewModelFactory {
            initializer { SignInViewModel(signIn) }
        }
    }
}
