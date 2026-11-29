package io.systemprompt.mobile.design

import androidx.compose.foundation.background
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.size
import androidx.compose.material3.Icon
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.semantics.clearAndSetSemantics
import androidx.compose.ui.semantics.contentDescription
import androidx.compose.ui.unit.Dp
import kotlin.math.absoluteValue

/**
 * An agent's (or an instance's) initial on a tinted tile. The tint is chosen from the name, so the same agent
 * keeps its colour everywhere. Read aloud as the name.
 */
@Composable
fun AgentAvatar(name: String, modifier: Modifier = Modifier, size: Dp = AppTheme.sizes.avatar) {
    val scheme = MaterialTheme.colorScheme
    val tints = listOf(
        scheme.primaryContainer to scheme.onPrimaryContainer,
        scheme.tertiaryContainer to scheme.onTertiaryContainer,
        scheme.secondaryContainer to scheme.onSecondaryContainer
    )
    val (container, content) = tints[name.hashCode().absoluteValue % tints.size]
    val initial = name.firstOrNull { it.isLetterOrDigit() }?.uppercaseChar()?.toString() ?: "?"
    Box(
        modifier = modifier
            .size(size)
            .background(container, AppTheme.shapes.control.shape())
            .clearAndSetSemantics { contentDescription = name },
        contentAlignment = Alignment.Center
    ) {
        Text(text = initial, style = MaterialTheme.typography.titleMedium, color = content)
    }
}

/**
 * The product's mark: the chevron and slash in onPrimary on the theme's primary, the filled button's fill step.
 * The brand colour itself under the white glyph is 3.17:1, under AA for the glyph.
 */
@Composable
fun BrandMark(
    modifier: Modifier = Modifier,
    size: Dp = AppTheme.sizes.avatarLarge,
    contentDescription: String? = null
) {
    Box(
        modifier = modifier
            .size(size)
            .background(MaterialTheme.colorScheme.primary, AppTheme.shapes.card.shape()),
        contentAlignment = Alignment.Center
    ) {
        Icon(
            imageVector = AppIcons.Mark,
            contentDescription = contentDescription,
            tint = MaterialTheme.colorScheme.onPrimary,
            modifier = Modifier.size(size * MARK_SCALE)
        )
    }
}

private const val MARK_SCALE = 0.72f
