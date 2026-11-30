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
import kotlinx.coroutines.sync.Mutex
import kotlinx.coroutines.sync.withLock
import uniffi.systemprompt_mobile.ChatConversationInterface
import uniffi.systemprompt_mobile.ConversationListener
import uniffi.systemprompt_mobile.ConversationSnapshot
import uniffi.systemprompt_mobile.FeatureFault
import uniffi.systemprompt_mobile.FeatureWatch
import uniffi.systemprompt_mobile.MobileException

/** A conversation screen: being opened, refused at the open, or open with the library's snapshot. */
sealed interface ConversationScreen {
    data object Opening : ConversationScreen

    data class Unavailable(val failure: OpenFailure) : ConversationScreen

    data class Open(val snapshot: ConversationSnapshot) : ConversationScreen
}

/** Why a conversation could not be opened: the library's typed fault when the instance refused to read it. */
sealed interface OpenFailure {
    data object NotFound : OpenFailure

    data object Offline : OpenFailure

    data object Refused : OpenFailure

    data class Faulted(val fault: FeatureFault) : OpenFailure
}

/**
 * Holds one of the shared library's conversations for the signed-in session: opens it ([open] starts a new one
 * with an agent, or reopens one the instance holds), follows its snapshot and forwards the person's actions, one
 * at a time and in the order they were made. The stream, its resume after a reconnect or the background, the
 * assembled messages, the tool activity and the composer are the library's.
 */
class ConversationViewModel(private val open: suspend () -> ChatConversationInterface) : ViewModel() {
    private val mutable = MutableStateFlow<ConversationScreen>(ConversationScreen.Opening)
    val screen: StateFlow<ConversationScreen> = mutable.asStateFlow()

    private var conversation: ChatConversationInterface? = null
    private var watch: FeatureWatch? = null
    private val order = Mutex()

    /** Tries the open again after it failed; an open conversation is left as it is. */
    fun reopen() {
        if (conversation == null) connect()
    }

    fun edit(text: String) = forward { it.edit(text) }

    /** Recognised speech, appended to the composer by the library. */
    fun dictated(text: String) = forward { it.dictated(text) }

    /** A picked file's bytes: the library finds its size and digest, checks the limits and uploads it. */
    fun attach(name: String, mime: String, content: ByteArray) = forward { it.attach(name, mime, content) }

    fun detach(index: Int) = forward { it.detach(index.toUInt()) }

    /** Sends the composer, or sends it again after a refused send (the composer keeps what was not sent). */
    fun send() = forward { it.send() }

    /** Stops the reply that is streaming; the snapshot says stopping, then stopped or why not. */
    fun stop() = forward { it.stop() }

    /** Follows the reply again after its stream ended failed; the library does nothing otherwise. */
    fun retry() = forward { it.retry() }

    // Why: a property, not a member function, so the class keeps to detekt's function budget.
    private val connect: () -> Unit = {
        mutable.value = ConversationScreen.Opening
        viewModelScope.launch {
            try {
                val opened = open()
                conversation = opened
                mutable.value = ConversationScreen.Open(opened.state())
                watch = opened.watch(
                    object : ConversationListener {
                        // Why: called on a runtime worker thread; the state is handed to the main dispatcher.
                        override fun changed(state: ConversationSnapshot) {
                            viewModelScope.launch { mutable.value = ConversationScreen.Open(state) }
                        }
                    }
                )
            } catch (error: MobileException) {
                if (conversation == null) mutable.value = ConversationScreen.Unavailable(error.openFailure())
            }
        }
    }

    init {
        connect()
    }

    private fun forward(action: suspend (ChatConversationInterface) -> Unit) {
        val target = conversation ?: return
        viewModelScope.launch {
            order.withLock {
                try {
                    action(target)
                } catch (_: MobileException) {
                    // Why: a refused action is reported in the snapshot (the send fault, an attachment's progress,
                    // the phase); the thrown error carries nothing more to draw, so the snapshot is read again.
                    mutable.value = ConversationScreen.Open(target.state())
                }
            }
        }
    }

    override fun onCleared() {
        watch?.cancel()
        watch = null
        // Why: releasing a conversation closes its stream.
        (conversation as? AutoCloseable)?.close()
        conversation = null
    }

    companion object {
        /** The key a conversation keeps its ViewModel by in the session's scope: a new one per agent route. */
        fun keyForAgent(agent: String): String = "chat.agent.$agent"

        /** The key of a conversation reopened by its context id. */
        fun keyForContext(contextId: String): String = "chat.conversation.$contextId"

        fun factory(open: suspend () -> ChatConversationInterface): ViewModelProvider.Factory = viewModelFactory {
            initializer { ConversationViewModel(open) }
        }
    }
}

internal fun MobileException.openFailure(): OpenFailure = when (this) {
    is MobileException.Faulted -> OpenFailure.Faulted(fault)
    is MobileException.NotFound -> OpenFailure.NotFound
    is MobileException.Network -> OpenFailure.Offline
    else -> OpenFailure.Refused
}
