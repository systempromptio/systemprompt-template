package io.systemprompt.mobile.design

import androidx.compose.foundation.BorderStroke
import androidx.compose.foundation.background
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.RowScope
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.heightIn
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.selection.selectable
import androidx.compose.foundation.selection.selectableGroup
import androidx.compose.foundation.selection.toggleable
import androidx.compose.material3.ColorScheme
import androidx.compose.material3.Icon
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.Surface
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.runtime.CompositionLocalProvider
import androidx.compose.runtime.remember
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.platform.LocalViewConfiguration
import androidx.compose.ui.platform.ViewConfiguration
import androidx.compose.ui.platform.testTag
import androidx.compose.ui.semantics.Role
import androidx.compose.ui.text.font.FontFamily
import androidx.compose.ui.text.style.TextAlign
import androidx.compose.ui.unit.DpSize

/**
 * A chip that is on or off, such as one value of a list filter: a full touch target, a check mark when on,
 * and the toggle role, so a screen reader says whether it is selected.
 */
@Composable
fun ToggleChip(label: String, selected: Boolean, onToggle: (Boolean) -> Unit, modifier: Modifier = Modifier) {
    val scheme = MaterialTheme.colorScheme
    Surface(
        modifier = modifier
            .heightIn(min = AppTheme.spacing.touchTarget)
            .toggleable(value = selected, role = Role.Checkbox, onValueChange = onToggle),
        shape = AppTheme.shapes.small.shape(),
        color = if (selected) scheme.secondaryContainer else scheme.surface,
        contentColor = if (selected) scheme.onSecondaryContainer else scheme.onSurfaceVariant,
        border = if (selected) null else BorderStroke(AppTheme.sizes.hairline, scheme.outline)
    ) {
        Row(
            modifier = Modifier.padding(horizontal = AppTheme.spacing.x3, vertical = AppTheme.spacing.x2),
            horizontalArrangement = Arrangement.spacedBy(AppTheme.spacing.x1),
            verticalAlignment = Alignment.CenterVertically
        ) {
            if (selected) {
                Icon(
                    imageVector = AppIcons.Check,
                    contentDescription = null,
                    modifier = Modifier.size(AppTheme.sizes.iconSmall)
                )
            }
            Text(text = label, style = MaterialTheme.typography.labelLarge)
        }
    }
}

/**
 * A compact filter value, on or off: one line of label text in a pill, filled when on (with a check mark) and
 * outlined when off, with the toggle role. It is drawn at the height of its text, not of a button, so a row of
 * filters stays small above the list it filters. Its touch target is still the full 48dp ([Spacing.touchTarget]):
 * the toggle's touch bounds reach out from the drawn pill to that minimum, without making the row taller.
 */
@Composable
fun FilterPill(label: String, selected: Boolean, onToggle: (Boolean) -> Unit, modifier: Modifier = Modifier) {
    val scheme = MaterialTheme.colorScheme
    val platform = LocalViewConfiguration.current
    val target = AppTheme.spacing.touchTarget
    // Why: minimumInteractiveComponentSize would lay the pill out at 48dp, as tall as a button; the touch
    // bounds of a pointer node smaller than minimumTouchTargetSize are extended to it instead, so the pill is
    // drawn compact and touched at full size. The minimum is set here rather than left to the platform default.
    val touch = remember(platform, target) {
        object : ViewConfiguration by platform {
            override val minimumTouchTargetSize: DpSize = DpSize(target, target)
        }
    }
    CompositionLocalProvider(LocalViewConfiguration provides touch) {
        Pill(label, selected, onToggle, modifier, scheme)
    }
}

@Composable
private fun Pill(
    label: String,
    selected: Boolean,
    onToggle: (Boolean) -> Unit,
    modifier: Modifier,
    scheme: ColorScheme
) {
    Surface(
        modifier = modifier.toggleable(value = selected, role = Role.Checkbox, onValueChange = onToggle),
        shape = AppTheme.shapes.small.shape(),
        color = if (selected) scheme.secondaryContainer else scheme.surface,
        contentColor = if (selected) scheme.onSecondaryContainer else scheme.onSurfaceVariant,
        border = if (selected) null else BorderStroke(AppTheme.sizes.hairline, scheme.outlineVariant)
    ) {
        Row(
            modifier = Modifier.padding(horizontal = AppTheme.spacing.x2, vertical = AppTheme.sizes.pillInset),
            horizontalArrangement = Arrangement.spacedBy(AppTheme.spacing.x1),
            verticalAlignment = Alignment.CenterVertically
        ) {
            if (selected) {
                Icon(
                    imageVector = AppIcons.Check,
                    contentDescription = null,
                    modifier = Modifier.size(AppTheme.sizes.iconSmall)
                )
            }
            Text(text = label, style = MaterialTheme.typography.labelMedium)
        }
    }
}

/** One of a few views of the same thing, side by side (a run's events and its outputs): one is selected. */
@Composable
fun SegmentedTabs(
    labels: List<String>,
    selected: Int,
    onSelect: (Int) -> Unit,
    modifier: Modifier = Modifier,
    tags: List<String> = emptyList()
) {
    val scheme = MaterialTheme.colorScheme
    Row(
        modifier = modifier
            .fillMaxWidth()
            .background(scheme.surfaceContainerHigh, AppTheme.shapes.control.shape())
            .padding(AppTheme.spacing.x1)
            .selectableGroup(),
        horizontalArrangement = Arrangement.spacedBy(AppTheme.spacing.x1)
    ) {
        labels.forEachIndexed { index, label ->
            SegmentedTab(label, index == selected, { onSelect(index) }, tags.getOrNull(index))
        }
    }
}

@Composable
private fun RowScope.SegmentedTab(label: String, selected: Boolean, onClick: () -> Unit, tag: String?) {
    val scheme = MaterialTheme.colorScheme
    Box(
        modifier = Modifier
            .weight(1f)
            .heightIn(min = AppTheme.spacing.touchTarget)
            .background(if (selected) scheme.surface else scheme.surfaceContainerHigh, AppTheme.shapes.control.shape())
            .selectable(selected = selected, role = Role.Tab, onClick = onClick)
            .then(tag?.let { Modifier.testTag(it) } ?: Modifier)
            .padding(horizontal = AppTheme.spacing.x2, vertical = AppTheme.spacing.x2),
        contentAlignment = Alignment.Center
    ) {
        Text(
            text = label,
            style = MaterialTheme.typography.labelLarge,
            color = if (selected) scheme.onSurface else scheme.onSurfaceVariant,
            textAlign = TextAlign.Center
        )
    }
}

/** Text as an instance served it (a tool's arguments or result): a fixed-width face on a quiet surface. */
@Composable
fun ServedText(text: String, modifier: Modifier = Modifier) {
    val scheme = MaterialTheme.colorScheme
    Text(
        text = text,
        style = MaterialTheme.typography.bodySmall.copy(fontFamily = FontFamily.Monospace),
        color = scheme.onSurface,
        modifier = modifier
            .fillMaxWidth()
            .background(scheme.surfaceContainerHigh, AppTheme.shapes.small.shape())
            .padding(AppTheme.spacing.x2)
    )
}
