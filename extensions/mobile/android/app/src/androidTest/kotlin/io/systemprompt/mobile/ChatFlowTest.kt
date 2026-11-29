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
import io.systemprompt.mobile.feature.chat.ChatTags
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
import uniffi.systemprompt_mobile.AttachmentSpec

/**
 * chat.agents, chat.conversation and chat.composer against core's scripted instance serving
 * shared/scripts/chat-flow.json (the runner argument `script` names it; the suite skips against any other script):
 * a running session whose stream stays open mid reply, a finished one whose first connection drops mid reply, two
 * agents and attachment limits. The instance accepts every send of a conversation it admits (chat needs Remote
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
    fun anAttachmentOpensAnUploadAndGoesWithTheFirstMessageAndOneOutsideTheLimitsIsRefused() {
        robot.signedIn("CHAT-07")
        runBlocking {
            val conversation = TestInstance.app.chat().start("scripted-agent")
            conversation.attach(AttachmentSpec("notes.txt", "text/plain", NOTES_SIZE, NOTES_SHA256))
            conversation.attach(AttachmentSpec("bundle.zip", "application/zip", NOTES_SIZE, NOTES_SHA256))
            val state = TestInstance.await(TIMEOUT_MILLIS, conversation::state) { snapshot ->
                snapshot.composer.attachments.none { it.progress is AttachmentProgress.Opening }
            }
            val (accepted, refused) = state.composer.attachments
            assertTrue("an admitted type is opened", accepted.progress is AttachmentProgress.Opened)
            assertTrue("a type outside the limits is refused", refused.progress is AttachmentProgress.Refused)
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
        const val TIMEOUT_MILLIS = 20_000L
        const val POLL_MILLIS = 200L
        const val NOTES_SIZE: ULong = 3u
        const val NOTES_SHA256 = "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad"
    }
}
