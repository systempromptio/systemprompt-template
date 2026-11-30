package io.systemprompt.mobile.feature.inbox

import androidx.lifecycle.ViewModel
import androidx.lifecycle.ViewModelProvider
import androidx.lifecycle.viewModelScope
import androidx.lifecycle.viewmodel.initializer
import androidx.lifecycle.viewmodel.viewModelFactory
import kotlinx.coroutines.flow.MutableStateFlow
import kotlinx.coroutines.flow.StateFlow
import kotlinx.coroutines.flow.asStateFlow
import kotlinx.coroutines.launch
import uniffi.systemprompt_mobile.Destination
import uniffi.systemprompt_mobile.FeatureWatch
import uniffi.systemprompt_mobile.InboxInterface
import uniffi.systemprompt_mobile.InboxListener
import uniffi.systemprompt_mobile.InboxSnapshot
import uniffi.systemprompt_mobile.MobileException
import uniffi.systemprompt_mobile.PushState

/**
 * Holds the shared library's inbox for the signed-in session (the feed and the screen that opens one
 * notification share it), follows its snapshot and forwards the person's actions. The feed, its order, what is
 * read, the push token's state and where a notification leads are the library's; this keeps only whether a pull
 * to refresh is running and whether the library refused the last token it was handed (a thrown refusal the
 * snapshot does not carry).
 */
class InboxViewModel(private val inbox: InboxInterface, private val tokens: PushTokenSource?) : ViewModel() {
    private val mutable = MutableStateFlow(inbox.state())
    val state: StateFlow<InboxSnapshot> = mutable.asStateFlow()

    private val refreshingNow = MutableStateFlow(false)

    /** Whether a refresh the person asked for is running (the pull-to-refresh indicator). */
    val refreshing: StateFlow<Boolean> = refreshingNow.asStateFlow()

    private val refusedNow = MutableStateFlow(false)

    /** Whether the library refused the last token the system gave as not a push token. */
    val tokenRefused: StateFlow<Boolean> = refusedNow.asStateFlow()

    /** Whether this build can obtain a push token at all (it links a provider). */
    val canRegister: Boolean get() = tokens != null

    private var watch: FeatureWatch? = null
    private var registered = false

    init {
        viewModelScope.launch {
            watch = inbox.watch(
                object : InboxListener {
                    // Why: called on a runtime worker thread; the state is handed to the main dispatcher.
                    override fun changed(state: InboxSnapshot) {
                        viewModelScope.launch { mutable.value = state }
                    }
                }
            )
            act { inbox.refresh() }
        }
    }

    /** A pull to refresh, or the retry of a failed load. */
    fun refresh() {
        viewModelScope.launch {
            refreshingNow.value = true
            act { inbox.refresh() }
            refreshingNow.value = false
        }
    }

    fun nextPage() {
        viewModelScope.launch { act { inbox.nextPage() } }
    }

    fun markAllRead() {
        viewModelScope.launch { act { inbox.markAllRead() } }
    }

    /** The feed drew [ids] unread: the instance is told they were seen (not read). */
    fun seen(ids: List<String>) {
        if (ids.isNotEmpty()) viewModelScope.launch { act { inbox.markSeen(ids) } }
    }

    /**
     * Asks the library where notification [id] leads (it reads the feed first when it does not hold it) and
     * returns that, or null when it gave no answer for this id. A notification the library placed is marked read.
     */
    suspend fun resolve(id: String): Destination? {
        act { inbox.resolve(id) }
        val destination = inbox.state().resolved?.takeIf { it.notification == id }?.destination
        if (destination != null && destination != Destination.Unknown) {
            viewModelScope.launch { act { inbox.markRead(listOf(id)) } }
        }
        return destination
    }

    /** Notifications are allowed on this phone: its token is registered once, when the library holds none. */
    fun permissionGranted() {
        if (!registered && state.value.push == PushState.Unregistered) {
            registered = true
            register()
        }
    }

    /** Obtains the token from the build's provider and hands it to the library. */
    fun register() {
        val source = tokens ?: return
        viewModelScope.launch {
            val token = source.token() ?: return@launch
            try {
                inbox.registerPushToken(token.provider, token.value)
                refusedNow.value = false
            } catch (_: MobileException.InvalidPushToken) {
                refusedNow.value = true
            } catch (_: MobileException) {
                // Why: a failed registration is reported in the snapshot's push state.
                mutable.value = inbox.state()
            }
        }
    }

    /** The person stopped notifications on this phone: the library removes the device's token. */
    fun revoke() {
        viewModelScope.launch { act { inbox.revokePushToken() } }
    }

    private suspend fun act(action: suspend () -> Unit) {
        try {
            action()
        } catch (_: MobileException) {
            // Why: a failed action is reported in the snapshot (its phase, or the action fault); the thrown error
            // carries nothing more to draw, so the snapshot is read again.
            mutable.value = inbox.state()
        }
    }

    override fun onCleared() {
        watch?.cancel()
        watch = null
    }

    companion object {
        /** The key the inbox screens share their ViewModel by, in the session's scope. */
        const val KEY = "inbox"

        fun factory(inbox: InboxInterface, tokens: PushTokenSource?): ViewModelProvider.Factory = viewModelFactory {
            initializer { InboxViewModel(inbox, tokens) }
        }
    }
}
