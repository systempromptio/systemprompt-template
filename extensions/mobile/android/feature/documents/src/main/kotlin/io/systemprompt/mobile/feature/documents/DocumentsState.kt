package io.systemprompt.mobile.feature.documents

import java.time.Instant
import uniffi.systemprompt_mobile.DocumentListSnapshot
import uniffi.systemprompt_mobile.DocumentSnapshot
import uniffi.systemprompt_mobile.DriveComment
import uniffi.systemprompt_mobile.DriveDetail
import uniffi.systemprompt_mobile.DriveDocument
import uniffi.systemprompt_mobile.DriveFolder
import uniffi.systemprompt_mobile.DrivePerson
import uniffi.systemprompt_mobile.FeatureFault
import uniffi.systemprompt_mobile.FeaturePhase

/** The last refresh failed at [since] with [fault]; what is drawn is as of then. */
data class Stale(val since: Instant, val fault: FeatureFault)

/** What documents.list draws: the library's listing read for its phase. Nothing is sorted or filtered here. */
sealed interface ListScreen {
    data object Loading : ListScreen

    /** Nothing listed; [query] is the search that matched nothing, null when nothing is held at all. */
    data class Empty(val query: String?) : ListScreen

    /** The first load failed and nothing is known. */
    data class Failed(val fault: FeatureFault) : ListScreen

    /** The listing, in the library's order, and whether the instance holds more than it carries. */
    data class Shown(
        val folders: List<DriveFolder>,
        val documents: List<DriveDocument>,
        val query: String?,
        val hasNextPage: Boolean,
        val stale: Stale?
    ) : ListScreen
}

fun listScreen(snapshot: DocumentListSnapshot): ListScreen = when (val phase = snapshot.phase) {
    FeaturePhase.Loading -> ListScreen.Loading

    FeaturePhase.Empty -> ListScreen.Empty(snapshot.query)

    is FeaturePhase.Error -> ListScreen.Failed(phase.fault)

    FeaturePhase.Content, FeaturePhase.Waiting, is FeaturePhase.Stale -> ListScreen.Shown(
        folders = snapshot.folders,
        documents = snapshot.documents,
        query = snapshot.query,
        hasNextPage = snapshot.hasNextPage,
        stale = (phase as? FeaturePhase.Stale)?.let { Stale(it.since, it.fault) }
    )
}

/** What documents.document draws for one document: the library's snapshot read for its phase. */
sealed interface DocumentScreen {
    data object Loading : DocumentScreen

    /** The instance holds no such document for this person. */
    data object NotFound : DocumentScreen

    /** The document could not be read, and nothing about it is known. */
    data class Failed(val fault: FeatureFault) : DocumentScreen

    /**
     * The document and its thread; [commenting] a comment in flight, [commentFault] why the last one failed,
     * [people] the owners and authors as the instance names them.
     */
    data class Shown(
        val detail: DriveDetail,
        val comments: List<DriveComment>,
        val commenting: Boolean,
        val commentFault: FeatureFault?,
        val stale: Stale?,
        val people: List<DrivePerson> = emptyList()
    ) : DocumentScreen
}

fun documentScreen(snapshot: DocumentSnapshot): DocumentScreen {
    val phase = snapshot.phase
    val detail = snapshot.detail
    return when {
        phase is FeaturePhase.Error && phase.fault is FeatureFault.NotFound -> DocumentScreen.NotFound

        phase is FeaturePhase.Error -> DocumentScreen.Failed(phase.fault)

        detail == null -> DocumentScreen.Loading

        else -> DocumentScreen.Shown(
            detail = detail,
            comments = snapshot.comments,
            commenting = snapshot.commenting,
            commentFault = snapshot.commentFault,
            stale = (phase as? FeaturePhase.Stale)?.let { Stale(it.since, it.fault) },
            people = snapshot.people
        )
    }
}

/** The name the instance gives user [id], or the id itself when it names none. */
fun nameOf(people: List<DrivePerson>, id: String): String =
    people.firstOrNull { it.userId == id }?.name?.takeIf { it.isNotBlank() } ?: id

/** The comment [comment] replies to, when the thread holds it. */
fun parentOf(comments: List<DriveComment>, comment: DriveComment): DriveComment? =
    comment.parentId?.let { parent -> comments.firstOrNull { it.id == parent } }
