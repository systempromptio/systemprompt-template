package io.systemprompt.mobile

import android.graphics.Bitmap
import android.os.SystemClock
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.Surface
import androidx.compose.runtime.Composable
import androidx.compose.runtime.mutableStateOf
import androidx.compose.ui.Modifier
import androidx.compose.ui.semantics.semantics
import androidx.compose.ui.semantics.testTagsAsResourceId
import androidx.compose.ui.test.junit4.v2.createComposeRule
import androidx.compose.ui.test.onNodeWithTag
import androidx.test.ext.junit.runners.AndroidJUnit4
import androidx.test.platform.app.InstrumentationRegistry
import io.systemprompt.mobile.design.AppTheme
import io.systemprompt.mobile.feature.inbox.FeedActions
import io.systemprompt.mobile.feature.inbox.FeedUi
import io.systemprompt.mobile.feature.inbox.InboxFeedScreen
import io.systemprompt.mobile.feature.inbox.InboxOpenScreen
import io.systemprompt.mobile.feature.inbox.InboxTags
import io.systemprompt.mobile.feature.inbox.OpenActions
import io.systemprompt.mobile.feature.inbox.Opening
import io.systemprompt.mobile.feature.inbox.PushActions
import io.systemprompt.mobile.feature.inbox.PushCard
import io.systemprompt.mobile.feature.inbox.tag
import java.io.File
import java.time.Instant
import org.junit.Rule
import org.junit.Test
import org.junit.runner.RunWith
import uniffi.systemprompt_mobile.ActionPrompt
import uniffi.systemprompt_mobile.Attention
import uniffi.systemprompt_mobile.AttentionReason
import uniffi.systemprompt_mobile.DeliveryState
import uniffi.systemprompt_mobile.FeatureFault
import uniffi.systemprompt_mobile.FeaturePhase
import uniffi.systemprompt_mobile.InboxSnapshot
import uniffi.systemprompt_mobile.MarkAction
import uniffi.systemprompt_mobile.MarkFault
import uniffi.systemprompt_mobile.Marking
import uniffi.systemprompt_mobile.Notification
import uniffi.systemprompt_mobile.PushProvider
import uniffi.systemprompt_mobile.PushState
import uniffi.systemprompt_mobile.PushTokenRegistration
import uniffi.systemprompt_mobile.TransportFailure

/**
 * The inbox states the scripted instance cannot put the app in (a read in flight, a failed or stale read, a
 * feed with older pages, a refused mark as read, every state of the push token, a notification being resolved
 * or one whose read failed), drawn from the snapshot the library would report, in both themes. Each asserts what
 * it draws; with the runner argument `inboxGallery` set, each is also captured (the tour's inbox part pulls them).
 */
@RunWith(AndroidJUnit4::class)
class InboxGalleryTest {
    @get:Rule
    val compose = createComposeRule()

    @Test
    fun feedStatesTheInstanceCannotScript() = themes { theme ->
        feed(snapshot(FeaturePhase.Loading))
        shows(InboxTags.LOADING)
        capture("inbox.feed", "loading", theme)

        feed(snapshot(FeaturePhase.Error(protocol)))
        shows(InboxTags.ERROR)
        capture("inbox.feed", "error", theme)

        feed(snapshot(FeaturePhase.Stale(since, protocol), feed), PushCard.Registered(registration))
        shows(InboxTags.STALE)
        capture("inbox.feed", "stale", theme)

        feed(snapshot(FeaturePhase.Content, feed.take(2)).copy(hasNextPage = true), PushCard.Registered(registration))
        shows(InboxTags.NEXT_PAGE)
        capture("inbox.feed", "next_page", theme)

        val refused = MarkFault(Marking(MarkAction.ALL_READ, emptyList()), FeatureFault.Forbidden("forbidden"))
        feed(snapshot(FeaturePhase.Content, feed).copy(actionFault = refused))
        shows(InboxTags.ACTION_FAULT)
        capture("inbox.feed", "action_failed", theme)
    }

    @Test
    fun pushStatesTheInstanceCannotScript() = themes { theme ->
        push(PushCard.Registering)
        capture("inbox.feed", "push_registering", theme)

        push(PushCard.Registered(registration))
        capture("inbox.feed", "push_registered", theme)

        push(PushCard.Revoked(canRegister = true))
        capture("inbox.feed", "push_revoked", theme)

        push(PushCard.Failed(offline, canRegister = true))
        capture("inbox.feed", "push_failed", theme)

        push(PushCard.Refused)
        capture("inbox.feed", "push_refused", theme)
    }

    @Test
    fun openingStatesTheInstanceCannotScript() = themes { theme ->
        open(Opening.Resolving)
        shows(InboxTags.RESOLVING)
        capture("inbox.notification", "resolving", theme)

        open(Opening.Failed(offline))
        shows(InboxTags.OPEN_FAILED)
        capture("inbox.notification", "failed", theme)
    }

    private val content = mutableStateOf<@Composable () -> Unit>({})
    private val dark = mutableStateOf(false)

    /** The feed with [card] as its push part, which is asserted drawn. */
    private fun push(card: PushCard) {
        feed(snapshot(FeaturePhase.Content, feed), card)
        shows(card.tag())
    }

    private fun themes(body: (String) -> Unit) {
        compose.setContent {
            AppTheme(darkTheme = dark.value) {
                Surface(
                    modifier = Modifier
                        .fillMaxSize()
                        .semantics { testTagsAsResourceId = true },
                    color = MaterialTheme.colorScheme.surface
                ) { content.value() }
            }
        }
        // Why: the test's window is shown after setContent returns; the first capture of a run came back blank.
        compose.waitForIdle()
        SystemClock.sleep(WINDOW_SHOWN_MILLIS)
        listOf(false to "light", true to "dark").forEach { (isDark, theme) ->
            compose.runOnIdle { dark.value = isDark }
            body(theme)
        }
    }

    private fun feed(state: InboxSnapshot, push: PushCard = PushCard.Unavailable) = draw {
        InboxFeedScreen(
            state = state,
            ui = FeedUi(refreshing = false, push = push),
            actions = FeedActions({}, {}, {}, {}, PushActions({}, {}, {}, {}), onBack = null)
        )
    }

    private fun open(opening: Opening) = draw {
        InboxOpenScreen(opening, OpenActions({}, {}, onBack = {}))
    }

    private fun draw(next: @Composable () -> Unit) {
        compose.runOnIdle { content.value = next }
        compose.waitForIdle()
    }

    private fun shows(tag: String) {
        compose.onNodeWithTag(tag, useUnmergedTree = true).assertExists()
    }

    private fun capture(screen: String, name: String, theme: String) {
        val out = InstrumentationRegistry.getArguments().getString("inboxGallery") ?: return
        // Why: the window posts its first frame after the composition is idle; a screenshot taken before it is blank.
        compose.waitForIdle()
        SystemClock.sleep(FRAME_SETTLE_MILLIS)
        val shot = InstrumentationRegistry.getInstrumentation().uiAutomation.takeScreenshot() ?: return
        val directory = File(InstrumentationRegistry.getInstrumentation().targetContext.getExternalFilesDir(null), out)
        directory.mkdirs()
        File(directory, "$screen--$name--$theme.png").outputStream().use {
            shot.compress(Bitmap.CompressFormat.PNG, PNG_QUALITY, it)
        }
    }

    private fun snapshot(phase: FeaturePhase, notifications: List<Notification> = emptyList()) = InboxSnapshot(
        phase = phase,
        notifications = notifications,
        unread = notifications.count { it.readAt == null }.toLong(),
        unreadCapped = false,
        hasNextPage = false,
        push = PushState.Unregistered,
        resolved = null,
        marking = emptyList(),
        actionFault = null,
        refreshedAt = null
    )

    private companion object {
        const val PNG_QUALITY = 100
        const val FRAME_SETTLE_MILLIS = 500L
        const val WINDOW_SHOWN_MILLIS = 2_000L
        const val PROTOCOL_STATUS: UShort = 502u
        val since: Instant = Instant.parse("2026-11-28T10:05:00Z")
        val offline = FeatureFault.Network(TransportFailure.Connect)
        val protocol = FeatureFault.Protocol(PROTOCOL_STATUS)
        val registration = PushTokenRegistration("device-1", PushProvider.FCM, Instant.parse("2026-11-28T10:02:00Z"))

        fun notification(id: String, title: String, body: String, readAt: Instant?, attention: Attention) =
            Notification(
                id = id,
                recipient = "scripted-user",
                kind = "approval.requested",
                stream = null,
                actor = "scripted-user",
                actorIsAgent = true,
                viaAgent = "scripted-agent",
                subjects = emptyList(),
                attention = attention,
                attentionReason = AttentionReason.Default,
                action = ActionPrompt("Open", null, null, null, "approval.requested", "scripted-user"),
                title = title,
                body = body,
                coalesceCount = 1,
                firstEventAt = Instant.parse("2026-11-28T10:01:00Z"),
                lastEventAt = Instant.parse("2026-11-28T10:01:00Z"),
                createdAt = Instant.parse("2026-11-28T10:01:00Z"),
                readAt = readAt,
                escalatedFrom = null,
                escalationNote = null,
                heldUntil = null,
                deliveryState = DeliveryState.DELIVERED
            )

        val feed = listOf(
            notification(
                "n-1",
                "An approval is waiting",
                "scripted-agent wants to run edit on README.md",
                null,
                Attention.HUMAN
            ),
            notification(
                "n-2",
                "Tidy the docs finished",
                "The run finished and wrote one output.",
                null,
                Attention.AGENT
            ),
            notification(
                "n-3",
                "A run needs attention",
                "Publish the release notes stopped at its second step.",
                Instant.parse("2026-11-28T10:03:00Z"),
                Attention.AGENT
            )
        )
    }
}
