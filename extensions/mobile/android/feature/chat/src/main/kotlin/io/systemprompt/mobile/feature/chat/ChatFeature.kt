package io.systemprompt.mobile.feature.chat

import androidx.compose.runtime.Composable
import androidx.compose.runtime.getValue
import androidx.compose.runtime.remember
import androidx.lifecycle.compose.collectAsStateWithLifecycle
import androidx.lifecycle.viewmodel.compose.viewModel
import io.systemprompt.mobile.design.AppIcons
import io.systemprompt.mobile.design.LoadingSkeleton
import io.systemprompt.mobile.feature.api.FeatureContext
import io.systemprompt.mobile.feature.api.FeatureDestination
import io.systemprompt.mobile.feature.api.FeatureEntry
import io.systemprompt.mobile.feature.api.FeatureHost
import io.systemprompt.mobile.feature.api.Placement
import io.systemprompt.mobile.feature.api.Routes
import uniffi.systemprompt_mobile.ChatConversationInterface
import uniffi.systemprompt_mobile.ChatInterface
import uniffi.systemprompt_mobile.Feature
import uniffi.systemprompt_mobile.MobileException

/**
 * The chat feature's entry: what the shell registers. The agents are its root; an agent's route starts a new
 * conversation with it, a conversation's route reopens one the instance holds, and the history lists those. A held
 * call opens its approval through [Routes.approval], whichever module draws it.
 */
object ChatFeature : FeatureEntry {
    override val feature = Feature.CHAT
    override val title = R.string.chat_title
    override val icon = AppIcons.Chat
    override val placement = Placement.Tab
    override val destinations = listOf(
        FeatureDestination(Routes.CHAT) { AgentsDestination(it) },
        FeatureDestination(Routes.CHAT_HISTORY) { HistoryDestination(it) },
        FeatureDestination(Routes.CHAT_AGENT) { context ->
            context.arguments["agent"]?.let { agent ->
                ConversationDestination(context, ConversationViewModel.keyForAgent(agent), agent) { it.start(agent) }
            }
        },
        FeatureDestination(Routes.CHAT_CONVERSATION) { context ->
            context.arguments["contextId"]?.let { contextId ->
                ConversationDestination(context, ConversationViewModel.keyForContext(contextId), null) {
                    it.open(contextId)
                }
            }
        }
    )
}

@Composable
private fun AgentsDestination(context: FeatureContext) {
    val chat = chatOf(context.host)
    if (chat == null) {
        LoadingSkeleton()
        return
    }
    val model: AgentsViewModel =
        viewModel(key = AgentsViewModel.KEY, factory = AgentsViewModel.factory { chat.agents() })
    val state by model.state.collectAsStateWithLifecycle()
    val refreshing by model.refreshing.collectAsStateWithLifecycle()
    val host = context.host
    ChatAgentsScreen(
        state = state,
        refreshing = refreshing,
        actions = AgentsActions(
            onOpen = { host.navigate(Routes.agent(it)) },
            onRefresh = model::refresh,
            onBack = if (host.canGoBack) host::back else null,
            onHistory = { host.navigate(Routes.CHAT_HISTORY) }
        )
    )
}

@Composable
private fun HistoryDestination(context: FeatureContext) {
    val chat = chatOf(context.host)
    if (chat == null) {
        LoadingSkeleton()
        return
    }
    val model: HistoryViewModel =
        viewModel(key = HistoryViewModel.KEY, factory = HistoryViewModel.factory { chat.history() })
    val state by model.state.collectAsStateWithLifecycle()
    val host = context.host
    ChatHistoryScreen(
        state = state,
        actions = HistoryActions(
            onOpen = { host.navigate(Routes.conversation(it)) },
            onRefresh = model::refresh,
            onNextPage = model::nextPage,
            onBack = if (host.canGoBack) host::back else null
        )
    )
}

@Composable
private fun ConversationDestination(
    context: FeatureContext,
    key: String,
    title: String?,
    open: suspend (ChatInterface) -> ChatConversationInterface
) {
    val chat = chatOf(context.host)
    if (chat == null) {
        LoadingSkeleton()
        return
    }
    val model: ConversationViewModel = viewModel(key = key, factory = ConversationViewModel.factory { open(chat) })
    val screen by model.screen.collectAsStateWithLifecycle()
    val host = context.host
    ChatConversationScreen(
        screen = screen,
        chrome = ConversationChrome(
            title = title,
            onReopen = model::reopen,
            onBack = if (host.canGoBack) host::back else null
        ),
        composer = ComposerActions(
            onEdit = model::edit,
            onDetach = model::detach,
            onSend = model::send,
            dictation = rememberDictation(onHeard = model::dictated),
            pickers = rememberAttachmentPickers(onPicked = { model.attach(it.name, it.mime, it.content) })
        ),
        reply = ReplyActions(
            onStop = model::stop,
            onRetry = model::retry,
            onOpenApproval = { host.navigate(Routes.approval(it)) },
            canOpenApproval = host.canOpen(Routes.approval(HELD_PROBE))
        )
    )
}

// Why: any call id names the same destination; the probe only asks whether the approval route is drawn here.
private const val HELD_PROBE = "held"

/**
 * The session's chat slice, or null while the library has none to give (the session is not signed in, or the
 * feature is not admitted yet); the shell draws a destination only once it is admitted.
 */
@Composable
private fun chatOf(host: FeatureHost): ChatInterface? = remember(host.app) {
    try {
        host.app.chat()
    } catch (_: MobileException) {
        null
    }
}
