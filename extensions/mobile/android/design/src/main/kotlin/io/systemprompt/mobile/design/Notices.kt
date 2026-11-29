package io.systemprompt.mobile.design

import androidx.compose.foundation.BorderStroke
import androidx.compose.foundation.background
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.size
import androidx.compose.material3.Icon
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.Surface
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.graphics.vector.ImageVector
import androidx.compose.ui.semantics.heading
import androidx.compose.ui.semantics.semantics
import androidx.compose.ui.text.font.FontFamily

/** [value] with its digest in groups of four after any "algorithm:" prefix, so it wraps between groups. */
fun groupFingerprint(value: String): String {
    val prefix = value.substringBefore(':', "")
    val digest = value.substringAfter(':')
    val grouped = digest.chunked(FINGERPRINT_GROUP).joinToString(" ")
    return if (prefix.isEmpty()) grouped else "$prefix: $grouped"
}

private const val FINGERPRINT_GROUP = 4

/** How much a notice asks for attention: information, or a warning the person must not skim past. */
enum class NoticeTone { Info, Critical }

/**
 * A boxed notice inside a screen: an icon, a title and what it means. [NoticeTone.Critical] draws on the error
 * container, for a warning such as a changed instance key.
 */
@Composable
fun Notice(
    tone: NoticeTone,
    title: String,
    body: String,
    modifier: Modifier = Modifier,
    icon: ImageVector = if (tone == NoticeTone.Critical) AppIcons.Alert else AppIcons.Info
) {
    val scheme = MaterialTheme.colorScheme
    val (container, content) = when (tone) {
        NoticeTone.Info -> scheme.surfaceContainerHigh to scheme.onSurface
        NoticeTone.Critical -> scheme.errorContainer to scheme.onErrorContainer
    }
    Row(
        modifier = modifier
            .fillMaxWidth()
            .background(container, AppTheme.shapes.card.shape())
            .padding(AppTheme.spacing.x4),
        horizontalArrangement = Arrangement.spacedBy(AppTheme.spacing.x3)
    ) {
        Box(modifier = Modifier.size(AppTheme.sizes.iconLarge), contentAlignment = Alignment.Center) {
            Icon(
                imageVector = icon,
                contentDescription = null,
                tint = content,
                modifier = Modifier.size(AppTheme.sizes.iconLarge)
            )
        }
        Column(modifier = Modifier.weight(1f), verticalArrangement = Arrangement.spacedBy(AppTheme.spacing.x1)) {
            Text(
                text = title,
                style = MaterialTheme.typography.titleMedium,
                color = content,
                modifier = Modifier.semantics { heading() }
            )
            Text(text = body, style = MaterialTheme.typography.bodyMedium, color = content)
        }
    }
}

/**
 * A key fingerprint with its label, set in a fixed-width face so two fingerprints can be compared character by
 * character. [modifier] reaches the fingerprint line (a test tag goes there).
 */
@Composable
fun Fingerprint(label: String, value: String, modifier: Modifier = Modifier, critical: Boolean = false) {
    val scheme = MaterialTheme.colorScheme
    Surface(
        modifier = Modifier.fillMaxWidth(),
        shape = AppTheme.shapes.control.shape(),
        color = scheme.surfaceContainerLowest,
        border = BorderStroke(AppTheme.sizes.hairline, if (critical) scheme.error else scheme.outlineVariant)
    ) {
        Column(
            modifier = Modifier.padding(AppTheme.spacing.x4),
            verticalArrangement = Arrangement.spacedBy(AppTheme.spacing.x1)
        ) {
            Text(text = label, style = MaterialTheme.typography.labelMedium, color = scheme.onSurfaceVariant)
            Text(
                text = groupFingerprint(value),
                style = MaterialTheme.typography.bodyLarge.copy(fontFamily = FontFamily.Monospace),
                color = scheme.onSurface,
                modifier = modifier
            )
        }
    }
}
