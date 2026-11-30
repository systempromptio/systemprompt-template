package io.systemprompt.mobile.feature.inbox

import androidx.compose.runtime.Composable
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableIntStateOf
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.setValue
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
import uniffi.systemprompt_mobile.Destination
import uniffi.systemprompt_mobile.Feature
import uniffi.systemprompt_mobile.FeaturePhase
import uniffi.systemprompt_mobile.MobileException
import uniffi.systemprompt_mobile.ResolutionOutcome

/**
 * The inbox feature's entry: what the shell registers. The feed is its root; a notification opens by its id
 * ([Routes.notification]), from a push or a row, and gives way to the screen the library says it leads to.
 */
object InboxFeature : FeatureEntry {
    override val feature = Feature.INBOX
    override val title = R.string.inbox_title
    override val icon = AppIcons.Inbox
    override val placement = Placement.Tab
    override val destinations = listOf(
        FeatureDestination(Routes.INBOX) { FeedDestination(it) },
        FeatureDestination(Routes.NOTIFICATION) { NotificationDestination(it) }
    )
}

@Composable
private fun FeedDestination(context: FeatureContext) {
    val model = inboxModel(context.host)
    if (model == null) {
        LoadingSkeleton()
        return
    }
    val state by model.state.collectAsStateWithLifecycle()
    val refreshing by model.refreshing.collectAsStateWithLifecycle()
    val permission = rememberNotificationPermission(onGranted = model::permissionGranted)
    val unseen = state.notifications.filter { it.readAt == null }.map { it.id }
    LaunchedEffect(unseen) { model.seen(unseen) }
    val host = context.host
    InboxFeedScreen(
        state = state,
        ui = FeedUi(
            refreshing = refreshing,
            push = pushCard(permission.permission, state.push, model.canRegister)
        ),
        actions = FeedActions(
            onOpen = { host.navigate(Routes.notification(it)) },
            onRefresh = model::refresh,
            onNextPage = model::nextPage,
            onMarkAllRead = model::markAllRead,
            push = PushActions(
                onAllow = permission.request,
                onSettings = permission.settings,
                onRegister = model::register,
                onRevoke = model::revoke
            ),
            onBack = if (host.canGoBack) host::back else null
        )
    )
}

@Composable
private fun NotificationDestination(context: FeatureContext) {
    val id = context.arguments["notificationId"] ?: return
    val model = inboxModel(context.host)
    if (model == null) {
        LoadingSkeleton()
        return
    }
    val host = context.host
    var attempt by remember(id) { mutableIntStateOf(0) }
    var outcome by remember(id) { mutableStateOf<ResolutionOutcome?>(null) }
    val state by model.state.collectAsStateWithLifecycle()
    LaunchedEffect(id, attempt) {
        outcome = null
        outcome = model.resolve(id) ?: unresolved(model.state.value.phase)
    }
    val opening = opening(outcome, host::canOpen)
    LaunchedEffect(opening) {
        if (opening is Opening.Go) {
            // Why: the destination takes this screen's place, so back from it returns to where the person was.
            if (host.canGoBack) host.back()
            host.navigate(opening.route)
        }
    }
    InboxOpenScreen(
        opening = opening,
        actions = OpenActions(
            onInbox = {
                if (host.canGoBack) host.back()
                host.navigate(Routes.INBOX)
            },
            onRetry = { attempt += 1 },
            onBack = if (host.canGoBack) host::back else null
        )
    )
}

/** What a resolve that threw comes to: the snapshot's fault when it holds one, a destination unknown otherwise. */
private fun unresolved(phase: FeaturePhase): ResolutionOutcome =
    if (phase is FeaturePhase.Error) {
        ResolutionOutcome.Failed(phase.fault)
    } else {
        ResolutionOutcome.Leads(Destination.Unknown)
    }

/**
 * The session's one inbox ViewModel, shared by the feed and the screen that opens a notification: built from the
 * app's inbox the first time either is drawn. Null while the library has no inbox to give (the session is not
 * signed in, or the feature is not admitted yet); the shell draws a destination only once it is admitted.
 */
@Composable
private fun inboxModel(host: FeatureHost): InboxViewModel? {
    val inbox = remember(host.app) {
        try {
            host.app.inbox()
        } catch (_: MobileException) {
            null
        }
    } ?: return null
    return viewModel(key = InboxViewModel.KEY, factory = InboxViewModel.factory(inbox, PushTokens.source))
}
