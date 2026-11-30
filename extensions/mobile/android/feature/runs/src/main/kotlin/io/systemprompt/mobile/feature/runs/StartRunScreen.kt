package io.systemprompt.mobile.feature.runs

import androidx.annotation.StringRes
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.imePadding
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.widthIn
import androidx.compose.foundation.rememberScrollState
import androidx.compose.foundation.verticalScroll
import androidx.compose.runtime.Composable
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.saveable.Saver
import androidx.compose.runtime.saveable.listSaver
import androidx.compose.runtime.saveable.rememberSaveable
import androidx.compose.runtime.setValue
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.platform.testTag
import androidx.compose.ui.res.stringResource
import io.systemprompt.mobile.design.AppButton
import io.systemprompt.mobile.design.AppCard
import io.systemprompt.mobile.design.AppTextField
import io.systemprompt.mobile.design.AppTheme
import io.systemprompt.mobile.design.AppTopBar
import io.systemprompt.mobile.design.ButtonOptions
import io.systemprompt.mobile.design.ButtonVariant
import io.systemprompt.mobile.design.FieldOptions
import io.systemprompt.mobile.design.IconAction
import io.systemprompt.mobile.design.LoadingSkeleton
import io.systemprompt.mobile.design.Notice
import io.systemprompt.mobile.design.NoticeTone
import io.systemprompt.mobile.design.SectionHeader
import io.systemprompt.mobile.design.SegmentedTabs
import uniffi.systemprompt_mobile.FeaturePhase
import uniffi.systemprompt_mobile.ModeAvailability
import uniffi.systemprompt_mobile.ModeUnavailable
import uniffi.systemprompt_mobile.RunListSnapshot
import uniffi.systemprompt_mobile.RunStart
import uniffi.systemprompt_mobile.StartRemoteSessionRequest
import uniffi.systemprompt_mobile.WorkspaceSource

/**
 * runs.start: a Remote run of an agent with a prompt and a workspace (none, or a repository checkout). Whether
 * the instance offers Remote to this phone is the library's (can_start): unknown, not enabled, or offered. The
 * start is sent once while one is in flight; its outcome, and an address the library refused before sending, are
 * drawn here.
 */
@Composable
fun StartRunScreen(
    state: RunListSnapshot,
    refusal: RequestRefusal?,
    actions: StartRunActions,
    navigation: IconAction?,
    modifier: Modifier = Modifier
) {
    Column(modifier = modifier.fillMaxSize().imePadding().testTag(RunsTags.START)) {
        AppTopBar(title = stringResource(R.string.runs_start_title), navigation = navigation)
        Column(
            modifier = Modifier
                .verticalScroll(rememberScrollState())
                .widthIn(max = AppTheme.spacing.contentMaxWidth)
                .fillMaxWidth()
                .align(Alignment.CenterHorizontally)
                .padding(horizontal = AppTheme.spacing.x4, vertical = AppTheme.spacing.x3),
            verticalArrangement = Arrangement.spacedBy(AppTheme.spacing.x4)
        ) {
            when (val availability = state.startAvailability) {
                null -> if (state.phase == FeaturePhase.Loading) {
                    LoadingSkeleton(rows = 2, modifier = Modifier.testTag(RunsTags.START_LOADING))
                } else {
                    Notice(
                        tone = NoticeTone.Info,
                        title = stringResource(R.string.runs_start_unknown_title),
                        body = stringResource(R.string.runs_start_unknown_body),
                        modifier = Modifier.testTag(RunsTags.START_UNKNOWN)
                    )
                    AppButton(
                        text = stringResource(R.string.runs_retry),
                        onClick = actions.onRefresh,
                        variant = ButtonVariant.Secondary,
                        modifier = Modifier.fillMaxWidth()
                    )
                }

                is ModeAvailability.Unavailable -> Notice(
                    tone = NoticeTone.Info,
                    title = stringResource(R.string.runs_start_unavailable_title),
                    body = stringResource(availability.reason.explanation()),
                    modifier = Modifier.testTag(RunsTags.START_UNAVAILABLE)
                )

                ModeAvailability.Available -> StartForm(state, refusal, actions)
            }
        }
    }
}

@Composable
private fun StartForm(state: RunListSnapshot, refusal: RequestRefusal?, actions: StartRunActions) {
    var agent by rememberSaveable { mutableStateOf("") }
    var prompt by rememberSaveable { mutableStateOf("") }
    val workspace = rememberWorkspaceDraft()
    state.started?.let { Outcome(it, actions.onOpen) }
    AppTextField(
        value = agent,
        onValueChange = { agent = it },
        label = stringResource(R.string.runs_field_agent),
        options = FieldOptions(
            placeholder = stringResource(R.string.runs_field_agent_placeholder),
            inputModifier = Modifier.testTag(RunsTags.START_AGENT)
        ),
        modifier = Modifier.fillMaxWidth()
    )
    AppTextField(
        value = prompt,
        onValueChange = { prompt = it },
        label = stringResource(R.string.runs_field_prompt),
        options = FieldOptions(
            placeholder = stringResource(R.string.runs_field_prompt_placeholder),
            inputModifier = Modifier.testTag(RunsTags.START_PROMPT)
        ),
        modifier = Modifier.fillMaxWidth()
    )
    WorkspaceFields(workspace, refusal, RunsTags.START_WORKSPACE)
    AppButton(
        text = stringResource(if (state.starting) R.string.runs_starting else R.string.runs_start),
        onClick = {
            actions.onStart(
                StartRemoteSessionRequest(agent = agent.trim(), prompt = prompt, workspace = workspace.source())
            )
        },
        options = ButtonOptions(enabled = agent.isNotBlank() && prompt.isNotBlank(), loading = state.starting),
        modifier = Modifier.fillMaxWidth().testTag(RunsTags.START_SEND)
    )
}

@Composable
private fun Outcome(started: RunStart, onOpen: (String) -> Unit) {
    when (started) {
        is RunStart.Started -> AppCard(modifier = Modifier.testTag(RunsTags.START_STARTED)) {
            Column(verticalArrangement = Arrangement.spacedBy(AppTheme.spacing.x3)) {
                Notice(
                    tone = NoticeTone.Info,
                    title = stringResource(R.string.runs_started_title),
                    body = stringResource(R.string.runs_started_body, stringResource(started.session.mode.label()))
                )
                AppButton(
                    text = stringResource(R.string.runs_started_open),
                    onClick = { onOpen(started.session.contextId) },
                    modifier = Modifier.fillMaxWidth().testTag(RunsTags.START_OPEN_STARTED)
                )
            }
        }

        is RunStart.Refused -> Notice(
            tone = NoticeTone.Critical,
            title = stringResource(R.string.runs_start_refused_title),
            body = faultText(started.fault),
            modifier = Modifier.testTag(RunsTags.START_REFUSED)
        )
    }
}

/** The workspace a run or a schedule starts in, as the person is filling it in. */
class WorkspaceDraft(repository: Boolean, address: String, gitRef: String) {
    var repository by mutableStateOf(repository)
    var address by mutableStateOf(address)
    var gitRef by mutableStateOf(gitRef)

    fun source(): WorkspaceSource = if (repository) {
        WorkspaceSource.RepositoryCheckout(
            uniffi.systemprompt_mobile.RepositoryCheckout(repository = address.trim(), gitRef = gitRef.trim())
        )
    } else {
        WorkspaceSource.None
    }

    companion object {
        val Saver: Saver<WorkspaceDraft, Any> = listSaver(
            save = { listOf(it.repository, it.address, it.gitRef) },
            restore = { WorkspaceDraft(it[0] as Boolean, it[1] as String, it[2] as String) }
        )
    }
}

@Composable
internal fun rememberWorkspaceDraft(): WorkspaceDraft = rememberSaveable(saver = WorkspaceDraft.Saver) {
    WorkspaceDraft(repository = false, address = "", gitRef = DEFAULT_REF)
}

@Composable
internal fun WorkspaceFields(draft: WorkspaceDraft, refusal: RequestRefusal?, tag: String) {
    Column(verticalArrangement = Arrangement.spacedBy(AppTheme.spacing.x3)) {
        SectionHeader(title = stringResource(R.string.runs_field_workspace))
        SegmentedTabs(
            labels = listOf(
                stringResource(R.string.runs_workspace_none),
                stringResource(R.string.runs_workspace_repository)
            ),
            selected = if (draft.repository) 1 else 0,
            onSelect = { draft.repository = it == 1 },
            tags = listOf("$tag.none", "$tag.repository")
        )
        if (draft.repository) {
            AppTextField(
                value = draft.address,
                onValueChange = { draft.address = it },
                label = stringResource(R.string.runs_field_repository),
                options = FieldOptions(
                    placeholder = stringResource(R.string.runs_field_repository_placeholder),
                    helper = stringResource(R.string.runs_field_repository_helper),
                    error = if (refusal == RequestRefusal.AddressHasCredentials) {
                        stringResource(R.string.runs_field_repository_credentials)
                    } else {
                        null
                    },
                    inputModifier = Modifier.testTag("$tag.address"),
                    errorModifier = Modifier.testTag("$tag.address_error")
                ),
                modifier = Modifier.fillMaxWidth()
            )
            AppTextField(
                value = draft.gitRef,
                onValueChange = { draft.gitRef = it },
                label = stringResource(R.string.runs_field_git_ref),
                options = FieldOptions(inputModifier = Modifier.testTag("$tag.ref")),
                modifier = Modifier.fillMaxWidth()
            )
        }
    }
}

private const val DEFAULT_REF = "main"

/** Why a Remote run cannot be started from this phone, as the sentence under the start screen's notice. */
@StringRes
internal fun ModeUnavailable.explanation(): Int = when (this) {
    ModeUnavailable.NOT_ON_THIS_SURFACE -> R.string.runs_start_unavailable_surface
    ModeUnavailable.NOT_ENABLED_ON_THIS_INSTANCE -> R.string.runs_start_unavailable_not_enabled
    ModeUnavailable.NO_SANDBOX_BACKEND -> R.string.runs_start_unavailable_no_sandbox
    ModeUnavailable.DISABLED_BY_INSTANCE -> R.string.runs_start_unavailable_by_instance
    ModeUnavailable.DISABLED_BY_ADMINISTRATOR -> R.string.runs_start_unavailable_by_administrator
}
