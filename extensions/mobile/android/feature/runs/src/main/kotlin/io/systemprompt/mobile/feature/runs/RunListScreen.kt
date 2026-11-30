package io.systemprompt.mobile.feature.runs

import androidx.compose.foundation.horizontalScroll
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.FlowRow
import androidx.compose.foundation.layout.PaddingValues
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.widthIn
import androidx.compose.foundation.rememberScrollState
import androidx.compose.foundation.verticalScroll
import androidx.compose.material3.HorizontalDivider
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.platform.testTag
import androidx.compose.ui.res.stringResource
import androidx.compose.ui.semantics.heading
import androidx.compose.ui.semantics.semantics
import io.systemprompt.mobile.design.AppButton
import io.systemprompt.mobile.design.AppCard
import io.systemprompt.mobile.design.AppIconButton
import io.systemprompt.mobile.design.AppIcons
import io.systemprompt.mobile.design.AppTheme
import io.systemprompt.mobile.design.AppTopBar
import io.systemprompt.mobile.design.Banner
import io.systemprompt.mobile.design.BannerTone
import io.systemprompt.mobile.design.ButtonOptions
import io.systemprompt.mobile.design.ButtonVariant
import io.systemprompt.mobile.design.EmptyState
import io.systemprompt.mobile.design.ErrorState
import io.systemprompt.mobile.design.FilterPill
import io.systemprompt.mobile.design.IconAction
import io.systemprompt.mobile.design.ListRow
import io.systemprompt.mobile.design.LoadingSkeleton
import io.systemprompt.mobile.design.RowDetails
import io.systemprompt.mobile.design.SectionHeader
import io.systemprompt.mobile.design.StatusChip
import io.systemprompt.mobile.design.UiAction
import uniffi.systemprompt_mobile.ExecutionMode
import uniffi.systemprompt_mobile.FeaturePhase
import uniffi.systemprompt_mobile.RunFilter
import uniffi.systemprompt_mobile.RunListSnapshot
import uniffi.systemprompt_mobile.SessionState
import uniffi.systemprompt_mobile.SessionSummary

/**
 * runs.list: the person's runs under the filter the library holds, every state and mode RunFilter offers as a
 * chip (the library filters; this only sends the filter), and each phase: loading, empty, content, stale with
 * its time, error with a retry.
 */
@Composable
fun RunListScreen(
    state: RunListSnapshot,
    actions: RunListActions,
    navigation: IconAction?,
    modifier: Modifier = Modifier
) {
    Column(modifier = modifier.fillMaxSize().testTag(RunsTags.LIST)) {
        AppTopBar(title = stringResource(R.string.runs_title), navigation = navigation) {
            AppIconButton(
                icon = AppIcons.Schedule,
                contentDescription = stringResource(R.string.runs_schedules_open),
                onClick = actions.onSchedules,
                modifier = Modifier.testTag(RunsTags.OPEN_SCHEDULES)
            )
            AppIconButton(
                icon = AppIcons.Refresh,
                contentDescription = stringResource(R.string.runs_refresh),
                onClick = actions.onRefresh,
                modifier = Modifier.testTag(RunsTags.LIST_REFRESH)
            )
        }
        Column(
            modifier = Modifier
                .verticalScroll(rememberScrollState())
                .widthIn(max = AppTheme.spacing.contentMaxWidth)
                .fillMaxWidth()
                .align(Alignment.CenterHorizontally)
                .padding(horizontal = AppTheme.spacing.x4, vertical = AppTheme.spacing.x3),
            verticalArrangement = Arrangement.spacedBy(AppTheme.spacing.x4)
        ) {
            AppButton(
                text = stringResource(R.string.runs_start_open),
                onClick = actions.onStart,
                options = ButtonOptions(leadingIcon = AppIcons.Add),
                modifier = Modifier.fillMaxWidth().testTag(RunsTags.OPEN_START)
            )
            Filters(state.filter, actions.onFilter)
            ListBody(state, actions)
        }
    }
}

@Composable
private fun Filters(filter: RunFilter, onFilter: (RunFilter) -> Unit) {
    // Why: ten chips wrapped over several lines filled half the first screen, and button-height chips on one
    // line per group still took more room than the list's own action; one scrolling line of compact pills per
    // group keeps the runs in view.
    Column(
        modifier = Modifier.testTag(RunsTags.FILTERS),
        verticalArrangement = Arrangement.spacedBy(AppTheme.spacing.x1)
    ) {
        FilterRow(stringResource(R.string.runs_filter_state), RunsTags.FILTERS_STATE) {
            SessionState.entries.forEach { value ->
                FilterPill(
                    label = stringResource(value.label()),
                    selected = value in filter.states,
                    onToggle = { on ->
                        onFilter(filter.copy(states = toggled(SessionState.entries, filter.states, value, on)))
                    },
                    modifier = Modifier.testTag(RunsTags.stateFilter(value.name))
                )
            }
        }
        FilterRow(stringResource(R.string.runs_filter_mode), RunsTags.FILTERS_MODE) {
            ExecutionMode.entries.forEach { value ->
                FilterPill(
                    label = stringResource(value.label()),
                    selected = value in filter.modes,
                    onToggle = { on ->
                        onFilter(filter.copy(modes = toggled(ExecutionMode.entries, filter.modes, value, on)))
                    },
                    modifier = Modifier.testTag(RunsTags.modeFilter(value.name))
                )
            }
        }
    }
}

/** One filter group on a single line: its name, then its chips, scrolling sideways. */
@Composable
private fun FilterRow(label: String, tag: String, chips: @Composable () -> Unit) {
    Row(
        modifier = Modifier
            .fillMaxWidth()
            .horizontalScroll(rememberScrollState())
            .testTag(tag),
        horizontalArrangement = Arrangement.spacedBy(AppTheme.spacing.x2),
        verticalAlignment = Alignment.CenterVertically
    ) {
        Text(
            text = label,
            style = MaterialTheme.typography.labelMedium,
            color = MaterialTheme.colorScheme.onSurfaceVariant,
            modifier = Modifier.semantics { heading() }
        )
        chips()
    }
}

/** The filter's values with [value] turned on or off, in the order the contract declares them. */
internal fun <T> toggled(all: List<T>, chosen: List<T>, value: T, on: Boolean): List<T> =
    all.filter { if (it == value) on else it in chosen }

@Composable
private fun ListBody(state: RunListSnapshot, actions: RunListActions) {
    when (val phase = state.phase) {
        FeaturePhase.Loading -> LoadingSkeleton(
            rows = SKELETON_ROWS,
            modifier = Modifier.testTag(RunsTags.LIST_LOADING)
        )

        FeaturePhase.Empty -> {
            val filtered = state.filter.states.isNotEmpty() || state.filter.modes.isNotEmpty()
            EmptyState(
                icon = AppIcons.Runs,
                title = stringResource(if (filtered) R.string.runs_empty_filtered_title else R.string.runs_empty_title),
                body = stringResource(if (filtered) R.string.runs_empty_filtered_body else R.string.runs_empty_body),
                action = if (filtered) {
                    UiAction(stringResource(R.string.runs_filter_clear)) {
                        actions.onFilter(RunFilter(emptyList(), emptyList()))
                    }
                } else {
                    UiAction(stringResource(R.string.runs_refresh), actions.onRefresh)
                },
                modifier = Modifier.testTag(RunsTags.LIST_EMPTY)
            )
        }

        is FeaturePhase.Error -> ErrorState(
            title = stringResource(R.string.runs_list_error_title),
            body = faultText(phase.fault),
            retry = UiAction(stringResource(R.string.runs_retry), actions.onRefresh),
            modifier = Modifier.testTag(RunsTags.LIST_ERROR)
        )

        FeaturePhase.Content, FeaturePhase.Waiting, is FeaturePhase.Stale -> {
            if (phase is FeaturePhase.Stale) {
                Banner(
                    tone = BannerTone.SyncError,
                    message = stringResource(R.string.runs_stale, formatInstant(phase.since)),
                    action = UiAction(stringResource(R.string.runs_retry), actions.onRefresh),
                    modifier = Modifier.testTag(RunsTags.LIST_STALE)
                )
            }
            if (phase == FeaturePhase.Waiting) LoadingSkeleton(rows = 1)
            RunRows(state.runs, actions.onOpen)
            if (state.hasNextPage) {
                AppButton(
                    text = stringResource(R.string.runs_next_page),
                    onClick = actions.onNextPage,
                    variant = ButtonVariant.Secondary,
                    modifier = Modifier.fillMaxWidth().testTag(RunsTags.NEXT_PAGE)
                )
            }
        }
    }
}

@Composable
private fun RunRows(runs: List<SessionSummary>, onOpen: (String) -> Unit) {
    SectionHeader(title = stringResource(R.string.runs_section_runs))
    AppCard(
        contentPadding = PaddingValues(vertical = AppTheme.spacing.x1),
        modifier = Modifier.testTag(RunsTags.LIST_CONTENT)
    ) {
        runs.forEachIndexed { index, run ->
            if (index > 0) HorizontalDivider(color = MaterialTheme.colorScheme.outlineVariant)
            Column(modifier = Modifier.padding(horizontal = AppTheme.spacing.x4)) {
                ListRow(
                    title = run.title,
                    details = RowDetails(
                        supporting = stringResource(
                            R.string.runs_row_supporting,
                            run.agent,
                            stringResource(run.mode.label())
                        ),
                        chevron = true
                    ),
                    onClick = { onOpen(run.contextId) },
                    modifier = Modifier.testTag(RunsTags.row(run.contextId))
                )
                // Why: the state and the time share one line under the row while they fit, and the time moves under
                // the state when they do not, so a run stays a few lines tall at a large text size.
                FlowRow(
                    modifier = Modifier.padding(bottom = AppTheme.spacing.x3),
                    horizontalArrangement = Arrangement.spacedBy(AppTheme.spacing.x2),
                    verticalArrangement = Arrangement.spacedBy(AppTheme.spacing.x1)
                ) {
                    StatusChip(status = run.state.status(), label = stringResource(run.state.label()))
                    Text(
                        text = stringResource(R.string.runs_row_updated, formatInstant(run.updatedAt)),
                        style = MaterialTheme.typography.bodySmall,
                        color = MaterialTheme.colorScheme.onSurfaceVariant
                    )
                }
            }
        }
    }
}

private const val SKELETON_ROWS = 4
