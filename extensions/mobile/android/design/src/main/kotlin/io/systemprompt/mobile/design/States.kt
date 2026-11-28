package io.systemprompt.mobile.design

import androidx.compose.animation.core.RepeatMode
import androidx.compose.animation.core.animateFloat
import androidx.compose.animation.core.infiniteRepeatable
import androidx.compose.animation.core.rememberInfiniteTransition
import androidx.compose.animation.core.tween
import androidx.compose.foundation.background
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.height
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.size
import androidx.compose.material3.Icon
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.runtime.getValue
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.graphics.Shape
import androidx.compose.ui.graphics.graphicsLayer
import androidx.compose.ui.graphics.vector.ImageVector
import androidx.compose.ui.res.stringResource
import androidx.compose.ui.semantics.ProgressBarRangeInfo
import androidx.compose.ui.semantics.clearAndSetSemantics
import androidx.compose.ui.semantics.contentDescription
import androidx.compose.ui.semantics.progressBarRangeInfo
import androidx.compose.ui.text.style.TextAlign
import io.systemprompt.mobile.R

/** Nothing to show yet: an icon, what would be here, and the one action that fills it. */
@Composable
fun EmptyState(
    icon: ImageVector,
    title: String,
    body: String,
    modifier: Modifier = Modifier,
    action: UiAction? = null
) {
    Column(
        modifier = modifier
            .fillMaxWidth()
            .padding(AppTheme.spacing.x6),
        horizontalAlignment = Alignment.CenterHorizontally,
        verticalArrangement = Arrangement.spacedBy(AppTheme.spacing.x3)
    ) {
        Box(
            modifier = Modifier
                .size(AppTheme.sizes.emptyIllustration)
                .background(MaterialTheme.colorScheme.surfaceContainerHigh, AppTheme.shapes.card.shape()),
            contentAlignment = Alignment.Center
        ) {
            Icon(
                imageVector = icon,
                contentDescription = null,
                tint = MaterialTheme.colorScheme.onSurfaceVariant,
                modifier = Modifier.size(AppTheme.sizes.iconLarge)
            )
        }
        Text(text = title, style = MaterialTheme.typography.titleMedium, textAlign = TextAlign.Center)
        Text(
            text = body,
            style = MaterialTheme.typography.bodyMedium,
            color = MaterialTheme.colorScheme.onSurfaceVariant,
            textAlign = TextAlign.Center
        )
        action?.let { AppButton(text = it.label, onClick = it.onClick, variant = ButtonVariant.Secondary) }
    }
}

/**
 * Something failed: what, what to do about it, and a retry. [bodyModifier] reaches the message line (a test
 * tag goes there).
 */
@Composable
fun ErrorState(
    title: String,
    body: String,
    retry: UiAction,
    modifier: Modifier = Modifier,
    bodyModifier: Modifier = Modifier
) {
    AppCard(modifier = modifier) {
        Row(horizontalArrangement = Arrangement.spacedBy(AppTheme.spacing.x3)) {
            Box(
                modifier = Modifier
                    .size(AppTheme.sizes.avatar)
                    .background(MaterialTheme.colorScheme.errorContainer, AppTheme.shapes.control.shape()),
                contentAlignment = Alignment.Center
            ) {
                Icon(
                    imageVector = AppIcons.Alert,
                    contentDescription = null,
                    tint = MaterialTheme.colorScheme.onErrorContainer,
                    modifier = Modifier.size(AppTheme.sizes.icon)
                )
            }
            Column(
                modifier = Modifier.weight(1f),
                verticalArrangement = Arrangement.spacedBy(AppTheme.spacing.x1)
            ) {
                Text(text = title, style = MaterialTheme.typography.titleMedium)
                Text(
                    text = body,
                    style = MaterialTheme.typography.bodyMedium,
                    color = MaterialTheme.colorScheme.onSurfaceVariant,
                    modifier = bodyModifier
                )
            }
        }
        AppButton(
            text = retry.label,
            onClick = retry.onClick,
            variant = ButtonVariant.Secondary,
            options = ButtonOptions(leadingIcon = AppIcons.Refresh),
            modifier = Modifier
                .padding(top = AppTheme.spacing.x4)
                .fillMaxWidth()
        )
    }
}

/**
 * Content on its way: the shape of [rows] list rows, pulsing, instead of a bare spinner. Announced once as
 * loading. [modifier] can carry a test tag.
 */
@Composable
fun LoadingSkeleton(modifier: Modifier = Modifier, rows: Int = DEFAULT_ROWS) {
    val loading = stringResource(R.string.design_loading)
    AppCard(
        modifier = modifier.clearAndSetSemantics {
            contentDescription = loading
            progressBarRangeInfo = ProgressBarRangeInfo.Indeterminate
        }
    ) {
        val pulse = rememberPulse()
        Column(verticalArrangement = Arrangement.spacedBy(AppTheme.spacing.x4)) {
            repeat(rows) { row ->
                Row(
                    horizontalArrangement = Arrangement.spacedBy(AppTheme.spacing.x3),
                    verticalAlignment = Alignment.CenterVertically
                ) {
                    SkeletonBlock(
                        pulse = pulse,
                        shape = AppTheme.shapes.control.shape(),
                        modifier = Modifier.size(AppTheme.sizes.avatar)
                    )
                    Column(
                        modifier = Modifier.weight(1f),
                        verticalArrangement = Arrangement.spacedBy(AppTheme.spacing.x2)
                    ) {
                        SkeletonBlock(
                            pulse = pulse,
                            modifier = Modifier
                                .fillMaxWidth(if (row % 2 == 0) WIDE_LINE else NARROW_LINE)
                                .height(AppTheme.spacing.x3)
                        )
                        SkeletonBlock(
                            pulse = pulse,
                            modifier = Modifier
                                .fillMaxWidth(SHORT_LINE)
                                .height(AppTheme.spacing.x2)
                        )
                    }
                }
            }
        }
    }
}

/** One placeholder shape of a skeleton, drawn at the alpha [pulse] gives. */
@Composable
fun SkeletonBlock(pulse: () -> Float, modifier: Modifier = Modifier, shape: Shape = AppTheme.shapes.small.shape()) {
    Box(
        modifier = modifier
            .graphicsLayer { alpha = pulse() }
            .background(MaterialTheme.colorScheme.surfaceContainerHighest, shape)
    )
}

@Composable
private fun rememberPulse(): () -> Float {
    val transition = rememberInfiniteTransition(label = "skeleton")
    val alpha by transition.animateFloat(
        initialValue = PULSE_LOW,
        targetValue = 1f,
        animationSpec = infiniteRepeatable(animation = tween(PULSE_MILLIS), repeatMode = RepeatMode.Reverse),
        label = "skeleton-alpha"
    )
    return { alpha }
}

private const val DEFAULT_ROWS = 3
private const val WIDE_LINE = 0.7f
private const val NARROW_LINE = 0.5f
private const val SHORT_LINE = 0.35f
private const val PULSE_LOW = 0.45f
private const val PULSE_MILLIS = 900
