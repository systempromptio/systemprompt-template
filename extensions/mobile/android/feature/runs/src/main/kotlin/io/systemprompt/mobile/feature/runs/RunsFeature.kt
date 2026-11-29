package io.systemprompt.mobile.feature.runs

import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.rememberScrollState
import androidx.compose.foundation.verticalScroll
import androidx.compose.runtime.Composable
import androidx.compose.ui.Modifier
import androidx.compose.ui.platform.testTag
import androidx.compose.ui.res.stringResource
import io.systemprompt.mobile.design.AppIcons
import io.systemprompt.mobile.design.AppTheme
import io.systemprompt.mobile.design.AppTopBar
import io.systemprompt.mobile.design.EmptyState
import io.systemprompt.mobile.design.IconAction
import io.systemprompt.mobile.feature.api.FeatureContext
import io.systemprompt.mobile.feature.api.FeatureDestination
import io.systemprompt.mobile.feature.api.FeatureEntry
import io.systemprompt.mobile.feature.api.Placement
import io.systemprompt.mobile.feature.api.Routes
import uniffi.systemprompt_mobile.Feature

/** The runs feature's entry: what the shell registers. Its screens are a placeholder for now. */
object RunsFeature : FeatureEntry {
    override val feature = Feature.RUNS
    override val title = R.string.runs_title
    override val icon = AppIcons.Runs
    override val placement = Placement.Tab
    override val destinations = listOf(
        FeatureDestination(Routes.RUNS) { RunsPlaceholder(it, null) },
        FeatureDestination(Routes.RUN) { RunsPlaceholder(it, it.arguments["contextId"]) }
    )

    /** The tag of the placeholder screen, for the tests. */
    const val SCREEN_TAG = "runs.placeholder"
}

@Composable
private fun RunsPlaceholder(context: FeatureContext, opened: String?) {
    Column(modifier = Modifier.fillMaxSize().testTag(RunsFeature.SCREEN_TAG)) {
        AppTopBar(
            title = stringResource(R.string.runs_title),
            navigation = if (context.host.canGoBack) {
                IconAction(AppIcons.Back, stringResource(R.string.runs_back), context.host::back)
            } else {
                null
            }
        )
        Column(
            modifier = Modifier
                .verticalScroll(rememberScrollState())
                .padding(AppTheme.spacing.x4)
        ) {
            EmptyState(
                icon = AppIcons.Runs,
                title = stringResource(R.string.runs_placeholder_title),
                body = opened?.let { stringResource(R.string.runs_placeholder_opened, it) }
                    ?: stringResource(R.string.runs_placeholder_body)
            )
        }
    }
}
