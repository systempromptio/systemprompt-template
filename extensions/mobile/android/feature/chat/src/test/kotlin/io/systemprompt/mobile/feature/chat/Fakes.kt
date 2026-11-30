package io.systemprompt.mobile.feature.chat

import java.time.Instant
import uniffi.systemprompt_mobile.AgentDirectoryInterface
import uniffi.systemprompt_mobile.AgentDirectoryListener
import uniffi.systemprompt_mobile.AgentDirectorySnapshot
import uniffi.systemprompt_mobile.AgentProfile
import uniffi.systemprompt_mobile.ChatConversationInterface
import uniffi.systemprompt_mobile.ChatHistoryInterface
import uniffi.systemprompt_mobile.ChatHistoryListener
import uniffi.systemprompt_mobile.ChatHistorySnapshot
import uniffi.systemprompt_mobile.ChatMessage
import uniffi.systemprompt_mobile.ComposerSnapshot
import uniffi.systemprompt_mobile.ConversationListener
import uniffi.systemprompt_mobile.ConversationSnapshot
import uniffi.systemprompt_mobile.ConversationStatus
import uniffi.systemprompt_mobile.FeaturePhase
import uniffi.systemprompt_mobile.FeatureWatch
import uniffi.systemprompt_mobile.MessageRole
import uniffi.systemprompt_mobile.NoHandle
import uniffi.systemprompt_mobile.PastConversation
import uniffi.systemprompt_mobile.StreamPhase
import uniffi.systemprompt_mobile.TranscriptItem

internal fun agent(name: String = "scripted-agent") = AgentProfile(
    name = name,
    description = "Tidies documentation",
    version = "1.0.0",
    provider = null,
    iconUrl = null,
    documentationUrl = null,
    defaultInputModes = listOf("text/plain"),
    defaultOutputModes = listOf("text/plain"),
    skills = emptyList()
)

internal fun directory(phase: FeaturePhase = FeaturePhase.Content, agents: List<AgentProfile> = emptyList()) =
    AgentDirectorySnapshot(phase = phase, agents = agents, refreshedAt = null)

internal fun conversation(
    phase: FeaturePhase = FeaturePhase.Empty,
    messages: List<ChatMessage> = emptyList(),
    stream: StreamPhase = StreamPhase.Idle,
    text: String = ""
) = ConversationSnapshot(
    phase = phase,
    agent = "scripted-agent",
    contextId = null,
    events = emptyList(),
    messages = messages,
    tools = emptyList(),
    transcript = messages.indices.map { TranscriptItem.Message(it.toUInt()) },
    held = emptyList(),
    stream = stream,
    composer = ComposerSnapshot(text = text, dictated = false, attachments = emptyList()),
    sent = emptyList(),
    sending = false,
    sendFault = null,
    stopping = false,
    stopped = false,
    controlFault = null
)

internal fun history(
    phase: FeaturePhase = FeaturePhase.Content,
    conversations: List<PastConversation> = emptyList(),
    hasMore: Boolean = false
) = ChatHistorySnapshot(
    phase = phase,
    agent = null,
    conversations = conversations,
    hasMore = hasMore,
    refreshedAt = null
)

internal fun past(contextId: String) = PastConversation(
    contextId = contextId,
    title = "Tidy the docs",
    agent = "scripted-agent",
    status = ConversationStatus.COMPLETED,
    pendingApprovals = 0u,
    createdAt = Instant.EPOCH,
    updatedAt = Instant.EPOCH
)

/** The library's chat history, recording every refresh and page the ViewModel forwards. */
internal class FakeHistory(var snapshot: ChatHistorySnapshot = history(FeaturePhase.Loading)) : ChatHistoryInterface {
    var listener: ChatHistoryListener? = null
    var watch: FakeWatch? = null
    val actions = mutableListOf<String>()

    override fun state(): ChatHistorySnapshot = snapshot

    override suspend fun watch(listener: ChatHistoryListener): FeatureWatch {
        this.listener = listener
        listener.changed(snapshot)
        return FakeWatch().also { watch = it }
    }

    override suspend fun refresh() {
        actions += "refresh"
    }

    override suspend fun nextPage() {
        actions += "next page"
    }

    override suspend fun filterByAgent(agent: String?) {
        actions += "filter $agent"
    }
}

internal fun reply(text: String, complete: Boolean = true) =
    ChatMessage(messageId = "reply-1", role = MessageRole.ASSISTANT, text = text, complete = complete)

/** A watch with no library behind it: cancelling it is recorded. */
internal class FakeWatch : FeatureWatch(NoHandle) {
    var cancelled = false

    override fun cancel() {
        cancelled = true
    }
}

/** The library's agent directory, recording every refresh the ViewModel forwards. */
internal class FakeDirectory(var snapshot: AgentDirectorySnapshot = directory(FeaturePhase.Loading)) :
    AgentDirectoryInterface {
    var listener: AgentDirectoryListener? = null
    var watch: FakeWatch? = null
    var refreshes = 0

    override fun state(): AgentDirectorySnapshot = snapshot

    override suspend fun watch(listener: AgentDirectoryListener): FeatureWatch {
        this.listener = listener
        listener.changed(snapshot)
        return FakeWatch().also { watch = it }
    }

    override suspend fun refresh() {
        refreshes += 1
    }
}

/** One of the library's conversations, recording every action the ViewModel forwards, in order. */
internal class FakeConversation(var snapshot: ConversationSnapshot = conversation()) : ChatConversationInterface {
    var listener: ConversationListener? = null
    var watch: FakeWatch? = null
    val actions = mutableListOf<String>()

    override fun state(): ConversationSnapshot = snapshot

    override suspend fun watch(listener: ConversationListener): FeatureWatch {
        this.listener = listener
        listener.changed(snapshot)
        return FakeWatch().also { watch = it }
    }

    override suspend fun edit(text: String) {
        actions += "edit $text"
    }

    override suspend fun dictated(text: String) {
        actions += "dictated $text"
    }

    override suspend fun attach(name: String, mime: String, content: ByteArray) {
        actions += "attach $name $mime ${content.size}"
    }

    override suspend fun stop() {
        actions += "stop"
    }

    override suspend fun retry() {
        actions += "retry"
    }

    override suspend fun detach(index: UInt) {
        actions += "detach $index"
    }

    override suspend fun send() {
        actions += "send"
    }
}
