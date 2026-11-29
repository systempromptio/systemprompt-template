package io.systemprompt.mobile.feature.documents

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

/** The documents feature's entry: what the shell registers. Its screens are a placeholder for now. */
object DocumentsFeature : FeatureEntry {
    override val feature = Feature.DOCUMENTS
    override val title = R.string.documents_title
    override val icon = AppIcons.Document
    override val placement = Placement.TopBar
    override val destinations = listOf(
        FeatureDestination(Routes.DOCUMENTS) { DocumentsPlaceholder(it, null) },
        FeatureDestination(Routes.DOCUMENT) { DocumentsPlaceholder(it, it.arguments["documentId"]) }
    )

    /** The tag of the placeholder screen, for the tests. */
    const val SCREEN_TAG = "documents.placeholder"
}

@Composable
private fun DocumentsPlaceholder(context: FeatureContext, opened: String?) {
    Column(modifier = Modifier.fillMaxSize().testTag(DocumentsFeature.SCREEN_TAG)) {
        AppTopBar(
            title = stringResource(R.string.documents_title),
            navigation = if (context.host.canGoBack) {
                IconAction(AppIcons.Back, stringResource(R.string.documents_back), context.host::back)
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
                icon = AppIcons.Document,
                title = stringResource(R.string.documents_placeholder_title),
                body = opened?.let { stringResource(R.string.documents_placeholder_opened, it) }
                    ?: stringResource(R.string.documents_placeholder_body)
            )
        }
    }
}
