package io.systemprompt.mobile.feature.inbox

/** The ids the tests and the screenshot tour look for; the iOS app uses the same ones. */
object InboxTags {
    const val FEED = "inbox.feed"
    const val LOADING = "inbox.feed.loading"
    const val EMPTY = "inbox.feed.empty"
    const val ERROR = "inbox.feed.error"
    const val CONTENT = "inbox.feed.content"
    const val STALE = "inbox.feed.stale"
    const val ACTION_FAULT = "inbox.feed.action_fault"
    const val UNREAD_COUNT = "inbox.feed.unread_count"
    const val ALL_READ = "inbox.feed.all_read"
    const val MARK_ALL_READ = "inbox.feed.mark_all_read"
    const val NEXT_PAGE = "inbox.feed.next_page"
    const val REFRESH = "inbox.refresh"

    const val PUSH_ASK = "inbox.push.ask"
    const val PUSH_DENIED = "inbox.push.denied"
    const val PUSH_UNAVAILABLE = "inbox.push.unavailable"
    const val PUSH_READY = "inbox.push.ready"
    const val PUSH_REGISTERING = "inbox.push.registering"
    const val PUSH_REGISTERED = "inbox.push.registered"
    const val PUSH_REVOKED = "inbox.push.revoked"
    const val PUSH_FAILED = "inbox.push.failed"
    const val PUSH_REFUSED = "inbox.push.refused"
    const val PUSH_ALLOW = "inbox.push.allow"
    const val PUSH_SETTINGS = "inbox.push.settings"
    const val PUSH_REGISTER = "inbox.push.register"
    const val PUSH_REVOKE = "inbox.push.revoke"

    const val NOTIFICATION = "inbox.notification"
    const val RESOLVING = "inbox.notification.resolving"
    const val UNKNOWN = "inbox.notification.unknown"
    const val UNAVAILABLE = "inbox.notification.unavailable"
    const val OPEN_FAILED = "inbox.notification.failed"

    fun row(id: String): String = "inbox.feed.row.$id"

    fun unread(id: String): String = "inbox.feed.row.$id.unread"
}
