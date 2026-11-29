package io.systemprompt.mobile.feature.runs

import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.FlowRow
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.imePadding
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.widthIn
import androidx.compose.foundation.rememberScrollState
import androidx.compose.foundation.verticalScroll
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.saveable.rememberSaveable
import androidx.compose.runtime.setValue
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.platform.testTag
import androidx.compose.ui.res.stringResource
import androidx.compose.ui.text.font.FontFamily
import io.systemprompt.mobile.design.AppButton
import io.systemprompt.mobile.design.AppCard
import io.systemprompt.mobile.design.AppIconButton
import io.systemprompt.mobile.design.AppIcons
import io.systemprompt.mobile.design.AppTextField
import io.systemprompt.mobile.design.AppTheme
import io.systemprompt.mobile.design.AppTopBar
import io.systemprompt.mobile.design.Banner
import io.systemprompt.mobile.design.BannerTone
import io.systemprompt.mobile.design.ButtonOptions
import io.systemprompt.mobile.design.ButtonVariant
import io.systemprompt.mobile.design.EmptyState
import io.systemprompt.mobile.design.ErrorState
import io.systemprompt.mobile.design.FieldOptions
import io.systemprompt.mobile.design.IconAction
import io.systemprompt.mobile.design.LoadingSkeleton
import io.systemprompt.mobile.design.Notice
import io.systemprompt.mobile.design.NoticeTone
import io.systemprompt.mobile.design.RunStatus
import io.systemprompt.mobile.design.SectionHeader
import io.systemprompt.mobile.design.StatusChip
import io.systemprompt.mobile.design.UiAction
import uniffi.systemprompt_mobile.CreateScheduleRequest
import uniffi.systemprompt_mobile.FeatureFault
import uniffi.systemprompt_mobile.FeaturePhase
import uniffi.systemprompt_mobile.RunSchedulesSnapshot
import uniffi.systemprompt_mobile.ScheduleCadence
import uniffi.systemprompt_mobile.ScheduleOutcome
import uniffi.systemprompt_mobile.ScheduleState
import uniffi.systemprompt_mobile.ScheduleSummary
import uniffi.systemprompt_mobile.WorkspaceSource

/**
 * runs.schedules: the person's schedules with their state (active, or paused by its owner or after repeated
 * failures), the outcome of the last change (saved, fired a run, refused), a change in flight on each one, and a
 * new schedule on a cron cadence, the one cadence the contract offers.
 */
@Composable
fun SchedulesScreen(
    state: RunSchedulesSnapshot,
    refusal: RequestRefusal?,
    actions: SchedulesActions,
    navigation: IconAction?,
    modifier: Modifier = Modifier
) {
    Column(modifier = modifier.fillMaxSize().imePadding().testTag(RunsTags.SCHEDULES)) {
        AppTopBar(title = stringResource(R.string.runs_schedules_title), navigation = navigation) {
            AppIconButton(
                icon = AppIcons.Refresh,
                contentDescription = stringResource(R.string.runs_refresh),
                onClick = actions.onRefresh,
                modifier = Modifier.testTag(RunsTags.SCHEDULES_REFRESH)
            )
        }
        Column(
            modifier = Modifier
                .weight(1f)
                .verticalScroll(rememberScrollState())
                .widthIn(max = AppTheme.spacing.contentMaxWidth)
                .fillMaxWidth()
                .align(Alignment.CenterHorizontally)
                .padding(horizontal = AppTheme.spacing.x4, vertical = AppTheme.spacing.x3),
            verticalArrangement = Arrangement.spacedBy(AppTheme.spacing.x4)
        ) {
            SchedulesBody(state, actions)
            CreateSchedule(creating = null in state.changing, refusal = refusal, onCreate = actions.onCreate)
        }
        // Why: a refused change to a schedule is drawn on its card; only a refused create, and saves and fires, are
        // drawn here.
        state.lastChange?.takeUnless { it is ScheduleOutcome.Refused && it.schedule != null }?.let {
            LastChange(
                it,
                state.schedules,
                actions.onOpenRun,
                Modifier
                    .widthIn(max = AppTheme.spacing.contentMaxWidth)
                    .fillMaxWidth()
                    .align(Alignment.CenterHorizontally)
                    .padding(horizontal = AppTheme.spacing.x4, vertical = AppTheme.spacing.x2)
            )
        }
    }
}

@Composable
private fun SchedulesBody(state: RunSchedulesSnapshot, actions: SchedulesActions) {
    when (val phase = state.phase) {
        FeaturePhase.Loading -> LoadingSkeleton(
            rows = SKELETON_ROWS,
            modifier = Modifier.testTag(RunsTags.SCHEDULES_LOADING)
        )

        FeaturePhase.Empty -> EmptyState(
            icon = AppIcons.Schedule,
            title = stringResource(R.string.runs_schedules_empty_title),
            body = stringResource(R.string.runs_schedules_empty_body),
            modifier = Modifier.testTag(RunsTags.SCHEDULES_EMPTY)
        )

        is FeaturePhase.Error -> ErrorState(
            title = stringResource(R.string.runs_schedules_error_title),
            body = faultText(phase.fault),
            retry = UiAction(stringResource(R.string.runs_retry), actions.onRefresh),
            modifier = Modifier.testTag(RunsTags.SCHEDULES_ERROR)
        )

        FeaturePhase.Content, FeaturePhase.Waiting, is FeaturePhase.Stale -> {
            if (phase is FeaturePhase.Stale) {
                Banner(
                    tone = BannerTone.SyncError,
                    message = stringResource(R.string.runs_schedules_stale, formatInstant(phase.since)),
                    action = UiAction(stringResource(R.string.runs_retry), actions.onRefresh),
                    modifier = Modifier.testTag(RunsTags.SCHEDULES_STALE)
                )
            }
            SectionHeader(title = stringResource(R.string.runs_schedules_section))
            val refused = state.lastChange as? ScheduleOutcome.Refused
            state.schedules.forEach { schedule ->
                ScheduleCard(
                    schedule,
                    ScheduleCardState(
                        changing = schedule.id in state.changing,
                        refused = refused?.takeIf { it.schedule == schedule.id }?.fault
                    ),
                    actions
                )
            }
        }
    }
}

/** What a schedule's card shows beyond the schedule: a change in flight, and why its last change was refused. */
private data class ScheduleCardState(val changing: Boolean, val refused: FeatureFault?)

@Composable
private fun ScheduleCard(schedule: ScheduleSummary, card: ScheduleCardState, actions: SchedulesActions) {
    val changing = card.changing
    AppCard(modifier = Modifier.testTag(RunsTags.schedule(schedule.id))) {
        Column(verticalArrangement = Arrangement.spacedBy(AppTheme.spacing.x2)) {
            Text(text = schedule.name, style = MaterialTheme.typography.titleMedium)
            when (val scheduleState = schedule.state) {
                ScheduleState.Active -> StatusChip(
                    status = RunStatus.Running,
                    label = stringResource(R.string.runs_schedule_active)
                )

                is ScheduleState.Paused -> StatusChip(
                    status = RunStatus.Waiting,
                    label = stringResource(scheduleState.reason.label()),
                    modifier = Modifier.testTag(RunsTags.schedulePaused(schedule.id))
                )
            }
            Detail(stringResource(R.string.runs_schedule_agent, schedule.agent))
            CadenceLines(schedule.cadence.cron)
            Detail(
                when (val workspace = schedule.workspace) {
                    is WorkspaceSource.RepositoryCheckout -> stringResource(
                        R.string.runs_schedule_workspace_repository,
                        workspace.v1.repository,
                        workspace.v1.gitRef
                    )

                    is WorkspaceSource.UploadedBundle -> stringResource(R.string.runs_schedule_workspace_bundle)

                    WorkspaceSource.None -> stringResource(R.string.runs_schedule_workspace_none)
                }
            )
            schedule.nextFireAt?.let { Detail(stringResource(R.string.runs_schedule_next, formatInstant(it))) }
            schedule.lastFiredAt?.let { Detail(stringResource(R.string.runs_schedule_last, formatInstant(it))) }
            FlowRow(
                horizontalArrangement = Arrangement.spacedBy(AppTheme.spacing.x2),
                verticalArrangement = Arrangement.spacedBy(AppTheme.spacing.x2)
            ) {
                val paused = schedule.state is ScheduleState.Paused
                AppButton(
                    text = stringResource(if (paused) R.string.runs_schedule_resume else R.string.runs_schedule_pause),
                    onClick = { if (paused) actions.onResume(schedule.id) else actions.onPause(schedule.id) },
                    variant = ButtonVariant.Secondary,
                    options = ButtonOptions(enabled = !changing),
                    modifier = Modifier.testTag(RunsTags.schedulePause(schedule.id))
                )
                AppButton(
                    text = stringResource(R.string.runs_schedule_run_now),
                    onClick = { actions.onRunNow(schedule.id) },
                    variant = ButtonVariant.Secondary,
                    options = ButtonOptions(loading = changing, leadingIcon = AppIcons.Runs),
                    modifier = Modifier.testTag(RunsTags.scheduleRunNow(schedule.id))
                )
            }
            card.refused?.let { CardRefusal(schedule.id, it) }
        }
    }
}

/** The cadence in words, with its cron expression as a quiet fixed-width line under it; the cron alone otherwise. */
@Composable
private fun CadenceLines(cron: String) {
    val words = cadenceText(cron)
    if (words == null) {
        Detail(stringResource(R.string.runs_schedule_cadence, cron))
        return
    }
    Column {
        Detail(stringResource(R.string.runs_schedule_cadence, words))
        Text(
            text = stringResource(R.string.runs_schedule_cron, cron),
            style = MaterialTheme.typography.labelSmall.copy(fontFamily = FontFamily.Monospace),
            color = MaterialTheme.colorScheme.onSurfaceVariant
        )
    }
}

/** Why the last change to schedule [id] was refused, on its card. */
@Composable
private fun CardRefusal(id: String, fault: FeatureFault) {
    Notice(
        tone = NoticeTone.Critical,
        title = stringResource(R.string.runs_schedule_refused_title),
        body = faultText(fault),
        modifier = Modifier.testTag(RunsTags.SCHEDULE_REFUSED_ON + id)
    )
}

@Composable
private fun Detail(text: String) {
    Text(text = text, style = MaterialTheme.typography.bodyMedium, color = MaterialTheme.colorScheme.onSurfaceVariant)
}

@Composable
private fun LastChange(
    outcome: ScheduleOutcome,
    schedules: List<ScheduleSummary>,
    onOpenRun: (String) -> Unit,
    modifier: Modifier = Modifier
) {
    fun nameOf(id: String): String = schedules.firstOrNull { it.id == id }?.name ?: id
    when (outcome) {
        is ScheduleOutcome.Saved -> Notice(
            tone = NoticeTone.Info,
            title = stringResource(R.string.runs_schedule_saved_title),
            body = stringResource(R.string.runs_schedule_saved_body, nameOf(outcome.schedule)),
            icon = AppIcons.Check,
            modifier = modifier.testTag(RunsTags.SCHEDULE_SAVED)
        )

        is ScheduleOutcome.Fired -> AppCard(modifier = modifier.testTag(RunsTags.SCHEDULE_FIRED)) {
            Column(verticalArrangement = Arrangement.spacedBy(AppTheme.spacing.x3)) {
                Notice(
                    tone = NoticeTone.Info,
                    title = stringResource(R.string.runs_schedule_fired_title),
                    body = stringResource(R.string.runs_schedule_fired_body, nameOf(outcome.schedule)),
                    icon = AppIcons.Runs
                )
                AppButton(
                    text = stringResource(R.string.runs_started_open),
                    onClick = { onOpenRun(outcome.run.contextId) },
                    modifier = Modifier.fillMaxWidth().testTag(RunsTags.SCHEDULE_OPEN_RUN)
                )
            }
        }

        is ScheduleOutcome.Refused -> Notice(
            tone = NoticeTone.Critical,
            title = stringResource(R.string.runs_schedule_refused_title),
            body = faultText(outcome.fault),
            modifier = modifier.testTag(RunsTags.SCHEDULE_REFUSED)
        )
    }
}

@Composable
private fun CreateSchedule(creating: Boolean, refusal: RequestRefusal?, onCreate: (CreateScheduleRequest) -> Unit) {
    var open by rememberSaveable { mutableStateOf(false) }
    var name by rememberSaveable { mutableStateOf("") }
    var agent by rememberSaveable { mutableStateOf("") }
    var prompt by rememberSaveable { mutableStateOf("") }
    var cron by rememberSaveable { mutableStateOf("") }
    val workspace = rememberWorkspaceDraft()
    if (!open) {
        AppButton(
            text = stringResource(R.string.runs_schedule_new),
            onClick = { open = true },
            variant = ButtonVariant.Secondary,
            options = ButtonOptions(leadingIcon = AppIcons.Add),
            modifier = Modifier.fillMaxWidth().testTag(RunsTags.SCHEDULE_NEW)
        )
        return
    }
    AppCard(modifier = Modifier.testTag(RunsTags.SCHEDULE_FORM)) {
        Column(verticalArrangement = Arrangement.spacedBy(AppTheme.spacing.x3)) {
            SectionHeader(title = stringResource(R.string.runs_schedule_new))
            Field(name, { name = it }, R.string.runs_field_schedule_name, RunsTags.SCHEDULE_NAME)
            Field(agent, { agent = it }, R.string.runs_field_agent, RunsTags.SCHEDULE_AGENT)
            Field(prompt, { prompt = it }, R.string.runs_field_prompt, RunsTags.SCHEDULE_PROMPT)
            AppTextField(
                value = cron,
                onValueChange = { cron = it },
                label = stringResource(R.string.runs_field_cron),
                options = FieldOptions(
                    placeholder = stringResource(R.string.runs_field_cron_placeholder),
                    helper = stringResource(R.string.runs_field_cron_helper),
                    inputModifier = Modifier.testTag(RunsTags.SCHEDULE_CRON)
                ),
                modifier = Modifier.fillMaxWidth()
            )
            WorkspaceFields(workspace, refusal, RunsTags.SCHEDULE_WORKSPACE)
            AppButton(
                text = stringResource(if (creating) R.string.runs_schedule_creating else R.string.runs_schedule_create),
                onClick = {
                    onCreate(
                        CreateScheduleRequest(
                            name = name.trim(),
                            agent = agent.trim(),
                            prompt = prompt,
                            workspace = workspace.source(),
                            cadence = ScheduleCadence(cron = cron.trim())
                        )
                    )
                },
                options = ButtonOptions(
                    enabled = listOf(name, agent, prompt, cron).all { it.isNotBlank() },
                    loading = creating
                ),
                modifier = Modifier.fillMaxWidth().testTag(RunsTags.SCHEDULE_CREATE)
            )
        }
    }
}

@Composable
private fun Field(value: String, onChange: (String) -> Unit, label: Int, tag: String) {
    AppTextField(
        value = value,
        onValueChange = onChange,
        label = stringResource(label),
        options = FieldOptions(inputModifier = Modifier.testTag(tag)),
        modifier = Modifier.fillMaxWidth()
    )
}

private const val SKELETON_ROWS = 3
