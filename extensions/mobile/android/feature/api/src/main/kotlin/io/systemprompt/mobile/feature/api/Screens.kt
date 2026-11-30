package io.systemprompt.mobile.feature.api

/**
 * The navigation table by screen: the screens of ../../shared/screens.yaml each route of [Routes] draws, and the
 * sign-in screens, which the sign-in flow draws before the shell and its routes exist. A route that draws two
 * screens (a run's events and its outputs are tabs of one destination) names both. scripts/mobile/parity.py reads
 * this file and fails when a screen of screens.yaml has no entry here, or an entry names a screen it does not
 * list; ScreensTest fails when a route of [Routes] is missing. Keep each entry on one line, a route constant
 * and its listOf: the gate reads this file as text.
 */
object Screens {
    val byRoute: Map<String, List<String>> = mapOf(
        Routes.HOME to listOf("shell.home"),
        Routes.DISABLED to listOf("shell.feature_disabled"),
        Routes.CHAT to listOf("chat.agents"),
        Routes.CHAT_AGENT to listOf("chat.conversation", "chat.composer"),
        Routes.CHAT_CONVERSATION to listOf("chat.conversation", "chat.composer"),
        Routes.CHAT_HISTORY to listOf("chat.history"),
        Routes.RUNS to listOf("runs.list"),
        Routes.RUN to listOf("runs.events", "runs.outputs"),
        Routes.RUNS_START to listOf("runs.start"),
        Routes.RUNS_SCHEDULES to listOf("runs.schedules"),
        Routes.APPROVALS to listOf("approvals.recent"),
        Routes.APPROVAL to listOf("approvals.request"),
        Routes.INBOX to listOf("inbox.feed"),
        Routes.NOTIFICATION to listOf("inbox.notification"),
        Routes.DOCUMENTS to listOf("documents.list"),
        Routes.DOCUMENT to listOf("documents.document"),
        Routes.PREFERENCES to listOf("preferences.settings")
    )

    /** Drawn by the Rune shell's sign-in gate (ui-views phone/gate.rs), in its order; sign_in.restore is the restore at launch. */
    val signIn: List<String> = listOf(
        "sign_in.instance",
        "sign_in.restore",
        "sign_in.options",
        "sign_in.pairing",
        "sign_in.key_trust",
        "sign_in.sync"
    )
}
