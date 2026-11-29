package io.systemprompt.mobile.feature.home

import io.systemprompt.mobile.feature.api.Routes

/** Home's inbox part: the unread count, opening the feed. */
internal val inboxPart: HomePart? = HomePart { snapshot ->
    snapshot.unread?.let { unread ->
        HomeSection(
            HomeSectionKind.Inbox,
            listOf(
                HomeRow(
                    key = "unread",
                    title = RowText.Plural(R.plurals.home_unread, unread.coerceAtMost(Int.MAX_VALUE.toLong()).toInt()),
                    route = Routes.INBOX
                )
            )
        )
    }
}
