package io.systemprompt.mobile

import androidx.compose.ui.test.assertIsNotEnabled
import androidx.compose.ui.test.assertTextContains
import androidx.compose.ui.test.junit4.v2.createEmptyComposeRule
import androidx.compose.ui.test.performTextInput
import androidx.test.ext.junit.runners.AndroidJUnit4
import androidx.test.platform.app.InstrumentationRegistry
import io.systemprompt.mobile.feature.api.Routes
import io.systemprompt.mobile.feature.approvals.ApprovalsTags
import io.systemprompt.mobile.feature.home.HomeTags
import org.junit.After
import org.junit.Assert.assertFalse
import org.junit.Assert.assertTrue
import org.junit.Assume.assumeTrue
import org.junit.Before
import org.junit.Rule
import org.junit.Test
import org.junit.rules.RuleChain
import org.junit.runner.RunWith

/**
 * approvals.request and approvals.recent against core's scripted instance serving
 * shared/scripts/approvals-flow.json (the runner argument `script` names it; the suite skips against any other
 * script). Each test decides a call of its own, so they hold in any order against one start of the instance.
 */
@RunWith(AndroidJUnit4::class)
class ApprovalsFlowTest {
    private val compose = createEmptyComposeRule()
    private val robot = ShellRobot(compose)

    @get:Rule
    val rules: RuleChain = RuleChain.outerRule(CleanSlate()).around(compose)

    @Before
    fun scripted() {
        val script = InstrumentationRegistry.getArguments().getString("script")
        assumeTrue("the scripted instance serves approvals-flow.json", script == SCRIPT)
    }

    @After
    fun close() = robot.close()

    @Test
    fun homesWaitingRowOpensTheRequest() {
        robot.signedIn("APPR-01")
        robot.tap(HomeTags.row("call-approve-1"))
        robot.await(ApprovalsTags.PENDING)
        robot.await(ApprovalsTags.SUMMARY).assertTextContains("Edit README.md")
    }

    @Test
    fun aColdStartAfterARestoreOpensTheRoutedRequest() {
        robot.signedIn("APPR-02")
        robot.close()
        robot.launch(Routes.EXTRA_ROUTE to Routes.approval("call-approve-1"))
        robot.await(ApprovalsTags.PENDING)
    }

    @Test
    fun theListShowsWhatWaitsThenWhatWasDecided() {
        robot.signedIn("APPR-03")
        robot.tap(ShellTags.tab(Routes.APPROVALS))
        robot.await(ApprovalsTags.RECENT_WAITING)
        robot.await(ApprovalsTags.row("call-approve-path"))
        robot.tap(ApprovalsTags.row("call-approve-net"))
        robot.await(ApprovalsTags.WIDENING)
    }

    @Test
    fun allowOnceWithoutAWideningIsOneTap() {
        open("APPR-04", "call-approve-once")
        robot.tap(ApprovalsTags.ALLOW_ONCE)
        robot.await(ApprovalsTags.DECIDED)
    }

    @Test
    fun aWideningAllowNeedsASecondDeliberateTap() {
        open("APPR-05", "call-approve-path")
        robot.await(ApprovalsTags.WIDENING)
        answersComeFirstAndClearTheBottomBar()
        robot.tap(ApprovalsTags.ALLOW_ONCE)
        robot.await(ApprovalsTags.CONFIRM)
        assertFalse("one tap does not allow a widening", robot.shows(ApprovalsTags.DECIDED))
        robot.tap(ApprovalsTags.CANCEL)
        robot.await(ApprovalsTags.ALLOW_ONCE)
        robot.tap(ApprovalsTags.ALLOW_ONCE)
        robot.tap(ApprovalsTags.CONFIRM)
        robot.await(ApprovalsTags.DECIDED)
    }

    @Test
    fun allowForTheSessionNeedsASecondDeliberateTap() {
        open("APPR-06", "call-approve-net")
        robot.tap(ApprovalsTags.ALLOW_SESSION)
        robot.await(ApprovalsTags.CONFIRM)
        assertFalse("one tap does not allow for the session", robot.shows(ApprovalsTags.DECIDED))
        robot.tap(ApprovalsTags.CONFIRM)
        robot.await(ApprovalsTags.DECIDED)
    }

    @Test
    fun denyIsOneTapAndCarriesItsReason() {
        open("APPR-07", "call-approve-deny")
        robot.await(ApprovalsTags.REASON).performTextInput("Not before the review")
        robot.tap(ApprovalsTags.DENY)
        robot.await(ApprovalsTags.DECIDED)
    }

    @Test
    fun aCallDecidedElsewhereShowsTheAnswerThatStands() {
        open("APPR-08", "call-elsewhere")
        robot.tap(ApprovalsTags.DENY)
        robot.await(ApprovalsTags.DECIDED_ELSEWHERE)
    }

    @Test
    fun aCallPastItsExpiryIsShownExpired() {
        open("APPR-09", "call-expired")
        robot.await(ApprovalsTags.TIMED_OUT)
    }

    @Test
    fun aCallTheInstanceDoesNotHoldIsNotFound() {
        open("APPR-10", "call-missing")
        robot.await(ApprovalsTags.NOT_FOUND)
    }

    @Test
    fun anAllowThePolicyRefusesSaysSoAndADenyIsStillRecorded() {
        open("APPR-11", "call-policy")
        robot.tap(ApprovalsTags.ALLOW_ONCE)
        robot.await(ApprovalsTags.REFUSED_BY_POLICY)
        robot.await(ApprovalsTags.ALLOW_ONCE).assertIsNotEnabled()
        robot.tap(ApprovalsTags.DENY)
        robot.await(ApprovalsTags.DECIDED)
    }

    @Test
    fun aDecisionWhoseConnectionDropsIsShownWithItsFaultAndTheCallStaysPending() {
        open("APPR-12", "call-drops")
        robot.tap(ApprovalsTags.DENY)
        robot.await(ApprovalsTags.DECISION_FAULT)
        robot.await(ApprovalsTags.PENDING)
    }

    /** The answers are on the first screen, above the facts and above the bottom bar, without a scroll. */
    private fun answersComeFirstAndClearTheBottomBar() {
        val bar = top(ShellTags.tab(Routes.APPROVALS))
        val facts = top(ApprovalsTags.FACTS)
        for (answer in listOf(ApprovalsTags.ALLOW_ONCE, ApprovalsTags.ALLOW_SESSION, ApprovalsTags.DENY)) {
            val node = robot.await(answer).fetchSemanticsNode()
            val bottom = node.positionInRoot.y + node.size.height
            assertTrue("$answer sits above the bottom bar", bottom <= bar)
            assertTrue("$answer comes before the facts", bottom <= facts)
        }
    }

    private fun top(tag: String): Float = robot.await(tag).fetchSemanticsNode().positionInRoot.y

    /** Signs in with [code], then opens [callId]'s request from a cold start, as a notification would. */
    private fun open(code: String, callId: String) {
        robot.signedIn(code)
        robot.close()
        robot.launch(Routes.EXTRA_ROUTE to Routes.approval(callId))
        robot.await(ApprovalsTags.REQUEST)
    }

    private companion object {
        const val SCRIPT = "approvals-flow"
    }
}
