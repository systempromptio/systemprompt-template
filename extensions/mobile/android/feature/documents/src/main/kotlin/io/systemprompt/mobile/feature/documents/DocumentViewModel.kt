package io.systemprompt.mobile.feature.documents

import androidx.lifecycle.ViewModel
import androidx.lifecycle.ViewModelProvider
import androidx.lifecycle.viewModelScope
import androidx.lifecycle.viewmodel.initializer
import androidx.lifecycle.viewmodel.viewModelFactory
import kotlinx.coroutines.flow.MutableStateFlow
import kotlinx.coroutines.flow.StateFlow
import kotlinx.coroutines.flow.asStateFlow
import kotlinx.coroutines.launch
import uniffi.systemprompt_mobile.CommentRequest
import uniffi.systemprompt_mobile.DocumentListener
import uniffi.systemprompt_mobile.DocumentSnapshot
import uniffi.systemprompt_mobile.DocumentViewInterface
import uniffi.systemprompt_mobile.DriveComment
import uniffi.systemprompt_mobile.FeatureWatch
import uniffi.systemprompt_mobile.MobileException

/**
 * Holds one document of the shared library (its detail and comment thread), follows its snapshot and forwards
 * the person's refreshes and comments. The thread, its order, whether a comment is in flight and why one failed
 * are the library's; this keeps the comment being written, which is cleared once the library has added it.
 */
class DocumentViewModel(private val view: DocumentViewInterface) : ViewModel() {
    private val mutable = MutableStateFlow(view.state())
    val state: StateFlow<DocumentSnapshot> = mutable.asStateFlow()

    private val drafting = MutableStateFlow(CommentDraft())

    /** The comment being written and the comment it answers. */
    val draft: StateFlow<CommentDraft> = drafting.asStateFlow()

    private var watch: FeatureWatch? = null

    init {
        viewModelScope.launch {
            watch = view.watch(
                object : DocumentListener {
                    // Why: called on a runtime worker thread; the state is handed to the main dispatcher.
                    override fun changed(state: DocumentSnapshot) {
                        viewModelScope.launch { mutable.value = state }
                    }
                }
            )
            act { view.refresh() }
        }
    }

    fun refresh() {
        viewModelScope.launch { act { view.refresh() } }
    }

    fun edit(body: String) {
        drafting.value = drafting.value.copy(body = body)
    }

    fun reply(comment: DriveComment) {
        drafting.value = drafting.value.copy(replyTo = comment)
    }

    fun cancelReply() {
        drafting.value = drafting.value.copy(replyTo = null)
    }

    /** Sends the draft; the library sends one comment at a time and reports a refusal as the comment's fault. */
    fun send() {
        val draft = drafting.value
        if (draft.body.isBlank()) return
        val request = CommentRequest(
            body = draft.body.trim(),
            anchor = null,
            parentId = draft.replyTo?.id,
            mentionOptions = emptyList()
        )
        viewModelScope.launch {
            act { view.comment(request) }
            val after = view.state()
            val added = !after.commenting && after.commentFault == null
            if (added && drafting.value == draft) drafting.value = CommentDraft()
        }
    }

    private suspend fun act(action: suspend () -> Unit) {
        try {
            action()
        } catch (_: MobileException) {
            // Why: a failed action is reported in the snapshot (its phase, or the comment's fault).
            mutable.value = view.state()
        }
    }

    override fun onCleared() {
        watch?.cancel()
        watch = null
    }

    companion object {
        /** The key one document's ViewModel is kept by, in the session's scope. */
        fun key(documentId: String): String = "documents.document.$documentId"

        fun factory(view: () -> DocumentViewInterface): ViewModelProvider.Factory = viewModelFactory {
            initializer { DocumentViewModel(view()) }
        }
    }
}
