package io.systemprompt.mobile.design

import androidx.compose.foundation.background
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.shape.CircleShape
import androidx.compose.material3.Icon
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.text.style.TextAlign

/** A run's status as a small filled chip: a dot in the status colour and its name. */
@Composable
fun StatusChip(status: RunStatus, label: String, modifier: Modifier = Modifier) {
    val colours = AppTheme.tokens.status(status)
    Row(
        modifier = modifier
            .background(colours.container, AppTheme.shapes.small.shape())
            .padding(horizontal = AppTheme.spacing.x2, vertical = AppTheme.spacing.x1),
        horizontalArrangement = Arrangement.spacedBy(AppTheme.spacing.x2),
        verticalAlignment = Alignment.CenterVertically
    ) {
        Box(
            modifier = Modifier
                .size(AppTheme.sizes.statusDot)
                .background(colours.fg, CircleShape)
        )
        Text(text = label, style = MaterialTheme.typography.labelMedium, color = colours.onContainer)
    }
}

/** What a banner reports: the device is offline, or the last sync failed. */
enum class BannerTone { Offline, SyncError }

/** A full-width notice above a screen's content, with an optional action such as retry. */
@Composable
fun Banner(tone: BannerTone, message: String, modifier: Modifier = Modifier, action: UiAction? = null) {
    val scheme = MaterialTheme.colorScheme
    val waiting = AppTheme.tokens.status(RunStatus.Waiting)
    val (container, content) = when (tone) {
        BannerTone.Offline -> waiting.container to waiting.onContainer
        BannerTone.SyncError -> scheme.errorContainer to scheme.onErrorContainer
    }
    Row(
        modifier = modifier
            .background(container, AppTheme.shapes.control.shape())
            .padding(start = AppTheme.spacing.x4, end = AppTheme.spacing.x1),
        horizontalArrangement = Arrangement.spacedBy(AppTheme.spacing.x3),
        verticalAlignment = Alignment.CenterVertically
    ) {
        Icon(
            imageVector = if (tone == BannerTone.Offline) AppIcons.Offline else AppIcons.Alert,
            contentDescription = null,
            tint = content,
            modifier = Modifier.size(AppTheme.sizes.icon)
        )
        Text(
            text = message,
            style = MaterialTheme.typography.bodyMedium,
            color = content,
            textAlign = TextAlign.Start,
            modifier = Modifier
                .weight(1f)
                .padding(vertical = AppTheme.spacing.x3)
        )
        action?.let {
            AppButton(
                text = it.label,
                onClick = it.onClick,
                variant = ButtonVariant.Text,
                options = ButtonOptions(contentColour = content)
            )
        }
    }
}
