package io.systemprompt.mobile.design

import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.Spacer
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.padding
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.Surface
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.ui.Modifier
import androidx.compose.ui.semantics.semantics

/** Who wrote a message: the person holding the phone (drawn at the end, brand tinted), or anyone else. */
enum class BubbleSide { Mine, Theirs }

/**
 * One chat message: its [text] on a tinted surface cut from the brand's card corners, on the side of whoever wrote
 * it, with an optional [label] above (who wrote it) and [footer] below (what went with it, or that it is still
 * arriving). It is never wider than the row less a gutter, and it wraps at any font scale. [modifier] reaches the
 * whole row (a test tag goes there).
 */
@Composable
fun MessageBubble(
    text: String,
    side: BubbleSide,
    modifier: Modifier = Modifier,
    label: String? = null,
    footer: String? = null
) {
    val scheme = MaterialTheme.colorScheme
    val (container, content) = when (side) {
        BubbleSide.Mine -> scheme.primaryContainer to scheme.onPrimaryContainer
        BubbleSide.Theirs -> scheme.surfaceContainerHigh to scheme.onSurface
    }
    Row(modifier = modifier.fillMaxWidth().semantics(mergeDescendants = true) {}) {
        if (side == BubbleSide.Mine) Spacer(modifier = Modifier.weight(1f))
        Surface(
            modifier = Modifier.weight(BUBBLE_WEIGHT, fill = false),
            shape = AppTheme.shapes.card.shape(),
            color = container,
            contentColor = content
        ) {
            Column(
                modifier = Modifier.padding(horizontal = AppTheme.spacing.x4, vertical = AppTheme.spacing.x3),
                verticalArrangement = Arrangement.spacedBy(AppTheme.spacing.x1)
            ) {
                label?.let { Text(text = it, style = MaterialTheme.typography.labelMedium, color = content) }
                Text(text = text, style = MaterialTheme.typography.bodyLarge, color = content)
                footer?.let { Text(text = it, style = MaterialTheme.typography.labelSmall, color = content) }
            }
        }
        if (side == BubbleSide.Theirs) Spacer(modifier = Modifier.weight(1f))
    }
}

// Why: the bubble takes the row up to its text's width and at most BUBBLE_WEIGHT parts of BUBBLE_WEIGHT + 1; the
// spacer on the other side keeps the last part, so a long message never runs edge to edge.
private const val BUBBLE_WEIGHT = 6f
