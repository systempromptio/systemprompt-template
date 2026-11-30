package io.systemprompt.mobile

import androidx.compose.ui.test.assertCountEquals
import androidx.compose.ui.test.junit4.v2.createEmptyComposeRule
import androidx.compose.ui.test.onAllNodesWithText
import androidx.compose.ui.test.onNodeWithText
import androidx.compose.ui.test.performClick
import androidx.compose.ui.test.performTextInput
import androidx.compose.ui.test.performTextReplacement
import androidx.test.ext.junit.runners.AndroidJUnit4
import androidx.test.platform.app.InstrumentationRegistry
import io.systemprompt.mobile.feature.api.Routes
import io.systemprompt.mobile.feature.documents.DocumentsTags
import io.systemprompt.mobile.feature.documents.R
import org.junit.After
import org.junit.Assume.assumeTrue
import org.junit.Before
import org.junit.Rule
import org.junit.Test
import org.junit.rules.RuleChain
import org.junit.runner.RunWith

/**
 * documents.list and documents.document against core's scripted instance serving
 * shared/scripts/documents-flow.json, with the Drive seeded from documents-flow.documents/ (the runner argument
 * `script` names it; the suite skips against any other script). Each test signs in with a code of its own and
 * opens its screen the way a notification does, so they hold in any order against one start of the instance.
 * The scripted documents are listed under the ids their reads answer, and the people the script names are shown
 * by name.
 */
@RunWith(AndroidJUnit4::class)
class DocumentsFlowTest {
    private val compose = createEmptyComposeRule()
    private val robot = ShellRobot(compose)

    @get:Rule
    val rules: RuleChain = RuleChain.outerRule(CleanSlate()).around(compose)

    @Before
    fun scripted() {
        val script = InstrumentationRegistry.getArguments().getString("script")
        assumeTrue("the scripted instance serves documents-flow.json", script == SCRIPT)
    }

    @After
    fun close() = robot.close()

    @Test
    fun theListShowsTheDocumentsTheInstanceHoldsAndOpensOne() {
        open("DOCS-01", Routes.DOCUMENTS)
        robot.await(DocumentsTags.LIST_CONTENT)
        robot.waitFor("the seeded documents") { shows("release-plan.json") && shows("roadmap.json") }
        compose.onNodeWithText("roadmap.json").performClick()
        robot.await(DocumentsTags.DOCUMENT)
    }

    @Test
    fun aSearchByNameMatchesAndOneThatMatchesNothingSaysSo() {
        open("DOCS-02", Routes.DOCUMENTS)
        robot.await(DocumentsTags.LIST_CONTENT)
        robot.await(DocumentsTags.SEARCH).performTextInput("plan")
        robot.tap(DocumentsTags.SEARCH_SUBMIT)
        robot.await(DocumentsTags.MATCHING)
        robot.waitFor("only the matching document") { shows("release-plan.json") && !shows("roadmap.json") }
        robot.await(DocumentsTags.SEARCH).performTextReplacement("nothing-is-called-this")
        robot.tap(DocumentsTags.SEARCH_SUBMIT)
        robot.await(DocumentsTags.LIST_SEARCH_EMPTY)
        robot.tap(DocumentsTags.SEARCH_CLEAR)
        robot.waitFor("the whole list again") { shows("roadmap.json") }
    }

    @Test
    fun aScriptedDocumentOpensFromTheListWithItsFactsAndThreadByName() {
        open("DOCS-03", Routes.DOCUMENTS)
        robot.tap(DocumentsTags.row(PLAN))
        robot.await(DocumentsTags.FACTS)
        robot.await(DocumentsTags.TEXT_NOT_SHOWN)
        robot.await(DocumentsTags.comment(QUESTION))
        robot.await(DocumentsTags.comment(ANSWER))
        robot.waitFor("the people by name") { shows("Sam Rivera") && shows("Ada Okafor") }
    }

    @Test
    fun aCommentIsAddedToTheThreadAndTheComposerEmpties() {
        open("DOCS-04", Routes.document(NOTES))
        robot.await(DocumentsTags.NO_COMMENTS)
        robot.await(DocumentsTags.COMMENT_FIELD).performTextInput("Agreed, ship on Thursday.")
        robot.tap(DocumentsTags.SEND)
        robot.waitFor("the comment in the thread") { !robot.shows(DocumentsTags.NO_COMMENTS) }
        compose.onAllNodesWithText("Agreed, ship on Thursday.").assertCountEquals(1)
    }

    @Test
    fun aReplyNamesTheCommentItAnswers() {
        open("DOCS-05", Routes.document(PLAN))
        robot.tap(DocumentsTags.reply(QUESTION))
        robot.await(DocumentsTags.REPLYING)
        robot.await(DocumentsTags.COMMENT_FIELD).performTextInput("Thanks, that reads right now.")
        robot.tap(DocumentsTags.SEND)
        robot.waitFor("the reply in the thread") { !robot.shows(DocumentsTags.REPLYING) }
        robot.waitFor("three comments") { shows("3 comments", ignoreCase = true) }
    }

    @Test
    fun aDocumentTheInstanceDoesNotHoldIsNotFoundAndLeadsToTheList() {
        open("DOCS-06", Routes.document(MISSING))
        robot.await(DocumentsTags.DOCUMENT_NOT_FOUND)
        val context = InstrumentationRegistry.getInstrumentation().targetContext
        compose.onNodeWithText(context.getString(R.string.documents_open_all)).performClick()
        robot.await(DocumentsTags.LIST)
    }

    private fun shows(text: String, ignoreCase: Boolean = false): Boolean = compose
        .onAllNodesWithText(text, ignoreCase = ignoreCase, useUnmergedTree = true)
        .fetchSemanticsNodes()
        .isNotEmpty()

    /** Signs in with [code], then opens [route] from a cold start, as a notification would. */
    private fun open(code: String, route: String) {
        robot.signedIn(code)
        robot.close()
        robot.launch(Routes.EXTRA_ROUTE to route)
    }

    private companion object {
        const val SCRIPT = "documents-flow"
        const val PLAN = "3c4d5e6f-7a8b-4c9d-8e0f-1a2b3c4d5e6f"
        const val NOTES = "5a6b7c8d-9e0f-4a1b-8c2d-3e4f5a6b7c8d"
        const val MISSING = "00000000-0000-4000-8000-000000000000"
        const val QUESTION = "6e5d4c3b-2a19-4f8e-9d7c-6b5a4f3e2d1c"
        const val ANSWER = "7f6e5d4c-3b2a-4190-8e7d-6c5b4a3f2e1d"
    }
}
