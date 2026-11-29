package io.systemprompt.mobile.feature.chat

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

/** The chat feature's entry: what the shell registers. Its screens are a placeholder for now. */
object ChatFeature : FeatureEntry {
    override val feature = Feature.CHAT
    override val title = R.string.chat_title
    override val icon = AppIcons.Chat
    override val placement = Placement.Tab
    override val destinations = listOf(
        FeatureDestination(Routes.CHAT) { ChatPlaceholder(it, null) },
        FeatureDestination(Routes.CHAT_AGENT) { ChatPlaceholder(it, it.arguments["agent"]) }
    )

    /** The tag of the placeholder screen, for the tests. */
    const val SCREEN_TAG = "chat.placeholder"
}

@Composable
private fun ChatPlaceholder(context: FeatureContext, opened: String?) {
    Column(modifier = Modifier.fillMaxSize().testTag(ChatFeature.SCREEN_TAG)) {
        AppTopBar(
            title = stringResource(R.string.chat_title),
            navigation = if (context.host.canGoBack) {
                IconAction(AppIcons.Back, stringResource(R.string.chat_back), context.host::back)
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
                icon = AppIcons.Chat,
                title = stringResource(R.string.chat_placeholder_title),
                body = opened?.let { stringResource(R.string.chat_placeholder_opened, it) }
                    ?: stringResource(R.string.chat_placeholder_body)
            )
        }
    }
}
