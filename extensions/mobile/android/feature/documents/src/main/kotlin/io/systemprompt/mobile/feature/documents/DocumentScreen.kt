package io.systemprompt.mobile.feature.documents

import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.PaddingValues
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.imePadding
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.widthIn
import androidx.compose.foundation.rememberScrollState
import androidx.compose.foundation.verticalScroll
import androidx.compose.material3.HorizontalDivider
import androidx.compose.material3.MaterialTheme
import androidx.compose.runtime.Composable
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.platform.testTag
import androidx.compose.ui.res.pluralStringResource
import androidx.compose.ui.res.stringResource
import io.systemprompt.mobile.design.AppCard
import io.systemprompt.mobile.design.AppIconButton
import io.systemprompt.mobile.design.AppIcons
import io.systemprompt.mobile.design.AppTheme
import io.systemprompt.mobile.design.AppTopBar
import io.systemprompt.mobile.design.EmptyState
import io.systemprompt.mobile.design.ErrorState
import io.systemprompt.mobile.design.IconAction
import io.systemprompt.mobile.design.LoadingSkeleton
import io.systemprompt.mobile.design.SectionHeader
import io.systemprompt.mobile.design.UiAction
import uniffi.systemprompt_mobile.DriveComment

/**
 * documents.document: one document as the library reports it. Its facts, a plain statement that its text is not
 * carried, its comment thread in the library's order, and the composer (a comment or a reply, one in flight at a
 * time, a refusal with its fault); then loading, not found, stale and failed.
 */
@Composable
fun DocumentDetailScreen(
    screen: DocumentScreen,
    draft: CommentDraft,
    actions: DocumentActions,
    composer: ComposerActions,
    modifier: Modifier = Modifier
) {
    Column(modifier = modifier.fillMaxSize().imePadding().testTag(DocumentsTags.DOCUMENT)) {
        AppTopBar(
            title = (screen as? DocumentScreen.Shown)?.detail?.document?.name
                ?: stringResource(R.string.documents_document_title),
            navigation = actions.onBack?.let { IconAction(AppIcons.Back, stringResource(R.string.documents_back), it) }
        ) {
            AppIconButton(
                icon = AppIcons.Refresh,
                contentDescription = stringResource(R.string.documents_refresh),
                onClick = actions.onRefresh,
                modifier = Modifier.testTag(DocumentsTags.REFRESH)
            )
        }
        Column(
            modifier = Modifier
                .weight(1f)
                .verticalScroll(rememberScrollState())
                .widthIn(max = AppTheme.spacing.contentMaxWidth)
                .fillMaxWidth()
                .align(Alignment.CenterHorizontally)
                .padding(horizontal = AppTheme.spacing.x4, vertical = AppTheme.spacing.x3),
            verticalArrangement = Arrangement.spacedBy(AppTheme.spacing.x4)
        ) {
            DocumentBody(screen, draft, actions, composer)
        }
    }
}

@Composable
private fun DocumentBody(
    screen: DocumentScreen,
    draft: CommentDraft,
    actions: DocumentActions,
    composer: ComposerActions
) {
    when (screen) {
        DocumentScreen.Loading -> LoadingSkeleton(rows = 4, modifier = Modifier.testTag(DocumentsTags.DOCUMENT_LOADING))

        DocumentScreen.NotFound -> EmptyState(
            icon = AppIcons.Document,
            title = stringResource(R.string.documents_not_found_title),
            body = stringResource(R.string.documents_not_found_body),
            action = UiAction(stringResource(R.string.documents_open_all), actions.onOpenAll),
            modifier = Modifier.testTag(DocumentsTags.DOCUMENT_NOT_FOUND)
        )

        is DocumentScreen.Failed -> ErrorState(
            title = stringResource(R.string.documents_document_error_title),
            body = faultText(screen.fault),
            retry = UiAction(stringResource(R.string.documents_try_again), actions.onRefresh),
            modifier = Modifier.testTag(DocumentsTags.DOCUMENT_ERROR)
        )

        is DocumentScreen.Shown -> {
            screen.stale?.let { StaleBanner(it, actions.onRefresh) }
            DocumentFacts(screen.detail)
            TextNotShown()
            CommentThread(screen, composer.onReply)
            Composer(draft, screen.commenting, screen.commentFault, composer)
        }
    }
}

@Composable
private fun CommentThread(screen: DocumentScreen.Shown, onReply: (DriveComment) -> Unit) {
    val comments = screen.comments
    Column(modifier = Modifier.testTag(DocumentsTags.COMMENTS)) {
        SectionHeader(title = pluralStringResource(R.plurals.documents_comments, comments.size, comments.size))
        if (comments.isEmpty()) {
            EmptyState(
                icon = AppIcons.Chat,
                title = stringResource(R.string.documents_no_comments_title),
                body = stringResource(R.string.documents_no_comments_body),
                modifier = Modifier.testTag(DocumentsTags.NO_COMMENTS)
            )
        } else {
            AppCard(contentPadding = PaddingValues(horizontal = AppTheme.spacing.x4, vertical = AppTheme.spacing.x1)) {
                comments.forEachIndexed { index, comment ->
                    if (index > 0) HorizontalDivider(color = MaterialTheme.colorScheme.outlineVariant)
                    CommentRow(comment, parentOf(comments, comment), onReply)
                }
            }
        }
    }
}
