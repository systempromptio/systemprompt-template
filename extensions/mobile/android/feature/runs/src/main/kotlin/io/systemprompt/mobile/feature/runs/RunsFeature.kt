package io.systemprompt.mobile.feature.runs

import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.padding
import androidx.compose.runtime.Composable
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.runtime.getValue
import androidx.compose.runtime.remember
import androidx.compose.ui.Modifier
import androidx.compose.ui.res.stringResource
import androidx.lifecycle.compose.collectAsStateWithLifecycle
import androidx.lifecycle.viewmodel.compose.viewModel
import io.systemprompt.mobile.design.AppIcons
import io.systemprompt.mobile.design.AppTheme
import io.systemprompt.mobile.design.AppTopBar
import io.systemprompt.mobile.design.ErrorState
import io.systemprompt.mobile.design.IconAction
import io.systemprompt.mobile.design.UiAction
import io.systemprompt.mobile.feature.api.FeatureContext
import io.systemprompt.mobile.feature.api.FeatureDestination
import io.systemprompt.mobile.feature.api.FeatureEntry
import io.systemprompt.mobile.feature.api.Placement
import io.systemprompt.mobile.feature.api.Routes
import uniffi.systemprompt_mobile.Feature
import uniffi.systemprompt_mobile.MobileException
import uniffi.systemprompt_mobile.Runs

/** The runs feature's entry: the run list (its root), one run, starting a run and the schedules. */
object RunsFeature : FeatureEntry {
    override val feature = Feature.RUNS
    override val title = R.string.runs_title
    override val icon = AppIcons.Runs
    override val placement = Placement.Tab
    override val destinations = listOf(
        FeatureDestination(Routes.RUNS) { RunListDestination(it) },
        FeatureDestination(Routes.RUN) { RunDestination(it, checkNotNull(it.arguments["contextId"])) },
        FeatureDestination(Routes.RUNS_START) { StartDestination(it) },
        FeatureDestination(Routes.RUNS_SCHEDULES) { SchedulesDestination(it) }
    )
}

@Composable
private fun back(context: FeatureContext): IconAction? = if (context.host.canGoBack) {
    IconAction(AppIcons.Back, stringResource(R.string.runs_back), context.host::back)
} else {
    null
}

/** The runs slice of the session, or why the library would not give it out. */
@Composable
private fun rememberRuns(context: FeatureContext): Result<Runs> = remember(context.host.app) {
    runCatching { context.host.app.runs() }
}

@Composable
private fun Unavailable(context: FeatureContext, error: Throwable) {
    Column(modifier = Modifier.fillMaxSize()) {
        AppTopBar(title = stringResource(R.string.runs_title), navigation = back(context))
        ErrorState(
            title = stringResource(R.string.runs_open_error_title),
            body = stringResource((error as? MobileException)?.let { openErrorText(it) } ?: R.string.runs_open_failed),
            retry = UiAction(stringResource(R.string.runs_back)) { context.host.back() },
            modifier = Modifier.padding(AppTheme.spacing.x4)
        )
    }
}

@Composable
private fun runListModel(runs: Runs): RunListViewModel =
    viewModel(key = RunListViewModel.KEY, factory = RunListViewModel.factory { runs.list() })

@Composable
private fun RunListDestination(context: FeatureContext) {
    val runs = rememberRuns(context).getOrElse { return Unavailable(context, it) }
    val model = runListModel(runs)
    val state by model.state.collectAsStateWithLifecycle()
    RunListScreen(
        state = state,
        actions = RunListActions(
            onOpen = { context.host.navigate(Routes.run(it)) },
            onStart = { context.host.navigate(Routes.RUNS_START) },
            onSchedules = { context.host.navigate(Routes.RUNS_SCHEDULES) },
            onFilter = model::setFilter,
            onRefresh = model::refresh,
            onNextPage = model::nextPage
        ),
        navigation = back(context)
    )
}

@Composable
private fun RunDestination(context: FeatureContext, contextId: String) {
    val runs = rememberRuns(context).getOrElse { return Unavailable(context, it) }
    val model: RunDetailViewModel = viewModel(
        key = RunDetailViewModel.key(contextId),
        factory = RunDetailViewModel.factory { runs.open(contextId) }
    )
    val state by model.state.collectAsStateWithLifecycle()
    RunDetailScreen(
        opening = state,
        actions = RunDetailActions(
            onRefresh = model::refresh,
            onCancel = model::cancel,
            onSteer = model::steer,
            onApprovals = { context.host.navigate(Routes.APPROVALS) },
            onReopen = model::reopen
        ),
        navigation = back(context)
    )
}

@Composable
private fun StartDestination(context: FeatureContext) {
    val runs = rememberRuns(context).getOrElse { return Unavailable(context, it) }
    val model = runListModel(runs)
    val state by model.state.collectAsStateWithLifecycle()
    val refusal by model.refusal.collectAsStateWithLifecycle()
    LaunchedEffect(Unit) { if (state.startAvailability == null) model.refresh() }
    StartRunScreen(
        state = state,
        refusal = refusal,
        actions = StartRunActions(
            onStart = model::start,
            onOpen = { context.host.navigate(Routes.run(it)) },
            onRefresh = model::refresh
        ),
        navigation = back(context)
    )
}

@Composable
private fun SchedulesDestination(context: FeatureContext) {
    val runs = rememberRuns(context).getOrElse { return Unavailable(context, it) }
    val model: RunSchedulesViewModel =
        viewModel(key = RunSchedulesViewModel.KEY, factory = RunSchedulesViewModel.factory { runs.schedules() })
    val state by model.state.collectAsStateWithLifecycle()
    val refusal by model.refusal.collectAsStateWithLifecycle()
    SchedulesScreen(
        state = state,
        refusal = refusal,
        actions = SchedulesActions(
            onCreate = model::create,
            onPause = model::pause,
            onResume = model::resume,
            onRunNow = model::runNow,
            onOpenRun = { context.host.navigate(Routes.run(it)) },
            onRefresh = model::refresh
        ),
        navigation = back(context)
    )
}
