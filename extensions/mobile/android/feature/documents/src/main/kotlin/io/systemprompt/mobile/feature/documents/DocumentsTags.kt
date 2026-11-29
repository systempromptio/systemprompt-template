package io.systemprompt.mobile.feature.documents

/** The ids the tests and the screenshot tour look for; the iOS app uses the same ones. */
object DocumentsTags {
    const val LIST = "documents.list"
    const val LIST_LOADING = "documents.list.loading"
    const val LIST_EMPTY = "documents.list.empty"
    const val LIST_SEARCH_EMPTY = "documents.list.search_empty"
    const val LIST_ERROR = "documents.list.error"
    const val LIST_CONTENT = "documents.list.content"
    const val LIST_MORE = "documents.list.more"
    const val FOLDERS = "documents.list.folders"
    const val SEARCH = "documents.list.search"
    const val SEARCH_SUBMIT = "documents.list.search_submit"
    const val SEARCH_CLEAR = "documents.list.search_clear"
    const val MATCHING = "documents.list.matching"
    const val REFRESH = "documents.refresh"
    const val STALE = "documents.stale"

    const val DOCUMENT = "documents.document"
    const val DOCUMENT_LOADING = "documents.document.loading"
    const val DOCUMENT_ERROR = "documents.document.error"
    const val DOCUMENT_NOT_FOUND = "documents.document.not_found"
    const val FACTS = "documents.document.facts"
    const val TEXT_NOT_SHOWN = "documents.document.text_not_shown"
    const val COMMENTS = "documents.document.comments"
    const val NO_COMMENTS = "documents.document.no_comments"
    const val COMPOSER = "documents.document.composer"
    const val COMMENT_FIELD = "documents.document.comment_field"
    const val SEND = "documents.document.send"
    const val COMMENTING = "documents.document.commenting"
    const val COMMENT_FAULT = "documents.document.comment_fault"
    const val REPLYING = "documents.document.replying"
    const val CANCEL_REPLY = "documents.document.cancel_reply"
    const val OPEN_ALL = "documents.document.open_all"

    fun row(documentId: String): String = "documents.list.row.$documentId"

    fun folder(folderId: String): String = "documents.list.folder.$folderId"

    fun comment(commentId: String): String = "documents.document.comment.$commentId"

    fun reply(commentId: String): String = "documents.document.reply.$commentId"
}
