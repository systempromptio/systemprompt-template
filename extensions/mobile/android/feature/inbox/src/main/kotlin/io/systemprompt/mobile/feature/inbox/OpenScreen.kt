package io.systemprompt.mobile.feature.inbox

import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.widthIn
import androidx.compose.foundation.rememberScrollState
import androidx.compose.foundation.verticalScroll
import androidx.compose.runtime.Composable
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.platform.testTag
import androidx.compose.ui.res.stringResource
import io.systemprompt.mobile.design.AppIcons
import io.systemprompt.mobile.design.AppTheme
import io.systemprompt.mobile.design.AppTopBar
import io.systemprompt.mobile.design.EmptyState
import io.systemprompt.mobile.design.ErrorState
import io.systemprompt.mobile.design.IconAction
import io.systemprompt.mobile.design.LoadingSkeleton
import io.systemprompt.mobile.design.UiAction

/**
 * inbox.notification: one notification opened by its id (from a push, a deep link or a row of the feed) while
 * the library resolves where it leads, and why it cannot be opened when it cannot. Once the library has placed
 * it, the destination replaces this screen.
 */
@Composable
fun InboxOpenScreen(opening: Opening, actions: OpenActions, modifier: Modifier = Modifier) {
    Column(modifier = modifier.fillMaxSize().testTag(InboxTags.NOTIFICATION)) {
        AppTopBar(
            title = stringResource(R.string.inbox_notification_title),
            navigation = actions.onBack?.let { IconAction(AppIcons.Back, stringResource(R.string.inbox_back), it) }
        )
        Column(
            modifier = Modifier
                .fillMaxSize()
                .verticalScroll(rememberScrollState())
                .widthIn(max = AppTheme.spacing.contentMaxWidth)
                .align(Alignment.CenterHorizontally)
                .padding(horizontal = AppTheme.spacing.x4, vertical = AppTheme.spacing.x3)
        ) {
            OpenBody(opening, actions)
        }
    }
}

@Composable
private fun OpenBody(opening: Opening, actions: OpenActions) {
    val toInbox = UiAction(stringResource(R.string.inbox_open_inbox), actions.onInbox)
    when (opening) {
        Opening.Resolving, is Opening.Go ->
            LoadingSkeleton(rows = SKELETON_ROWS, modifier = Modifier.testTag(InboxTags.RESOLVING))

        Opening.Unknown -> EmptyState(
            icon = AppIcons.Inbox,
            title = stringResource(R.string.inbox_unknown_title),
            body = stringResource(R.string.inbox_unknown_body),
            action = toInbox,
            modifier = Modifier.testTag(InboxTags.UNKNOWN)
        )

        is Opening.Unavailable -> EmptyState(
            icon = AppIcons.Lock,
            title = stringResource(R.string.inbox_unavailable_title),
            body = stringResource(R.string.inbox_unavailable_body),
            action = toInbox,
            modifier = Modifier.testTag(InboxTags.UNAVAILABLE)
        )

        is Opening.Failed -> ErrorState(
            title = stringResource(R.string.inbox_open_failed_title),
            body = faultText(opening.fault),
            retry = UiAction(stringResource(R.string.inbox_retry), actions.onRetry),
            modifier = Modifier.testTag(InboxTags.OPEN_FAILED)
        )
    }
}

private const val SKELETON_ROWS = 2
