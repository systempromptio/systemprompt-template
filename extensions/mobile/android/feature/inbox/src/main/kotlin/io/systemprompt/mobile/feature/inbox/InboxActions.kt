package io.systemprompt.mobile.feature.inbox

/** What the push part of the feed can ask: the system prompt, the app's notification settings, (un)register. */
data class PushActions(
    val onAllow: () -> Unit,
    val onSettings: () -> Unit,
    val onRegister: () -> Unit,
    val onRevoke: () -> Unit
)

/** What inbox.feed can ask: open a notification, refresh, read older ones, mark all read, go back. */
data class FeedActions(
    val onOpen: (String) -> Unit,
    val onRefresh: () -> Unit,
    val onNextPage: () -> Unit,
    val onMarkAllRead: () -> Unit,
    val push: PushActions,
    val onBack: (() -> Unit)?
)

/** What the feed draws beside the library's snapshot: whether a pull is running and the push part. */
data class FeedUi(val refreshing: Boolean, val push: PushCard)

/** What inbox.notification can ask: go to the feed, resolve again, go back. */
data class OpenActions(val onInbox: () -> Unit, val onRetry: () -> Unit, val onBack: (() -> Unit)?)
