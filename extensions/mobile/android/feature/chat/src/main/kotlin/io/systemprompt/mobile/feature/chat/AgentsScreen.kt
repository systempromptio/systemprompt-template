package io.systemprompt.mobile.feature.chat

import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.PaddingValues
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.widthIn
import androidx.compose.foundation.rememberScrollState
import androidx.compose.foundation.verticalScroll
import androidx.compose.material3.HorizontalDivider
import androidx.compose.material3.MaterialTheme
import androidx.compose.runtime.Composable
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.platform.testTag
import androidx.compose.ui.res.stringResource
import io.systemprompt.mobile.design.AgentAvatar
import io.systemprompt.mobile.design.AppCard
import io.systemprompt.mobile.design.AppIconButton
import io.systemprompt.mobile.design.AppIcons
import io.systemprompt.mobile.design.AppTheme
import io.systemprompt.mobile.design.AppTopBar
import io.systemprompt.mobile.design.Banner
import io.systemprompt.mobile.design.BannerTone
import io.systemprompt.mobile.design.EmptyState
import io.systemprompt.mobile.design.ErrorState
import io.systemprompt.mobile.design.IconAction
import io.systemprompt.mobile.design.ListRow
import io.systemprompt.mobile.design.LoadingSkeleton
import io.systemprompt.mobile.design.PullToRefresh
import io.systemprompt.mobile.design.RowDetails
import io.systemprompt.mobile.design.SectionHeader
import io.systemprompt.mobile.design.UiAction
import uniffi.systemprompt_mobile.AgentDirectorySnapshot
import uniffi.systemprompt_mobile.AgentProfile
import uniffi.systemprompt_mobile.FeaturePhase

/**
 * chat.agents: the agents the instance lists for the caller, in the library's order, each opening a new
 * conversation; loading, empty, failed and stale as the library reports them. A pull or the top bar refreshes.
 */
@Composable
fun ChatAgentsScreen(
    state: AgentDirectorySnapshot,
    refreshing: Boolean,
    actions: AgentsActions,
    modifier: Modifier = Modifier
) {
    Column(modifier = modifier.fillMaxSize().testTag(ChatTags.AGENTS)) {
        AppTopBar(
            title = stringResource(R.string.chat_title),
            navigation = actions.onBack?.let { IconAction(AppIcons.Back, stringResource(R.string.chat_back), it) }
        ) {
            AppIconButton(
                icon = AppIcons.Schedule,
                contentDescription = stringResource(R.string.chat_history_open),
                onClick = actions.onHistory,
                modifier = Modifier.testTag(ChatTags.OPEN_HISTORY)
            )
            AppIconButton(
                icon = AppIcons.Refresh,
                contentDescription = stringResource(R.string.chat_refresh),
                onClick = actions.onRefresh,
                modifier = Modifier.testTag(ChatTags.REFRESH)
            )
        }
        PullToRefresh(refreshing = refreshing, onRefresh = actions.onRefresh, modifier = Modifier.fillMaxSize()) {
            Column(
                modifier = Modifier
                    .fillMaxSize()
                    .verticalScroll(rememberScrollState())
                    .widthIn(max = AppTheme.spacing.contentMaxWidth)
                    .fillMaxWidth()
                    .align(Alignment.TopCenter)
                    .padding(horizontal = AppTheme.spacing.x4, vertical = AppTheme.spacing.x3),
                verticalArrangement = Arrangement.spacedBy(AppTheme.spacing.x4)
            ) {
                AgentsBody(state, actions)
            }
        }
    }
}

@Composable
private fun AgentsBody(state: AgentDirectorySnapshot, actions: AgentsActions) {
    when (val phase = state.phase) {
        FeaturePhase.Loading -> LoadingSkeleton(modifier = Modifier.testTag(ChatTags.AGENTS_LOADING))

        FeaturePhase.Empty -> EmptyState(
            icon = AppIcons.Chat,
            title = stringResource(R.string.chat_agents_empty_title),
            body = stringResource(R.string.chat_agents_empty_body),
            action = UiAction(stringResource(R.string.chat_refresh), actions.onRefresh),
            modifier = Modifier.testTag(ChatTags.AGENTS_EMPTY)
        )

        is FeaturePhase.Error -> ErrorState(
            title = stringResource(R.string.chat_agents_error_title),
            body = faultText(phase.fault),
            retry = UiAction(stringResource(R.string.chat_try_again), actions.onRefresh),
            modifier = Modifier.testTag(ChatTags.AGENTS_ERROR)
        )

        FeaturePhase.Content, FeaturePhase.Waiting, is FeaturePhase.Stale -> {
            if (phase is FeaturePhase.Stale) {
                Banner(
                    tone = BannerTone.SyncError,
                    message = stringResource(R.string.chat_agents_stale, formatInstant(phase.since)),
                    action = UiAction(stringResource(R.string.chat_try_again), actions.onRefresh),
                    modifier = Modifier.fillMaxWidth().testTag(ChatTags.AGENTS_STALE)
                )
            }
            AgentsList(state.agents, actions.onOpen)
        }
    }
}

@Composable
private fun AgentsList(agents: List<AgentProfile>, onOpen: (String) -> Unit) {
    Column(modifier = Modifier.testTag(ChatTags.AGENTS_LIST)) {
        SectionHeader(title = stringResource(R.string.chat_agents_section))
        AppCard(contentPadding = PaddingValues(horizontal = AppTheme.spacing.x4)) {
            agents.forEachIndexed { index, agent ->
                if (index > 0) HorizontalDivider(color = MaterialTheme.colorScheme.outlineVariant)
                ListRow(
                    title = agent.name,
                    details = RowDetails(
                        supporting = agent.description.takeIf { it.isNotBlank() },
                        secondarySupporting = agent.provider?.let {
                            stringResource(R.string.chat_agent_version_provider, agent.version, it.organization)
                        } ?: stringResource(R.string.chat_agent_version, agent.version),
                        chevron = true
                    ),
                    leading = { AgentAvatar(name = agent.name) },
                    onClick = { onOpen(agent.name) },
                    modifier = Modifier.testTag(ChatTags.agent(agent.name))
                )
            }
        }
    }
}
