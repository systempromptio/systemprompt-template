package io.systemprompt.mobile.feature.approvals

import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.widthIn
import androidx.compose.foundation.rememberScrollState
import androidx.compose.foundation.verticalScroll
import androidx.compose.runtime.Composable
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.platform.testTag
import androidx.compose.ui.res.stringResource
import io.systemprompt.mobile.design.AppIconButton
import io.systemprompt.mobile.design.AppIcons
import io.systemprompt.mobile.design.AppTheme
import io.systemprompt.mobile.design.AppTopBar
import io.systemprompt.mobile.design.EmptyState
import io.systemprompt.mobile.design.ErrorState
import io.systemprompt.mobile.design.IconAction
import io.systemprompt.mobile.design.LoadingSkeleton
import io.systemprompt.mobile.design.UiAction
import uniffi.systemprompt_mobile.ApprovalDecision

/** What approvals.request can ask: decide, read the call again, refresh the queue, go to the list, go back. */
data class RequestActions(
    val onDecide: (ApprovalDecision) -> Unit,
    val onRetry: () -> Unit,
    val onRefresh: () -> Unit,
    val onOpenAll: () -> Unit,
    val onBack: (() -> Unit)?
)

/**
 * approvals.request: one held call as the library reports it. Pending: what is asked (tool, agent, session, the
 * instance's redacted summary, any widening of the agent's access) and the three answers with what each does;
 * then in flight, decided here, decided elsewhere, expired, refused by policy, not found, stale and failed.
 */
@Composable
fun ApprovalRequestScreen(screen: RequestScreen, actions: RequestActions, modifier: Modifier = Modifier) {
    Column(modifier = modifier.fillMaxSize().testTag(ApprovalsTags.REQUEST)) {
        AppTopBar(
            title = stringResource(R.string.approvals_request_title),
            navigation = actions.onBack?.let { IconAction(AppIcons.Back, stringResource(R.string.approvals_back), it) }
        ) {
            AppIconButton(
                icon = AppIcons.Refresh,
                contentDescription = stringResource(R.string.approvals_refresh),
                onClick = actions.onRefresh,
                modifier = Modifier.testTag(ApprovalsTags.REFRESH)
            )
        }
        Column(
            modifier = Modifier
                .verticalScroll(rememberScrollState())
                .widthIn(max = AppTheme.spacing.contentMaxWidth)
                .fillMaxWidth()
                .align(Alignment.CenterHorizontally)
                .padding(horizontal = AppTheme.spacing.x4, vertical = AppTheme.spacing.x3),
            verticalArrangement = Arrangement.spacedBy(AppTheme.spacing.x4)
        ) {
            RequestBody(screen, actions)
        }
    }
}

@Composable
private fun RequestBody(screen: RequestScreen, actions: RequestActions) {
    when (screen) {
        RequestScreen.Loading -> LoadingSkeleton(rows = 3, modifier = Modifier.testTag(ApprovalsTags.REQUEST_LOADING))

        is RequestScreen.Pending -> PendingRequest(screen, actions)

        is RequestScreen.Decided -> DecidedRequest(screen, actions)

        RequestScreen.NotFound -> EmptyState(
            icon = AppIcons.Approval,
            title = stringResource(R.string.approvals_not_found_title),
            body = stringResource(R.string.approvals_not_found_body),
            action = UiAction(stringResource(R.string.approvals_open_all), actions.onOpenAll),
            modifier = Modifier.testTag(ApprovalsTags.NOT_FOUND)
        )

        is RequestScreen.Failed -> ErrorState(
            title = stringResource(R.string.approvals_request_error_title),
            body = faultText(screen.fault),
            retry = UiAction(stringResource(R.string.approvals_request_try_again), actions.onRetry),
            modifier = Modifier.testTag(ApprovalsTags.ERROR)
        )
    }
}
