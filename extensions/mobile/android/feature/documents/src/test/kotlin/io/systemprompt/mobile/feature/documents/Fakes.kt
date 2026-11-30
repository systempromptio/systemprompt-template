package io.systemprompt.mobile.feature.documents

import uniffi.systemprompt_mobile.CommentRequest
import uniffi.systemprompt_mobile.DocumentListInterface
import uniffi.systemprompt_mobile.DocumentListListener
import uniffi.systemprompt_mobile.DocumentListSnapshot
import uniffi.systemprompt_mobile.DocumentListener
import uniffi.systemprompt_mobile.DocumentSnapshot
import uniffi.systemprompt_mobile.DocumentViewInterface
import uniffi.systemprompt_mobile.DriveAnchor
import uniffi.systemprompt_mobile.DriveComment
import uniffi.systemprompt_mobile.DriveDetail
import uniffi.systemprompt_mobile.DriveDocument
import uniffi.systemprompt_mobile.DriveRevision
import uniffi.systemprompt_mobile.FeatureFault
import uniffi.systemprompt_mobile.FeaturePhase
import uniffi.systemprompt_mobile.FeatureWatch
import uniffi.systemprompt_mobile.NoHandle

internal fun document(id: String = "doc-1", name: String = "Plan.md") = DriveDocument(
    id = id,
    folderId = null,
    name = name,
    format = "markdown",
    mimeType = "text/markdown",
    headRevisionId = "rev-1",
    templateId = null,
    ownerUserId = "user-1",
    createdAt = "2026-11-28T09:00:00Z",
    updatedAt = "2026-11-28T09:30:00Z",
    sizeBytes = 2048u,
    myAccess = null
)

internal fun detail(id: String = "doc-1") = DriveDetail(
    document = document(id),
    head = DriveRevision(
        id = "rev-1",
        documentId = id,
        parentRevisionId = null,
        contentSha256 = "e3b0",
        authorUserId = "user-1",
        actorKind = "user",
        originKind = "edit",
        message = null,
        createdAt = "2026-11-28T09:30:00Z"
    ),
    myAccess = "owner",
    folderPath = null
)

internal fun comment(id: String, parent: String? = null) = DriveComment(
    id = id,
    anchor = DriveAnchor(node = "p1", find = "first step"),
    authorUserId = "user-1",
    body = "Is this the first step?",
    parentId = parent,
    createdAt = "2026-11-28T09:40:00Z",
    resolvedAt = null,
    resolvedBy = null
)

internal fun listSnapshot(
    phase: FeaturePhase = FeaturePhase.Content,
    documents: List<DriveDocument> = emptyList(),
    query: String? = null
) = DocumentListSnapshot(
    phase = phase,
    query = query,
    folder = null,
    folders = emptyList(),
    documents = documents,
    hasNextPage = false,
    people = emptyList(),
    peopleFault = null,
    refreshedAt = null
)

internal fun documentSnapshot(
    phase: FeaturePhase = FeaturePhase.Content,
    detail: DriveDetail? = detail(),
    comments: List<DriveComment> = emptyList(),
    commenting: Boolean = false,
    fault: FeatureFault? = null
) = DocumentSnapshot(
    phase = phase,
    id = "doc-1",
    detail = detail,
    body = null,
    bodyFault = null,
    comments = comments,
    people = emptyList(),
    peopleFault = null,
    commenting = commenting,
    commentFault = fault,
    settling = emptyList(),
    settleFault = null,
    refreshedAt = null
)

/** A watch with no library behind it: cancelling it is recorded. */
internal class FakeWatch : FeatureWatch(NoHandle) {
    var cancelled = false

    override fun cancel() {
        cancelled = true
    }
}

/** The library's document list, recording every action the ViewModel forwards. */
internal class FakeList(var snapshot: DocumentListSnapshot = listSnapshot(FeaturePhase.Loading)) :
    DocumentListInterface {
    val actions = mutableListOf<String>()
    var watch: FakeWatch? = null

    override fun state(): DocumentListSnapshot = snapshot

    override suspend fun watch(listener: DocumentListListener): FeatureWatch {
        listener.changed(snapshot)
        return FakeWatch().also { watch = it }
    }

    override suspend fun refresh() {
        actions += "refresh"
    }

    override suspend fun search(query: String?) {
        actions += "search:$query"
    }

    override suspend fun nextPage() {
        actions += "next"
    }

    override suspend fun openFolder(folder: String?) {
        actions += "folder:$folder"
    }
}

/** One document of the library; [answer] is the snapshot a comment leaves behind. */
internal class FakeDocument(
    var snapshot: DocumentSnapshot = documentSnapshot(FeaturePhase.Loading, detail = null),
    var answer: DocumentSnapshot? = null
) : DocumentViewInterface {
    val actions = mutableListOf<String>()
    val sent = mutableListOf<CommentRequest>()
    var watch: FakeWatch? = null

    override fun state(): DocumentSnapshot = snapshot

    override suspend fun watch(listener: DocumentListener): FeatureWatch {
        listener.changed(snapshot)
        return FakeWatch().also { watch = it }
    }

    override suspend fun refresh() {
        actions += "refresh"
    }

    override suspend fun comment(request: CommentRequest) {
        sent += request
        answer?.let { snapshot = it }
    }

    override suspend fun resolveComment(comment: String) {
        actions += "resolve:$comment"
    }

    override suspend fun reopenComment(comment: String) {
        actions += "reopen:$comment"
    }
}
