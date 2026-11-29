package io.systemprompt.mobile.feature.approvals

import androidx.compose.runtime.Composable
import androidx.compose.runtime.LaunchedEffect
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
import uniffi.systemprompt_mobile.Feature
import uniffi.systemprompt_mobile.MobileException

/** The approvals feature's entry: what the shell registers. The list is its root; a request opens by its call id. */
object ApprovalsFeature : FeatureEntry {
    override val feature = Feature.APPROVALS
    override val title = R.string.approvals_title
    override val icon = AppIcons.Approval
    override val placement = Placement.Tab
    override val destinations = listOf(
        FeatureDestination(Routes.APPROVALS) { RecentDestination(it) },
        FeatureDestination(Routes.APPROVAL) { RequestDestination(it) }
    )
}

@Composable
private fun RecentDestination(context: FeatureContext) {
    val model = approvalsModel(context.host)
    if (model == null) {
        LoadingSkeleton()
        return
    }
    val state by model.state.collectAsStateWithLifecycle()
    val refreshing by model.refreshing.collectAsStateWithLifecycle()
    val host = context.host
    ApprovalsRecentScreen(
        state = state,
        refreshing = refreshing,
        actions = RecentActions(
            onOpen = { host.navigate(Routes.approval(it)) },
            onRefresh = model::refresh,
            onBack = if (host.canGoBack) host::back else null
        )
    )
}

@Composable
private fun RequestDestination(context: FeatureContext) {
    val callId = context.arguments["callId"] ?: return
    val model = approvalsModel(context.host)
    if (model == null) {
        LoadingSkeleton()
        return
    }
    LaunchedEffect(callId) { model.open(callId) }
    val state by model.state.collectAsStateWithLifecycle()
    val opened by model.opened.collectAsStateWithLifecycle()
    val host = context.host
    ApprovalRequestScreen(
        screen = requestScreen(state, callId, callId in opened),
        actions = RequestActions(
            onDecide = { model.decide(callId, it) },
            onRetry = { model.open(callId) },
            // Why: on this screen a refresh reads this call again; the queue's refresh would drop a call it does
            // not list (decided elsewhere, expired) that this screen opened.
            onRefresh = { model.open(callId) },
            onOpenAll = { host.navigate(Routes.APPROVALS) },
            onBack = if (host.canGoBack) host::back else null
        )
    )
}

/**
 * The session's one approvals ViewModel, shared by both screens: built from the app's approval queue the first
 * time either is drawn. Null while the library has no queue to give (the session is not signed in, or the
 * feature is not admitted yet); the shell draws a destination only once it is admitted.
 */
@Composable
private fun approvalsModel(host: FeatureHost): ApprovalsViewModel? {
    val approvals = remember(host.app) {
        try {
            host.app.approvals()
        } catch (_: MobileException) {
            null
        }
    } ?: return null
    return viewModel(key = ApprovalsViewModel.KEY, factory = ApprovalsViewModel.factory(approvals))
}
