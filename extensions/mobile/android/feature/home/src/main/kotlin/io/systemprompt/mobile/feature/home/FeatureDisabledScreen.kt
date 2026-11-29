package io.systemprompt.mobile.feature.home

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
import uniffi.systemprompt_mobile.Feature

/**
 * shell.feature_disabled.disabled: a feature this build includes and the instance has turned off for this app.
 * [onBack] is null when the screen is a tab's root.
 */
@Composable
fun FeatureDisabledScreen(feature: Feature, onBack: (() -> Unit)?, modifier: Modifier = Modifier) {
    val name = stringResource(feature.title())
    Column(modifier = modifier.fillMaxSize().testTag(HomeTags.FEATURE_DISABLED)) {
        AppTopBar(
            title = name,
            navigation = onBack?.let { IconAction(AppIcons.Back, stringResource(R.string.home_back), it) }
        )
        Column(
            modifier = Modifier
                .verticalScroll(rememberScrollState())
                .padding(AppTheme.spacing.x4)
        ) {
            EmptyState(
                icon = AppIcons.Lock,
                title = stringResource(R.string.home_disabled_title, name),
                body = stringResource(R.string.home_disabled_body, name),
                modifier = Modifier.testTag(HomeTags.FEATURE_DISABLED_BODY)
            )
        }
    }
}
