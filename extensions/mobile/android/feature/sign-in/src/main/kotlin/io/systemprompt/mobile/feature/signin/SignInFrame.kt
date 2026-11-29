package io.systemprompt.mobile.feature.signin

import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.BoxWithConstraints
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.ColumnScope
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.heightIn
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.safeDrawingPadding
import androidx.compose.foundation.layout.widthIn
import androidx.compose.foundation.rememberScrollState
import androidx.compose.foundation.verticalScroll
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.Surface
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.ui.Alignment
import androidx.compose.ui.ExperimentalComposeUiApi
import androidx.compose.ui.Modifier
import androidx.compose.ui.platform.testTag
import androidx.compose.ui.semantics.heading
import androidx.compose.ui.semantics.semantics
import androidx.compose.ui.semantics.testTagsAsResourceId
import io.systemprompt.mobile.design.AppTheme
import io.systemprompt.mobile.design.BrandMark

/**
 * The page every sign-in screen is drawn on: the surface, the safe area, a scrolling column at the readable
 * width, and [footer] at the bottom when the content is short. The test tags are published as resource ids,
 * so uiautomator (the screenshot tour) finds the same nodes the instrumented tests do.
 */
@OptIn(ExperimentalComposeUiApi::class)
@Composable
internal fun SignInFrame(
    tag: String,
    modifier: Modifier = Modifier,
    footer: @Composable ColumnScope.() -> Unit = {},
    content: @Composable ColumnScope.() -> Unit
) {
    Surface(
        modifier = modifier
            .fillMaxSize()
            .semantics { testTagsAsResourceId = true },
        color = MaterialTheme.colorScheme.surface
    ) {
        BoxWithConstraints(modifier = Modifier.safeDrawingPadding(), contentAlignment = Alignment.TopCenter) {
            Column(
                modifier = Modifier
                    .widthIn(max = AppTheme.spacing.contentMaxWidth)
                    .fillMaxWidth()
                    .verticalScroll(rememberScrollState())
                    .heightIn(min = maxHeight)
                    .padding(horizontal = AppTheme.spacing.x5, vertical = AppTheme.spacing.x6)
                    .testTag(tag),
                verticalArrangement = Arrangement.SpaceBetween
            ) {
                Column(verticalArrangement = Arrangement.spacedBy(AppTheme.spacing.x6), content = content)
                Column(
                    modifier = Modifier
                        .fillMaxWidth()
                        .padding(top = AppTheme.spacing.x8),
                    verticalArrangement = Arrangement.spacedBy(AppTheme.spacing.x3),
                    content = footer
                )
            }
        }
    }
}

/** The brand mark, a heading and the line under it. */
@Composable
internal fun SignInHeader(
    title: String,
    body: String?,
    modifier: Modifier = Modifier,
    titleTag: String? = null,
    bodyTag: String? = null
) {
    Column(modifier = modifier, verticalArrangement = Arrangement.spacedBy(AppTheme.spacing.x2)) {
        BrandMark(modifier = Modifier.padding(top = AppTheme.spacing.x4, bottom = AppTheme.spacing.x4))
        Text(
            text = title,
            style = MaterialTheme.typography.headlineMedium,
            modifier = Modifier
                .then(titleTag?.let { Modifier.testTag(it) } ?: Modifier)
                .semantics { heading() }
        )
        body?.let {
            Text(
                text = it,
                style = MaterialTheme.typography.bodyLarge,
                color = MaterialTheme.colorScheme.onSurfaceVariant,
                modifier = bodyTag?.let { Modifier.testTag(it) } ?: Modifier
            )
        }
    }
}
