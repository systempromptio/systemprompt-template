package io.systemprompt.mobile.design

import androidx.compose.foundation.background
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.RowScope
import androidx.compose.foundation.layout.Spacer
import androidx.compose.foundation.layout.WindowInsets
import androidx.compose.foundation.layout.WindowInsetsSides
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.height
import androidx.compose.foundation.layout.heightIn
import androidx.compose.foundation.layout.navigationBars
import androidx.compose.foundation.layout.only
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.safeDrawing
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.layout.width
import androidx.compose.foundation.layout.windowInsetsPadding
import androidx.compose.foundation.selection.selectable
import androidx.compose.foundation.selection.selectableGroup
import androidx.compose.material3.HorizontalDivider
import androidx.compose.material3.Icon
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.Surface
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.runtime.CompositionLocalProvider
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.graphics.vector.ImageVector
import androidx.compose.ui.platform.LocalDensity
import androidx.compose.ui.platform.testTag
import androidx.compose.ui.semantics.Role
import androidx.compose.ui.semantics.heading
import androidx.compose.ui.semantics.semantics
import androidx.compose.ui.text.style.TextAlign
import androidx.compose.ui.text.style.TextOverflow
import androidx.compose.ui.unit.Density

/** The bar at the top of a screen: an optional back or close action, the title and subtitle, and actions. */
@Composable
fun AppTopBar(
    title: String,
    modifier: Modifier = Modifier,
    subtitle: String? = null,
    navigation: IconAction? = null,
    actions: @Composable RowScope.() -> Unit = {}
) {
    Surface(modifier = modifier.fillMaxWidth(), color = MaterialTheme.colorScheme.surface) {
        Row(
            modifier = Modifier
                // Why: the bar keeps its content below the status bar and any display cutout at the top.
                .windowInsetsPadding(
                    WindowInsets.safeDrawing.only(WindowInsetsSides.Top + WindowInsetsSides.Horizontal)
                )
                .heightIn(min = AppTheme.sizes.topBar)
                .padding(horizontal = AppTheme.spacing.x1),
            horizontalArrangement = Arrangement.spacedBy(AppTheme.spacing.x1),
            verticalAlignment = Alignment.CenterVertically
        ) {
            if (navigation != null) {
                AppIconButton(
                    icon = navigation.icon,
                    contentDescription = navigation.label,
                    onClick = navigation.onClick
                )
            } else {
                Spacer(modifier = Modifier.width(AppTheme.spacing.x3))
            }
            Column(modifier = Modifier.weight(1f)) {
                Text(
                    text = title,
                    style = MaterialTheme.typography.titleLarge,
                    maxLines = 2,
                    overflow = TextOverflow.Ellipsis,
                    modifier = Modifier.semantics { heading() }
                )
                subtitle?.let {
                    Text(
                        text = it,
                        style = MaterialTheme.typography.bodySmall,
                        color = MaterialTheme.colorScheme.onSurfaceVariant
                    )
                }
            }
            actions()
        }
    }
}

/** One destination of the bottom bar. */
data class BottomBarItem(val label: String, val icon: ImageVector, val tag: String? = null)

/** The app's bottom navigation: one tab per feature, the selected one on the brand-tinted indicator. */
@Composable
fun AppBottomBar(items: List<BottomBarItem>, selected: Int, onSelect: (Int) -> Unit, modifier: Modifier = Modifier) {
    val scheme = MaterialTheme.colorScheme
    Surface(modifier = modifier.fillMaxWidth(), color = scheme.surfaceContainerLow) {
        Column {
            HorizontalDivider(thickness = AppTheme.sizes.hairline, color = scheme.outlineVariant)
            Row(
                modifier = Modifier
                    .windowInsetsPadding(WindowInsets.navigationBars)
                    .heightIn(min = AppTheme.sizes.bottomBar)
                    .selectableGroup(),
                verticalAlignment = Alignment.CenterVertically
            ) {
                items.forEachIndexed { index, item ->
                    BottomBarTab(item = item, selected = index == selected, onClick = { onSelect(index) })
                }
            }
        }
    }
}

@Composable
private fun RowScope.BottomBarTab(item: BottomBarItem, selected: Boolean, onClick: () -> Unit) {
    val scheme = MaterialTheme.colorScheme
    Column(
        modifier = Modifier
            .weight(1f)
            .heightIn(min = AppTheme.sizes.bottomBar)
            .selectable(selected = selected, role = Role.Tab, onClick = onClick)
            .then(item.tag?.let { Modifier.testTag(it) } ?: Modifier)
            .padding(vertical = AppTheme.spacing.x2),
        horizontalAlignment = Alignment.CenterHorizontally,
        verticalArrangement = Arrangement.spacedBy(AppTheme.spacing.x1, Alignment.CenterVertically)
    ) {
        Box(
            modifier = Modifier
                .width(AppTheme.sizes.navIndicatorWidth)
                .height(AppTheme.sizes.navIndicatorHeight)
                .background(
                    color = if (selected) scheme.primaryContainer else scheme.surfaceContainerLow,
                    shape = AppTheme.shapes.control.shape()
                ),
            contentAlignment = Alignment.Center
        ) {
            Icon(
                imageVector = item.icon,
                contentDescription = null,
                tint = if (selected) scheme.onPrimaryContainer else scheme.onSurfaceVariant,
                modifier = Modifier.size(AppTheme.sizes.icon)
            )
        }
        // Why: five tab labels share the width of a phone; past a font scale of
        // MAX_TAB_FONT_SCALE a one-word label no longer fits its tab, so the label
        // stops growing there (as the platform's own navigation bar does). The
        // tab is a selectable with the label as its content, so it is still read
        // aloud in full.
        val density = LocalDensity.current
        CompositionLocalProvider(
            LocalDensity provides Density(density.density, density.fontScale.coerceAtMost(MAX_TAB_FONT_SCALE))
        ) {
            Text(
                text = item.label,
                style = MaterialTheme.typography.labelMedium,
                color = if (selected) scheme.onSurface else scheme.onSurfaceVariant,
                textAlign = TextAlign.Center,
                maxLines = 1,
                overflow = TextOverflow.Ellipsis
            )
        }
    }
}

private const val MAX_TAB_FONT_SCALE = 1.3f
