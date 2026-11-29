package io.systemprompt.mobile

import android.Manifest
import android.os.Build
import androidx.compose.ui.test.junit4.v2.createEmptyComposeRule
import androidx.test.ext.junit.runners.AndroidJUnit4
import androidx.test.platform.app.InstrumentationRegistry
import io.systemprompt.mobile.feature.api.Routes
import io.systemprompt.mobile.feature.approvals.ApprovalsTags
import io.systemprompt.mobile.feature.inbox.InboxTags
import io.systemprompt.mobile.feature.inbox.PushToken
import io.systemprompt.mobile.feature.inbox.PushTokenSource
import io.systemprompt.mobile.feature.inbox.PushTokens
import io.systemprompt.mobile.feature.runs.RunsTags
import org.junit.After
import org.junit.Assert.assertFalse
import org.junit.Assume.assumeTrue
import org.junit.Before
import org.junit.Rule
import org.junit.Test
import org.junit.rules.RuleChain
import org.junit.runner.RunWith
import uniffi.systemprompt_mobile.PushProvider

/**
 * inbox.feed and inbox.notification against core's scripted instance serving shared/scripts/inbox-flow.json
 * (the runner argument `script` names it; the suite skips against any other script): an approval waiting, a
 * finished run folded from three events, a mention on a document of a feature the instance disabled, a weekly
 * summary held for quiet hours that leads nowhere but the feed, and an escalated run already read. A push is
 * stood in for the way the specification asks (testing/02-scenarios-and-ui-tests.md): the app is handed the
 * notification id directly, as the route a notification opens. No real push is delivered; the token a test
 * registers is a scripted one, handed over through the same PushTokens source a push provider would fill.
 */
@RunWith(AndroidJUnit4::class)
class InboxFlowTest {
    private val compose = createEmptyComposeRule()
    private val robot = ShellRobot(compose)

    @get:Rule
    val rules: RuleChain = RuleChain.outerRule(CleanSlate()).around(compose)

    @Before
    fun scripted() {
        val script = InstrumentationRegistry.getArguments().getString("script")
        assumeTrue("the scripted instance serves inbox-flow.json", script == SCRIPT)
        // Why: the permission outlives CleanSlate; every test starts with notifications allowed, so the push
        // part is the library's token state (the prompt and its refusal are the tour's, on the system dialog).
        if (Build.VERSION.SDK_INT >= Build.VERSION_CODES.TIRAMISU) {
            val instrumentation = InstrumentationRegistry.getInstrumentation()
            instrumentation.uiAutomation.grantRuntimePermission(
                instrumentation.targetContext.packageName,
                Manifest.permission.POST_NOTIFICATIONS
            )
        }
    }

    @After
    fun close() {
        PushTokens.source = null
        robot.close()
    }

    @Test
    fun theFeedShowsEachNotificationAndSaysThisBuildHasNoPushProvider() {
        feed("INBX-01")
        listOf(APPROVAL, RUN, DOCUMENT, DIGEST, ESCALATED).forEach { robot.await(InboxTags.row(it)) }
        robot.await(InboxTags.PUSH_UNAVAILABLE)
    }

    @Test
    fun anApprovalNotificationOpensItsRequest() {
        feed("INBX-02")
        robot.tap(InboxTags.row(APPROVAL))
        robot.await(ApprovalsTags.PENDING)
    }

    @Test
    fun aRunNotificationOpensTheRun() {
        feed("INBX-03")
        robot.tap(InboxTags.row(RUN))
        robot.await(RunsTags.DETAIL)
    }

    @Test
    fun aNotificationLeadingToADisabledFeatureSaysSo() {
        feed("INBX-04")
        robot.tap(InboxTags.row(DOCUMENT))
        robot.await(InboxTags.UNAVAILABLE)
    }

    @Test
    fun aNotificationThatLeadsOnlyToTheFeedLeavesItReadOnTheFeed() {
        feed("INBX-05")
        robot.tap(InboxTags.row(DIGEST))
        robot.await(InboxTags.CONTENT)
        robot.waitFor("the summary marked read") { !robot.shows(InboxTags.unread(DIGEST)) }
        assertFalse(robot.shows(InboxTags.NOTIFICATION))
    }

    @Test
    fun aPushedNotificationIdOpensItsDestinationFromAColdStart() {
        robot.signedIn("INBX-06")
        robot.close()
        robot.launch(Routes.EXTRA_ROUTE to Routes.notification(APPROVAL))
        robot.await(ApprovalsTags.PENDING)
    }

    @Test
    fun aPushedIdTheInstanceDoesNotHoldSaysSo() {
        robot.signedIn("INBX-07")
        robot.close()
        robot.launch(Routes.EXTRA_ROUTE to Routes.notification(MISSING))
        robot.await(InboxTags.UNKNOWN)
    }

    @Test
    fun markAllReadLeavesNothingUnread() {
        feed("INBX-08")
        robot.tap(InboxTags.MARK_ALL_READ)
        robot.await(InboxTags.ALL_READ)
    }

    @Test
    fun aGrantedPermissionRegistersThisPhonesTokenThroughTheLibraryAndItCanBeStopped() {
        PushTokens.source = source("scripted-fcm-token-1")
        feed("INBX-09")
        robot.await(InboxTags.PUSH_REGISTERED)
        robot.tap(InboxTags.PUSH_REVOKE)
        robot.await(InboxTags.PUSH_REVOKED)
        robot.tap(InboxTags.PUSH_REGISTER)
        robot.await(InboxTags.PUSH_REGISTERED)
    }

    @Test
    fun aTokenTheLibraryRefusesIsShownAndNothingIsSent() {
        PushTokens.source = source("")
        feed("INBX-10")
        robot.await(InboxTags.PUSH_REFUSED)
    }

    /** A provider that hands over [token], as a messaging service would hand over the system's. */
    private fun source(token: String) = object : PushTokenSource {
        override suspend fun token(): PushToken = PushToken(PushProvider.FCM, token)
    }

    /** Signs in with [code] and opens the inbox tab. */
    private fun feed(code: String) {
        robot.signedIn(code)
        robot.tap(ShellTags.tab(Routes.INBOX))
        robot.await(InboxTags.CONTENT)
    }

    private companion object {
        const val SCRIPT = "inbox-flow"
        const val APPROVAL = "1e0c7a52-0001-4a00-8000-000000000001"
        const val RUN = "1e0c7a52-0001-4a00-8000-000000000002"
        const val DOCUMENT = "1e0c7a52-0001-4a00-8000-000000000003"
        const val DIGEST = "1e0c7a52-0001-4a00-8000-000000000004"
        const val ESCALATED = "1e0c7a52-0001-4a00-8000-000000000005"
        const val MISSING = "1e0c7a52-0001-4a00-8000-0000000000ff"
    }
}
