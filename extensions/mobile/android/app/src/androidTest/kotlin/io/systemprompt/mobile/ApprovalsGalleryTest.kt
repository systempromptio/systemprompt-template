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
import androidx.compose.ui.test.assertIsEnabled
import androidx.compose.ui.test.assertIsNotEnabled
import androidx.compose.ui.test.junit4.v2.createComposeRule
import androidx.compose.ui.test.onNodeWithTag
import androidx.test.ext.junit.runners.AndroidJUnit4
import androidx.test.platform.app.InstrumentationRegistry
import io.systemprompt.mobile.design.AppTheme
import io.systemprompt.mobile.feature.approvals.ApprovalRequestScreen
import io.systemprompt.mobile.feature.approvals.ApprovalsRecentScreen
import io.systemprompt.mobile.feature.approvals.ApprovalsTags
import io.systemprompt.mobile.feature.approvals.RecentActions
import io.systemprompt.mobile.feature.approvals.RequestActions
import io.systemprompt.mobile.feature.approvals.RequestScreen
import io.systemprompt.mobile.feature.approvals.Stale
import java.io.File
import java.time.Instant
import org.junit.Rule
import org.junit.Test
import org.junit.runner.RunWith
import uniffi.systemprompt_mobile.ApprovalView
import uniffi.systemprompt_mobile.ApprovalsSnapshot
import uniffi.systemprompt_mobile.ExecutionMode
import uniffi.systemprompt_mobile.FeatureFault
import uniffi.systemprompt_mobile.FeaturePhase
import uniffi.systemprompt_mobile.PathAccess
import uniffi.systemprompt_mobile.PolicyWidening
import uniffi.systemprompt_mobile.SessionProvenance
import uniffi.systemprompt_mobile.TransportFailure

/**
 * The approvals states the scripted instance cannot put the app in (a decision in flight, an allow refused by
 * policy, a decision that could not be sent, a failed or loading read, a stale request), drawn from the snapshot
 * the library would report, in both themes. Each asserts what it draws; with the runner argument
 * `approvalsGallery` set, each is also captured (the screenshot tour's approvals part pulls them).
 */
@RunWith(AndroidJUnit4::class)
class ApprovalsGalleryTest {
    @get:Rule
    val compose = createComposeRule()

    @Test
    fun requestStatesTheInstanceCannotScript() = themes { theme ->
        request(RequestScreen.Pending(view, deciding = true, fault = null, stale = null))
        shows(ApprovalsTags.DECIDING)
        capture("approvals.request", "deciding", theme)

        request(
            RequestScreen.Pending(view, deciding = false, fault = FeatureFault.PolicyDenied, stale = null)
        )
        shows(ApprovalsTags.REFUSED_BY_POLICY)
        // Policy refused the allow: neither allow is offered again; deny still is.
        compose.onNodeWithTag(ApprovalsTags.ALLOW_ONCE).assertIsNotEnabled()
        compose.onNodeWithTag(ApprovalsTags.ALLOW_SESSION).assertIsNotEnabled()
        compose.onNodeWithTag(ApprovalsTags.DENY).assertIsEnabled()
        capture("approvals.request", "refused_by_policy", theme)

        request(RequestScreen.Pending(view, deciding = false, fault = offline, stale = null))
        shows(ApprovalsTags.DECISION_FAULT)
        capture("approvals.request", "decision_offline", theme)

        request(RequestScreen.Pending(view, deciding = false, fault = null, stale = Stale(since, offline)))
        shows(ApprovalsTags.STALE)
        capture("approvals.request", "stale", theme)

        request(RequestScreen.Failed(FeatureFault.Protocol(PROTOCOL_STATUS)))
        shows(ApprovalsTags.ERROR)
        capture("approvals.request", "error", theme)

        request(RequestScreen.Loading)
        shows(ApprovalsTags.REQUEST_LOADING)
        capture("approvals.request", "loading", theme)
    }

    @Test
    fun recentStatesTheInstanceCannotScript() = themes { theme ->
        recent(snapshot(FeaturePhase.Loading))
        shows(ApprovalsTags.RECENT_LOADING)
        capture("approvals.recent", "loading", theme)

        recent(snapshot(FeaturePhase.Error(offline)))
        shows(ApprovalsTags.RECENT_ERROR)
        capture("approvals.recent", "error", theme)

        recent(snapshot(FeaturePhase.Stale(since, offline)).copy(pending = listOf(view)))
        shows(ApprovalsTags.STALE)
        capture("approvals.recent", "stale", theme)
    }

    private val content = mutableStateOf<@Composable () -> Unit>({})
    private val dark = mutableStateOf(false)

    private fun themes(body: (String) -> Unit) {
        compose.setContent {
            AppTheme(darkTheme = dark.value) {
                Surface(
                    modifier = Modifier
                        .fillMaxSize()
                        .semantics { testTagsAsResourceId = true },
                    color = MaterialTheme.colorScheme.surface
                ) {
                    // Why: the app draws every signed-in screen above its bottom bar (Shell); the gallery draws the
                    // same chrome, so its captures match the tour's of the same screen.
                    GalleryShell(GalleryTab.Approvals) { content.value() }
                }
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

    private fun request(screen: RequestScreen) = draw {
        ApprovalRequestScreen(screen, RequestActions({}, {}, {}, {}, onBack = {}))
    }

    private fun recent(state: ApprovalsSnapshot) = draw {
        ApprovalsRecentScreen(state, refreshing = false, actions = RecentActions({}, {}, onBack = null))
    }

    private fun draw(next: @Composable () -> Unit) {
        compose.runOnIdle { content.value = next }
        compose.waitForIdle()
    }

    private fun shows(tag: String) {
        compose.onNodeWithTag(tag, useUnmergedTree = true).assertExists()
    }

    private fun capture(screen: String, name: String, theme: String) {
        val out = InstrumentationRegistry.getArguments().getString("approvalsGallery") ?: return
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

    private fun snapshot(phase: FeaturePhase) = ApprovalsSnapshot(
        phase = phase,
        pending = emptyList(),
        decided = emptyList(),
        opened = null,
        deciding = emptyList(),
        decisionFault = null,
        refreshedAt = null
    )

    private companion object {
        const val PNG_QUALITY = 100
        const val FRAME_SETTLE_MILLIS = 500L
        const val WINDOW_SHOWN_MILLIS = 2_000L
        const val PROTOCOL_STATUS: UShort = 502u
        val since: Instant = Instant.parse("2026-11-28T10:05:00Z")
        val offline = FeatureFault.Network(TransportFailure.Connect)
        val view = ApprovalView(
            callId = "call-approve-path",
            contextId = "7f1c2a4e-5b6d-4e8f-9a0b-1c2d3e4f5a6b",
            agent = "scripted-agent",
            mode = ExecutionMode.REMOTE,
            provenance = SessionProvenance.Instance,
            tool = "write_file",
            summary = "Write the release notes to docs/CHANGELOG.md",
            widening = PolicyWidening.Path("/workspace/docs", PathAccess.WRITE),
            requestedAt = Instant.parse("2026-11-28T10:01:10Z"),
            expiresAt = Instant.parse("2099-01-01T00:00:00Z")
        )
    }
}
