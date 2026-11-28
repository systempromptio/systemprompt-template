package io.systemprompt.mobile.design

import androidx.compose.foundation.background
import androidx.compose.foundation.clickable
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.heightIn
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.size
import androidx.compose.material3.Icon
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.graphics.vector.ImageVector
import androidx.compose.ui.semantics.Role
import androidx.compose.ui.semantics.semantics

/**
 * A row in a list: a leading icon tile or any [leading] content, a title, supporting lines, and trailing meta
 * text or a chevron. A row with [onClick] is one touch target.
 */
@Composable
fun ListRow(
    title: String,
    modifier: Modifier = Modifier,
    details: RowDetails = RowDetails(),
    leading: (@Composable () -> Unit)? = null,
    onClick: (() -> Unit)? = null
) {
    val scheme = MaterialTheme.colorScheme
    val tap = onClick?.let { Modifier.clickable(role = Role.Button, onClick = it) } ?: Modifier
    Row(
        modifier = modifier
            .fillMaxWidth()
            .then(tap)
            .semantics(mergeDescendants = true) {}
            .heightIn(min = AppTheme.sizes.listRow)
            .padding(vertical = AppTheme.spacing.x3),
        horizontalArrangement = Arrangement.spacedBy(AppTheme.spacing.x3),
        verticalAlignment = Alignment.CenterVertically
    ) {
        when {
            leading != null -> leading()
            details.leadingIcon != null -> IconTile(details.leadingIcon)
        }
        Column(modifier = Modifier.weight(1f), verticalArrangement = Arrangement.spacedBy(AppTheme.spacing.x1)) {
            Text(
                text = title,
                style = MaterialTheme.typography.titleMedium,
                color = if (details.muted) scheme.onSurfaceVariant else scheme.onSurface
            )
            details.supporting?.let {
                Text(text = it, style = MaterialTheme.typography.bodyMedium, color = scheme.onSurfaceVariant)
            }
            details.secondarySupporting?.let {
                Text(text = it, style = MaterialTheme.typography.bodySmall, color = scheme.onSurfaceVariant)
            }
        }
        details.trailingMeta?.let {
            Text(text = it, style = MaterialTheme.typography.labelMedium, color = scheme.onSurfaceVariant)
        }
        if (details.chevron) {
            Icon(
                imageVector = AppIcons.ChevronRight,
                contentDescription = null,
                tint = scheme.onSurfaceVariant,
                modifier = Modifier.size(AppTheme.sizes.icon)
            )
        }
    }
}

/** An icon on a quiet tile, the leading element of a row. */
@Composable
fun IconTile(icon: ImageVector, modifier: Modifier = Modifier) {
    Box(
        modifier = modifier
            .size(AppTheme.sizes.avatar)
            .background(MaterialTheme.colorScheme.surfaceContainerHigh, AppTheme.shapes.control.shape()),
        contentAlignment = Alignment.Center
    ) {
        Icon(
            imageVector = icon,
            contentDescription = null,
            tint = MaterialTheme.colorScheme.onSurface,
            modifier = Modifier.size(AppTheme.sizes.icon)
        )
    }
}

/** What a list row shows beside its title. A row with [chevron] opens something. */
data class RowDetails(
    val supporting: String? = null,
    val secondarySupporting: String? = null,
    val leadingIcon: ImageVector? = null,
    val trailingMeta: String? = null,
    val chevron: Boolean = false,
    val muted: Boolean = false
)
