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
import io.systemprompt.mobile.feature.chat.AgentsActions
import io.systemprompt.mobile.feature.chat.AttachmentPickers
import io.systemprompt.mobile.feature.chat.ChatAgentsScreen
import io.systemprompt.mobile.feature.chat.ChatConversationScreen
import io.systemprompt.mobile.feature.chat.ChatHistoryScreen
import io.systemprompt.mobile.feature.chat.ChatTags
import io.systemprompt.mobile.feature.chat.ComposerActions
import io.systemprompt.mobile.feature.chat.ConversationChrome
import io.systemprompt.mobile.feature.chat.ConversationScreen
import io.systemprompt.mobile.feature.chat.DictationState
import io.systemprompt.mobile.feature.chat.DictationUi
import io.systemprompt.mobile.feature.chat.HeldTags
import io.systemprompt.mobile.feature.chat.HistoryActions
import io.systemprompt.mobile.feature.chat.HistoryTags
import io.systemprompt.mobile.feature.chat.OpenFailure
import io.systemprompt.mobile.feature.chat.ReplyActions
import java.io.File
import java.time.Instant
import org.junit.Rule
import org.junit.Test
import org.junit.runner.RunWith
import uniffi.systemprompt_mobile.AgentDirectorySnapshot
import uniffi.systemprompt_mobile.AgentProfile
import uniffi.systemprompt_mobile.AttachmentProgress
import uniffi.systemprompt_mobile.AttachmentSpec
import uniffi.systemprompt_mobile.ChatHistorySnapshot
import uniffi.systemprompt_mobile.ChatMessage
import uniffi.systemprompt_mobile.ChatSendFault
import uniffi.systemprompt_mobile.ComposerAttachment
import uniffi.systemprompt_mobile.ComposerSnapshot
import uniffi.systemprompt_mobile.ConversationSnapshot
import uniffi.systemprompt_mobile.ConversationStatus
import uniffi.systemprompt_mobile.FeatureFault
import uniffi.systemprompt_mobile.FeaturePhase
import uniffi.systemprompt_mobile.HeldCall
import uniffi.systemprompt_mobile.Limit
import uniffi.systemprompt_mobile.MessageRole
import uniffi.systemprompt_mobile.PastConversation
import uniffi.systemprompt_mobile.StreamPhase
import uniffi.systemprompt_mobile.ToolActivity
import uniffi.systemprompt_mobile.TranscriptItem
import uniffi.systemprompt_mobile.TransportFailure

/**
 * The chat states the scripted instance cannot put the app in, drawn from the snapshot the library would report,
 * in both themes: the composer with a photo and a file attached and dictation listening (the platform's pickers
 * and recogniser cannot be driven by the tour), attachments refused by a limit, a send the instance refused (it
 * accepts every send of a conversation it admits), a stream paused in the background
 * and one that failed, a conversation that could not be opened or is opening, and the agents loading, failed,
 * empty and stale. Each
 * asserts what it draws; with the runner argument `chatGallery` set, each is also captured (the screenshot tour's
 * chat part pulls them). Also the reply held still in states the stream passes through (reconnecting, stopping,
 * a refused stop, a held call), uploads part-way and failed, and the history in each phase.
 */
@RunWith(AndroidJUnit4::class)
class ChatGalleryTest {
    @get:Rule
    val compose = createComposeRule()

    @Test
    fun composerStatesThePlatformPickersAndRecogniserCannotScript() = themes { theme ->
        conversation(unstarted.copy(composer = attached))
        shows(ChatTags.attachment(1))
        capture("chat.composer", "attachments", theme)

        conversation(started.copy(composer = ComposerSnapshot("Tidy the", dictated = true, emptyList())), listening)
        shows(ChatTags.DICTATING)
        shows(ChatTags.DICTATED)
        capture("chat.composer", "dictating", theme)

        conversation(unstarted.copy(composer = refusedAttachments, sendFault = ChatSendFault.AttachmentsRefused))
        shows(ChatTags.attachmentState(0, "refused"))
        shows(ChatTags.detach(0))
        shows(ChatTags.SEND_FAULT)
        capture("chat.composer", "attachment_refused", theme)

        conversation(unstarted.copy(composer = uploading))
        shows(ChatTags.attachmentState(0, "uploading"))
        shows(ChatTags.attachmentState(1, "uploaded"))
        capture("chat.composer", "uploading", theme)

        conversation(unstarted.copy(composer = failedUpload, sendFault = ChatSendFault.AttachmentsRefused))
        shows(ChatTags.attachmentState(0, "failed"))
        capture("chat.composer", "upload_failed", theme)

        val unsent = ComposerSnapshot("Tidy the docs", dictated = false, attachments = emptyList())
        conversation(started.copy(composer = unsent, sendFault = ChatSendFault.Refused(offline)))
        shows(ChatTags.RETRY)
        capture("chat.composer", "send_refused", theme)
    }

    @Test
    fun conversationStatesTheInstanceCannotScript() = themes { theme ->
        conversation(started.copy(stream = StreamPhase.Paused))
        shows(ChatTags.stream("paused"))
        capture("chat.conversation", "paused", theme)

        conversation(started.copy(stream = StreamPhase.Failed(offline)))
        shows(ChatTags.stream("failed"))
        capture("chat.conversation", "stream_failed", theme)

        draw(ConversationScreen.Unavailable(OpenFailure.Offline))
        shows(ChatTags.CONVERSATION_ERROR)
        capture("chat.conversation", "open_failed", theme)

        draw(ConversationScreen.Unavailable(OpenFailure.Faulted(FeatureFault.Forbidden("session_forbidden"))))
        shows(ChatTags.CONVERSATION_ERROR)
        capture("chat.conversation", "open_refused", theme)

        draw(ConversationScreen.Opening)
        shows(ChatTags.CONVERSATION_LOADING)
        capture("chat.conversation", "loading", theme)
    }

    @Test
    fun replyStatesTheInstanceCannotHoldStill() = themes { theme ->
        conversation(started.copy(stream = StreamPhase.Reconnecting(2u)))
        shows(ChatTags.stream("reconnecting"))
        shows(ChatTags.STOP)
        capture("chat.conversation", "reconnecting", theme)

        conversation(started.copy(stopping = true))
        shows(ChatTags.STOPPING)
        capture("chat.conversation", "stopping", theme)

        conversation(started.copy(stream = StreamPhase.Finished, stopped = true))
        shows(ChatTags.STOPPED)
        capture("chat.conversation", "stopped", theme)

        conversation(started.copy(controlFault = offline))
        shows(ChatTags.CONTROL_FAULT)
        capture("chat.conversation", "control_fault", theme)

        conversation(held)
        shows(HeldTags.row(HELD_CALL))
        shows(HeldTags.open(HELD_CALL))
        capture("chat.conversation", "held", theme)
    }

    @Test
    fun historyStates() = themes { theme ->
        history(ChatHistorySnapshot(FeaturePhase.Loading, null, emptyList(), false, null))
        shows(HistoryTags.LOADING)
        capture("chat.history", "loading", theme)

        history(ChatHistorySnapshot(FeaturePhase.Empty, null, emptyList(), false, since))
        shows(HistoryTags.EMPTY)
        capture("chat.history", "empty", theme)

        history(ChatHistorySnapshot(FeaturePhase.Content, null, pastConversations, true, since))
        shows(HistoryTags.LIST)
        shows(HistoryTags.MORE)
        capture("chat.history", "more", theme)

        history(ChatHistorySnapshot(FeaturePhase.Content, null, pastConversations, false, since))
        shows(HistoryTags.LIST)
        capture("chat.history", "list", theme)

        history(ChatHistorySnapshot(FeaturePhase.Error(offline), null, emptyList(), false, null))
        shows(HistoryTags.ERROR)
        capture("chat.history", "error", theme)

        history(ChatHistorySnapshot(FeaturePhase.Stale(since, offline), null, pastConversations, false, since))
        shows(HistoryTags.STALE)
        capture("chat.history", "stale", theme)
    }

    @Test
    fun agentStatesTheInstanceCannotScript() = themes { theme ->
        agents(AgentDirectorySnapshot(FeaturePhase.Loading, emptyList(), null))
        shows(ChatTags.AGENTS_LOADING)
        capture("chat.agents", "loading", theme)

        agents(AgentDirectorySnapshot(FeaturePhase.Error(offline), emptyList(), null))
        shows(ChatTags.AGENTS_ERROR)
        capture("chat.agents", "error", theme)

        agents(AgentDirectorySnapshot(FeaturePhase.Empty, emptyList(), null))
        shows(ChatTags.AGENTS_EMPTY)
        capture("chat.agents", "empty", theme)

        agents(AgentDirectorySnapshot(FeaturePhase.Stale(since, offline), listOf(agent), since))
        shows(ChatTags.AGENTS_STALE)
        capture("chat.agents", "stale", theme)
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
                    // Why: the app draws every signed-in screen above its bottom bar (Shell), the conversation
                    // included; the gallery draws the same chrome, so its captures match the tour's of one screen.
                    GalleryShell(GalleryTab.Chat) { content.value() }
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

    private fun conversation(snapshot: ConversationSnapshot, dictation: DictationState = DictationState.Idle) =
        draw(ConversationScreen.Open(snapshot), dictation)

    private fun draw(screen: ConversationScreen, dictation: DictationState = DictationState.Idle) = show {
        ChatConversationScreen(
            screen = screen,
            chrome = ConversationChrome(title = AGENT, onReopen = {}, onBack = {}),
            composer = ComposerActions(
                onEdit = {},
                onDetach = {},
                onSend = {},
                dictation = DictationUi(dictation, onStart = {}, onStop = {}),
                pickers = AttachmentPickers({}, {}, {})
            ),
            reply = ReplyActions(onStop = {}, onRetry = {}, onOpenApproval = {}, canOpenApproval = true)
        )
    }

    private fun history(state: ChatHistorySnapshot) = show {
        ChatHistoryScreen(state, HistoryActions(onOpen = {}, onRefresh = {}, onNextPage = {}, onBack = {}))
    }

    private fun agents(state: AgentDirectorySnapshot) = show {
        ChatAgentsScreen(state, refreshing = false, actions = AgentsActions({}, {}, onBack = null, onHistory = {}))
    }

    private fun show(next: @Composable () -> Unit) {
        compose.runOnIdle { content.value = next }
        compose.waitForIdle()
    }

    private fun shows(tag: String) {
        compose.onNodeWithTag(tag, useUnmergedTree = true).assertExists()
    }

    private fun capture(screen: String, name: String, theme: String) {
        val out = InstrumentationRegistry.getArguments().getString("chatGallery") ?: return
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

    private companion object {
        const val PNG_QUALITY = 100
        const val FRAME_SETTLE_MILLIS = 500L
        const val WINDOW_SHOWN_MILLIS = 2_000L
        const val AGENT = "scripted-agent"
        const val PHOTO_SIZE: ULong = 1_843_200u
        const val NOTES_SIZE: ULong = 18_432u
        const val SHA256 = "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad"
        const val HELD_CALL = "call-held-1"

        // Why: the instance redacts a tool's arguments before they reach the phone, as the scripted instance does.
        const val REDACTED = "[redacted]"
        val offline = FeatureFault.Network(TransportFailure.Connect)
        val photo = AttachmentSpec("Photo.jpg", "image/jpeg", PHOTO_SIZE, SHA256)
        val notes = AttachmentSpec("release-notes.txt", "text/plain", NOTES_SIZE, SHA256)
        val attached = ComposerSnapshot(
            text = "Use these for the release notes",
            dictated = false,
            attachments = listOf(
                ComposerAttachment(photo, AttachmentProgress.Uploaded("upload-1")),
                ComposerAttachment(notes, AttachmentProgress.Opening)
            )
        )
        val uploading = ComposerSnapshot(
            text = "Use these for the release notes",
            dictated = false,
            attachments = listOf(
                ComposerAttachment(photo, AttachmentProgress.Uploading("upload-1", PHOTO_SIZE / 3u, PHOTO_SIZE)),
                ComposerAttachment(notes, AttachmentProgress.Uploaded("upload-2"))
            )
        )
        val failedUpload = ComposerSnapshot(
            text = "Use these for the release notes",
            dictated = false,
            attachments = listOf(ComposerAttachment(photo, AttachmentProgress.Failed(offline)))
        )
        val refusedAttachments = ComposerSnapshot(
            text = "",
            dictated = false,
            attachments = listOf(
                ComposerAttachment(
                    AttachmentSpec("bundle.zip", "application/zip", NOTES_SIZE, SHA256),
                    AttachmentProgress.Refused(Limit.Attachment("application/zip", NOTES_SIZE))
                )
            )
        )
        val listening = DictationState.Listening("tidy the read me")
        val started = ConversationSnapshot(
            phase = FeaturePhase.Content,
            agent = AGENT,
            contextId = null,
            events = emptyList(),
            messages = listOf(
                ChatMessage("user-1", MessageRole.USER, "Tidy the README and fix any broken links.", true),
                ChatMessage("reply-1", MessageRole.ASSISTANT, "I will start with the README.", true)
            ),
            tools = emptyList(),
            transcript = listOf(TranscriptItem.Message(0u), TranscriptItem.Message(1u)),
            held = emptyList(),
            stream = StreamPhase.Live,
            composer = ComposerSnapshot("", dictated = false, attachments = emptyList()),
            sent = emptyList(),
            sending = false,
            sendFault = null,
            stopping = false,
            stopped = false,
            controlFault = null
        )

        // Why: the library takes attachments only before a conversation's first send (after it, it answers
        // AttachmentsAfterStart); the composer's attachment states are drawn in a new conversation, nothing sent
        // and no stream.
        val unstarted = started.copy(
            phase = FeaturePhase.Empty,
            messages = emptyList(),
            transcript = emptyList(),
            stream = StreamPhase.Idle
        )
        val held = started.copy(
            tools = listOf(
                ToolActivity("tool-1", "edit_file", REDACTED, finished = true, hasResult = false)
            ),
            transcript = listOf(TranscriptItem.Message(0u), TranscriptItem.Message(1u), TranscriptItem.Tool(0u)),
            held = listOf(
                HeldCall(
                    callId = HELD_CALL,
                    tool = "edit_file",
                    summary = "Edit README.md: replace two broken links",
                    requestedAt = Instant.parse("2026-11-28T10:05:00Z"),
                    expiresAt = Instant.parse("2099-01-01T10:20:00Z")
                )
            )
        )
        val pastConversations = listOf(
            PastConversation(
                "ctx_00000000000000a1",
                "Tidy the README",
                AGENT,
                ConversationStatus.AWAITING_APPROVAL,
                1u,
                Instant.parse("2026-11-28T09:00:00Z"),
                Instant.parse("2026-11-28T10:05:00Z")
            ),
            PastConversation(
                "ctx_00000000000000a2",
                "Release notes for 0.88",
                AGENT,
                ConversationStatus.COMPLETED,
                0u,
                Instant.parse("2026-11-27T15:00:00Z"),
                Instant.parse("2026-11-27T15:20:00Z")
            )
        )
        val since: Instant = Instant.parse("2026-11-28T10:05:00Z")
        val agent = AgentProfile(
            name = AGENT,
            description = "Tidies documentation and opens pull requests",
            version = "1.0.0",
            provider = null,
            iconUrl = null,
            documentationUrl = null,
            defaultInputModes = listOf("text/plain"),
            defaultOutputModes = listOf("text/plain"),
            skills = emptyList()
        )
    }
}
