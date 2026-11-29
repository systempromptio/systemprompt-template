package io.systemprompt.mobile

import android.content.res.Configuration
import android.graphics.Bitmap
import androidx.compose.ui.semantics.SemanticsProperties.TestTag
import androidx.compose.ui.test.SemanticsMatcher
import androidx.compose.ui.test.hasText
import androidx.compose.ui.test.junit4.v2.createEmptyComposeRule
import androidx.compose.ui.test.performTextInput
import androidx.test.ext.junit.runners.AndroidJUnit4
import androidx.test.platform.app.InstrumentationRegistry
import io.systemprompt.mobile.feature.api.Routes
import io.systemprompt.mobile.feature.runs.R as RunsR
import io.systemprompt.mobile.feature.runs.RunsTags
import java.io.File
import org.junit.After
import org.junit.Rule
import org.junit.Test
import org.junit.rules.RuleChain
import org.junit.runner.RunWith
import uniffi.systemprompt_mobile.StreamPhase

/**
 * The runs feature against the scripted instance (shared/phone-script.json): its one run ("Tidy the docs", five
 * served events), no schedule, and every mode allowed, so a Remote run can be started from the phone.
 */
@RunWith(AndroidJUnit4::class)
class RunsFlowTest {
    private val compose = createEmptyComposeRule()
    private val robot = ShellRobot(compose)

    @get:Rule
    val rules: RuleChain = RuleChain.outerRule(CleanSlate()).around(compose)

    @After
    fun close() = robot.close()

    private fun openRuns(code: String) {
        robot.signedIn(code)
        robot.tap(ShellTags.tab(Routes.RUNS))
        robot.await(RunsTags.LIST)
    }

    @Test
    fun theListShowsTheRunAndTheFilterIsTheLibrarys() {
        openRuns("PAIR-RUNS-01")
        robot.await(RunsTags.row(TestInstance.CONTEXT_ID))
        robot.tap(RunsTags.stateFilter("COMPLETED"))
        robot.await(RunsTags.LIST_EMPTY)
        robot.tap(RunsTags.stateFilter("COMPLETED"))
        robot.await(RunsTags.row(TestInstance.CONTEXT_ID))
        robot.tap(RunsTags.modeFilter("REMOTE"))
        robot.await(RunsTags.row(TestInstance.CONTEXT_ID))
    }

    @Test
    fun aRunDrawsEveryServedEventInOrderAndItsOutputs() {
        openRuns("PAIR-RUNS-02")
        robot.tap(RunsTags.row(TestInstance.CONTEXT_ID))
        robot.await(RunsTags.SUMMARY)
        robot.await(RunsTags.STREAM)
        // Why: every served event is counted on the events tab; the list follows the newest (seq from 0).
        val events = TestInstance.application.getString(RunsR.string.runs_tab_events, TestInstance.SCRIPTED_EVENTS)
        robot.waitFor("the events tab to count every served event") {
            compose.onAllNodes(hasText(events), useUnmergedTree = true).fetchSemanticsNodes().isNotEmpty()
        }
        robot.await(RunsTags.event(LAST_EVENT))
        robot.tap(RunsTags.TAB_OUTPUTS)
        robot.await(RunsTags.OUTPUTS_EMPTY)
    }

    @Test
    fun aStreamClosedInTheBackgroundIsDrawnPausedAndResumes() {
        openRuns("PAIR-RUNS-05")
        // Why: the scripted run's stream ends once it has served its log, so the run is opened with the library
        // in the background, where its stream waits (Paused) for the foreground.
        TestInstance.app.background()
        robot.tap(RunsTags.row(TestInstance.CONTEXT_ID))
        robot.await(RunsTags.stream(StreamPhase.Paused))
        capture("runs.events--paused")
        TestInstance.app.foreground()
        robot.waitFor("the stream to leave the paused phase") { !robot.shows(RunsTags.stream(StreamPhase.Paused)) }
        robot.await(RunsTags.event(LAST_EVENT))
    }

    @Test
    fun aStartRefusesACredentialedAddressThenStartsAndCancelsARemoteRun() {
        openRuns("PAIR-RUNS-03")
        robot.tap(RunsTags.OPEN_START)
        robot.await(RunsTags.START_AGENT).performTextInput("scripted-agent")
        robot.await(RunsTags.START_PROMPT).performTextInput("Tidy the changelog")
        robot.tap("${RunsTags.START_WORKSPACE}.repository")
        robot.await("${RunsTags.START_WORKSPACE}.address").performTextInput("https://me:secret@example.com/repo.git")
        robot.tap(RunsTags.START_SEND)
        robot.await("${RunsTags.START_WORKSPACE}.address_error")
        robot.tap("${RunsTags.START_WORKSPACE}.none")
        robot.tap(RunsTags.START_SEND)
        robot.await(RunsTags.START_STARTED)
        robot.tap(RunsTags.START_OPEN_STARTED)
        robot.await(RunsTags.CANCEL)
        robot.tap(RunsTags.CANCEL)
        robot.await(RunsTags.CANCELLED)
    }

    @Test
    fun aScheduleIsCreatedPausedAndRunNow() {
        openRuns("PAIR-RUNS-04")
        robot.tap(RunsTags.OPEN_SCHEDULES)
        robot.await(RunsTags.SCHEDULES_EMPTY)
        robot.tap(RunsTags.SCHEDULE_NEW)
        robot.await(RunsTags.SCHEDULE_NAME).performTextInput("Nightly triage")
        robot.await(RunsTags.SCHEDULE_AGENT).performTextInput("scripted-agent")
        robot.await(RunsTags.SCHEDULE_PROMPT).performTextInput("Triage new issues")
        robot.await(RunsTags.SCHEDULE_CRON).performTextInput("0 2 * * *")
        robot.tap(RunsTags.SCHEDULE_CREATE)
        robot.await(RunsTags.SCHEDULE_SAVED)
        val id = robot.waitForScheduleId()
        robot.tap(RunsTags.schedulePause(id))
        robot.await(RunsTags.schedulePaused(id))
        robot.tap(RunsTags.scheduleRunNow(id))
        robot.await(RunsTags.SCHEDULE_FIRED)
    }

    /**
     * The screen as it is now, for the screenshot tour (scripts/mobile/tour/runs.sh pulls it): a state the tour
     * cannot reach with adb alone. Named <screen>--<state>--<light|dark>.png in the app's external files.
     */
    private fun capture(name: String) {
        compose.waitForIdle()
        val context = TestInstance.application
        val night = context.resources.configuration.uiMode and Configuration.UI_MODE_NIGHT_MASK
        val theme = if (night == Configuration.UI_MODE_NIGHT_YES) "dark" else "light"
        val bitmap = InstrumentationRegistry.getInstrumentation().uiAutomation.takeScreenshot() ?: return
        File(context.getExternalFilesDir(null), "$name--$theme.png").outputStream().use {
            bitmap.compress(Bitmap.CompressFormat.PNG, PNG_QUALITY, it)
        }
    }

    private companion object {
        const val PNG_QUALITY = 100

        val LAST_EVENT: ULong = (TestInstance.SCRIPTED_EVENTS - 1).toULong()
    }

    /** The id of the one schedule on screen, read from its tag. */
    private fun ShellRobot.waitForScheduleId(): String {
        val prefix = RunsTags.schedule("")
        val card = SemanticsMatcher("a schedule card") { node ->
            TestTag in node.config && node.config[TestTag].startsWith(prefix)
        }
        waitFor("a schedule on the screen") {
            compose.onAllNodes(card, useUnmergedTree = true).fetchSemanticsNodes().isNotEmpty()
        }
        val node = compose.onAllNodes(card, useUnmergedTree = true).fetchSemanticsNodes().first()
        return node.config[TestTag].removePrefix(prefix)
    }
}
