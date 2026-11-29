package io.systemprompt.mobile

import android.os.SystemClock
import androidx.compose.ui.semantics.SemanticsProperties
import androidx.compose.ui.semantics.getOrNull
import androidx.compose.ui.test.SemanticsNodeInteraction
import androidx.compose.ui.test.assertTextContains
import androidx.compose.ui.test.junit4.v2.createEmptyComposeRule
import androidx.compose.ui.test.onNodeWithTag
import androidx.compose.ui.test.performScrollToKey
import androidx.compose.ui.test.performTextInput
import androidx.test.ext.junit.runners.AndroidJUnit4
import androidx.test.platform.app.InstrumentationRegistry
import io.systemprompt.mobile.feature.api.Routes
import io.systemprompt.mobile.feature.approvals.ApprovalsTags
import io.systemprompt.mobile.feature.chat.ChatTags
import io.systemprompt.mobile.feature.chat.HeldTags
import io.systemprompt.mobile.feature.chat.HistoryTags
import io.systemprompt.mobile.feature.chat.TranscriptKeys
import kotlinx.coroutines.runBlocking
import org.junit.After
import org.junit.Assert.assertEquals
import org.junit.Assert.assertTrue
import org.junit.Assume.assumeTrue
import org.junit.Before
import org.junit.Rule
import org.junit.Test
import org.junit.rules.RuleChain
import org.junit.runner.RunWith
import uniffi.systemprompt_mobile.AttachmentProgress
import uniffi.systemprompt_mobile.ChatSendFault

/**
 * chat.agents, chat.conversation and chat.composer against core's scripted instance serving
 * shared/scripts/chat-flow.json (the runner argument `script` names it; the suite skips against any other script):
 * a running session whose stream stays open mid reply, a finished one whose first connection drops mid reply, two
 * agents and attachment limits; a session holding a call for approval, one whose stream cannot be resumed, and
 * enough past sessions for a second page of history.
 * The instance accepts every send of a conversation it admits (chat needs Remote
 * sessions, and it starts and steers one on every request), so a send the instance refuses is drawn by
 * ChatGalleryTest; here a send the library refuses (an empty composer) is shown with why, and the next one goes.
 */
@RunWith(AndroidJUnit4::class)
class ChatFlowTest {
    private val compose = createEmptyComposeRule()
    private val robot = ShellRobot(compose)

    @get:Rule
    val rules: RuleChain = RuleChain.outerRule(CleanSlate()).around(compose)

    @Before
    fun scripted() {
        val script = InstrumentationRegistry.getArguments().getString("script")
        assumeTrue("the scripted instance serves chat-flow.json", script == SCRIPT)
    }

    @After
    fun close() = robot.close()

    @Test
    fun theAgentsTabListsTheAgentsAndOneOpensANewConversation() {
        robot.signedIn("CHAT-01")
        robot.tap(ShellTags.tab(Routes.CHAT))
        robot.await(ChatTags.AGENTS_LIST)
        robot.await(ChatTags.agent("release-notes"))
        robot.tap(ChatTags.agent("scripted-agent"))
        robot.await(ChatTags.CONVERSATION_EMPTY)
        robot.await(ChatTags.INPUT)
    }

    @Test
    fun aLiveStreamShowsTheReplyAsItArrivesAndTheToolActivity() {
        open("CHAT-02", LIVE)
        robot.await(ChatTags.stream("live"))
        item(TranscriptKeys.message(1), ChatTags.message("live-reply-1"))
            .assertTextContains("Reading it now", substring = true)
        item(TranscriptKeys.tool(0), ChatTags.toolState("live-tool-read", "done"))
        item(TranscriptKeys.tool(1), ChatTags.toolState("live-tool-links", "running"))
    }

    @Test
    fun aStreamThatDropsMidReplyResumesAndFinishesWithEveryWordOnce() {
        open("CHAT-03", DONE)
        robot.await(ChatTags.stream("finished"))
        item(TranscriptKeys.message(1), ChatTags.message("done-reply-1"))
            .assertTextContains("Reading the changelog since the last tag.")
        item(TranscriptKeys.message(2), ChatTags.message("done-reply-2"))
            .assertTextContains("The notes are in docs/CHANGELOG.md: three features, two fixes.")
        item(TranscriptKeys.tool(0), ChatTags.toolState("done-tool-log", "done"))
    }

    @Test
    fun reopeningAConversationResumesItsStream() {
        open("CHAT-04", DONE)
        robot.await(ChatTags.stream("finished"))
        robot.close()
        robot.launch(Routes.EXTRA_ROUTE to Routes.conversation(DONE))
        robot.await(ChatTags.stream("finished"))
        item(TranscriptKeys.message(2), ChatTags.message("done-reply-2"))
            .assertTextContains("two fixes.", substring = true)
    }

    @Test
    fun aMessageSentInAnOpenConversationIsShownAsSentAndTheComposerEmpties() {
        open("CHAT-05", LIVE)
        robot.await(ChatTags.INPUT).performTextInput("Also check the docs folder")
        robot.tap(ChatTags.SEND)
        item(TranscriptKeys.sent(0), ChatTags.sent(0))
            .assertTextContains("Also check the docs folder", substring = true)
        robot.waitFor("the composer to empty") { composerText().isEmpty() }
        assertTrue("nothing was refused", !robot.shows(ChatTags.SEND_FAULT))
    }

    @Test
    fun aSendTheLibraryRefusesSaysWhyAndTheNextSendGoesThrough() {
        open("CHAT-06", LIVE)
        robot.tap(ChatTags.SEND)
        robot.await(ChatTags.SEND_FAULT)
        robot.await(ChatTags.INPUT).performTextInput("Tidy the docs")
        robot.tap(ChatTags.SEND)
        item(TranscriptKeys.sent(0), ChatTags.sent(0)).assertTextContains("Tidy the docs", substring = true)
        robot.waitFor("the refusal to clear") { !robot.shows(ChatTags.SEND_FAULT) }
    }

    @Test
    fun anAttachmentUploadsAndGoesWithTheFirstMessageAndOneOutsideTheLimitsIsRefused() {
        robot.signedIn("CHAT-07")
        runBlocking {
            val conversation = TestInstance.app.chat().start("scripted-agent")
            conversation.attach("notes.txt", "text/plain", NOTES.toByteArray())
            conversation.attach("bundle.zip", "application/zip", NOTES.toByteArray())
            val state = TestInstance.await(TIMEOUT_MILLIS, conversation::state) { snapshot ->
                snapshot.composer.attachments.none {
                    it.progress is AttachmentProgress.Opening || it.progress is AttachmentProgress.Uploading
                }
            }
            val (accepted, refused) = state.composer.attachments
            assertTrue("an admitted type is uploaded", accepted.progress is AttachmentProgress.Uploaded)
            assertEquals("the library measured it", NOTES.length.toULong(), accepted.spec.size)
            assertTrue("a type outside the limits is refused", refused.progress is AttachmentProgress.Refused)
            conversation.send()
            val blocked = TestInstance.await(TIMEOUT_MILLIS, conversation::state) { it.sendFault != null }
            assertEquals("a refused attachment blocks the send", ChatSendFault.AttachmentsRefused, blocked.sendFault)
            conversation.detach(1u)
            conversation.edit("Use these notes")
            conversation.send()
            val sent = TestInstance.await(TIMEOUT_MILLIS, conversation::state) { it.contextId != null }
            assertEquals("the first message starts the session", 1, sent.sent.size)
            val attachments = sent.sent.single().attachments.map { it.name }
            assertEquals("its attachment went with it", listOf("notes.txt"), attachments)
            assertEquals(null, sent.sendFault)
        }
    }

    @Test
    fun aHeldCallIsDrawnAtTheToolItHoldsAndOpensItsApproval() {
        open("CHAT-08", HELD)
        item(TranscriptKeys.tool(0), ChatTags.tool("held-tool-edit"))
        item(TranscriptKeys.held(HELD_CALL), HeldTags.row(HELD_CALL))
        robot.tap(HeldTags.open(HELD_CALL))
        robot.await(ApprovalsTags.REQUEST)
        robot.await(ApprovalsTags.ALLOW_ONCE)
    }

    @Test
    fun stopEndsAStreamingReply() {
        open("CHAT-09", LIVE)
        robot.await(ChatTags.stream("live"))
        robot.tap(ChatTags.STOP)
        robot.await(ChatTags.STOPPED)
        assertTrue("the stop was accepted", !robot.shows(ChatTags.CONTROL_FAULT))
    }

    @Test
    fun aStreamThatCannotBeResumedEndsFailedAndRetryFollowsItAgain() {
        open("CHAT-10", FAILING)
        robot.await(ChatTags.stream("reconnecting"))
        robot.await(ChatTags.RETRY_STREAM, timeoutMillis = FAIL_TIMEOUT_MILLIS)
        robot.await(ChatTags.stream("failed"))
        robot.tap(ChatTags.RETRY_STREAM)
        robot.waitFor("the stream to be followed again") { !robot.shows(ChatTags.stream("failed")) }
    }

    @Test
    fun theHistoryListsPastConversationsPageByPageAndOneReopens() {
        robot.signedIn("CHAT-11")
        robot.tap(ShellTags.tab(Routes.CHAT))
        robot.tap(ChatTags.OPEN_HISTORY)
        robot.await(HistoryTags.LIST)
        robot.await(HistoryTags.conversation(LIVE))
        robot.tap(HistoryTags.MORE)
        robot.waitFor("the last page") { !robot.shows(HistoryTags.MORE) }
        robot.await(HistoryTags.conversation(OLDEST))
        robot.tap(HistoryTags.conversation(DONE))
        robot.await(ChatTags.stream("finished"))
    }

    private fun composerText(): String = compose.onNodeWithTag(ChatTags.INPUT, useUnmergedTree = true)
        .fetchSemanticsNode()
        .config
        .getOrNull(SemanticsProperties.EditableText)
        ?.text
        .orEmpty()

    /**
     * The transcript's entry at [key], scrolled into view (a list draws only what is on screen), once the node
     * tagged [tag] is drawn in it.
     */
    private fun item(key: String, tag: String): SemanticsNodeInteraction {
        robot.await(ChatTags.TRANSCRIPT)
        val deadline = SystemClock.uptimeMillis() + TIMEOUT_MILLIS
        while (
            runCatching { compose.onNodeWithTag(ChatTags.TRANSCRIPT).performScrollToKey(key) }.isFailure ||
            !robot.shows(tag)
        ) {
            check(SystemClock.uptimeMillis() < deadline) { "the transcript drew no $tag at $key" }
            SystemClock.sleep(POLL_MILLIS)
        }
        return compose.onNodeWithTag(tag)
    }

    /** Signs in with [code], then opens the conversation [contextId] from a cold start, as a notification would. */
    private fun open(code: String, contextId: String) {
        robot.signedIn(code)
        robot.close()
        robot.launch(Routes.EXTRA_ROUTE to Routes.conversation(contextId))
        robot.await(ChatTags.CONVERSATION)
    }

    private companion object {
        const val SCRIPT = "chat-flow"
        const val LIVE = "3b0c7d1e-2f4a-4c5b-8d6e-7f8091a2b3c4"
        const val DONE = "9e8d7c6b-5a49-4b3c-8d2e-1f0a9b8c7d6e"
        const val HELD = "4c1d2e3f-5a6b-4c7d-8e9f-0a1b2c3d4e5f"
        const val HELD_CALL = "chat-held-edit"
        const val FAILING = "5d2e3f4a-6b7c-4d8e-9f0a-1b2c3d4e5f60"
        const val OLDEST = "6e3f4a5b-7c8d-4e9f-8a0b-000000000026"
        const val TIMEOUT_MILLIS = 20_000L

        // Why: a stream that gets no event is retried eight times with a growing wait (about 32 s in all).
        const val FAIL_TIMEOUT_MILLIS = 60_000L
        const val POLL_MILLIS = 200L
        const val NOTES = "abc"
    }
}
