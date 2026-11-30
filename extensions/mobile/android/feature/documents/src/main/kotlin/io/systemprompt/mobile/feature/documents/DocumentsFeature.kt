package io.systemprompt.mobile.feature.documents

import androidx.compose.runtime.Composable
import androidx.compose.runtime.getValue
import androidx.compose.runtime.remember
import androidx.lifecycle.compose.collectAsStateWithLifecycle
import androidx.lifecycle.viewmodel.compose.viewModel
import io.systemprompt.mobile.design.AppIcons
import io.systemprompt.mobile.design.LoadingSkeleton
import io.systemprompt.mobile.feature.api.FeatureContext
import io.systemprompt.mobile.feature.api.FeatureDestination
import io.systemprompt.mobile.feature.api.FeatureEntry
import io.systemprompt.mobile.feature.api.FeatureHost
import io.systemprompt.mobile.feature.api.Placement
import io.systemprompt.mobile.feature.api.Routes
import uniffi.systemprompt_mobile.DocumentsInterface
import uniffi.systemprompt_mobile.Feature
import uniffi.systemprompt_mobile.MobileException

/** The documents feature's entry: what the shell registers. The list is its root; a document opens by its id. */
object DocumentsFeature : FeatureEntry {
    override val feature = Feature.DOCUMENTS
    override val title = R.string.documents_title
    override val icon = AppIcons.Document
    override val placement = Placement.TopBar
    override val destinations = listOf(
        FeatureDestination(Routes.DOCUMENTS) { ListDestination(it) },
        FeatureDestination(Routes.DOCUMENT) { DocumentDestination(it) }
    )
}

@Composable
private fun ListDestination(context: FeatureContext) {
    val documents = documentsOf(context.host)
    if (documents == null) {
        LoadingSkeleton()
        return
    }
    val model: DocumentListViewModel =
        viewModel(key = DocumentListViewModel.KEY, factory = DocumentListViewModel.factory { documents.list() })
    val state by model.state.collectAsStateWithLifecycle()
    val refreshing by model.refreshing.collectAsStateWithLifecycle()
    val host = context.host
    DocumentListScreen(
        state = state,
        refreshing = refreshing,
        actions = ListActions(
            onOpen = { host.navigate(Routes.document(it)) },
            onSearch = model::search,
            onRefresh = model::refresh,
            onBack = if (host.canGoBack) host::back else null,
            onNextPage = model::nextPage
        )
    )
}

@Composable
private fun DocumentDestination(context: FeatureContext) {
    val documentId = context.arguments["documentId"] ?: return
    val documents = documentsOf(context.host)
    if (documents == null) {
        LoadingSkeleton()
        return
    }
    val model: DocumentViewModel = viewModel(
        key = DocumentViewModel.key(documentId),
        factory = DocumentViewModel.factory { documents.open(documentId) }
    )
    val state by model.state.collectAsStateWithLifecycle()
    val draft by model.draft.collectAsStateWithLifecycle()
    val host = context.host
    DocumentDetailScreen(
        screen = documentScreen(state),
        draft = draft,
        actions = DocumentActions(
            onRefresh = model::refresh,
            onOpenAll = { host.navigate(Routes.DOCUMENTS) },
            onBack = if (host.canGoBack) host::back else null
        ),
        composer = ComposerActions(
            onEdit = model::edit,
            onReply = model::reply,
            onCancelReply = model::cancelReply,
            onSend = model::send
        )
    )
}

/**
 * The session's documents slice, or null while the library has none to give (the session is not signed in, or
 * the feature is not admitted yet); the shell draws a destination only once it is admitted.
 */
@Composable
private fun documentsOf(host: FeatureHost): DocumentsInterface? = remember(host.app) {
    try {
        host.app.documents()
    } catch (_: MobileException) {
        null
    }
}
