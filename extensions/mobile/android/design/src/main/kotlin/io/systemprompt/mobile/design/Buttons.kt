package io.systemprompt.mobile.design

import androidx.compose.foundation.BorderStroke
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.heightIn
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.size
import androidx.compose.material3.CircularProgressIndicator
import androidx.compose.material3.Icon
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.Surface
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.graphics.isSpecified
import androidx.compose.ui.graphics.vector.ImageVector
import androidx.compose.ui.semantics.Role
import androidx.compose.ui.semantics.role
import androidx.compose.ui.semantics.semantics
import androidx.compose.ui.text.style.TextAlign

/** How much a button asks for attention: one primary per screen, secondary beside it, text for the rest. */
enum class ButtonVariant { Primary, Secondary, Text }

/**
 * A button. While loading (see [ButtonOptions]) it keeps its colour, shows a spinner beside its label and
 * takes no taps, so the person sees that their tap was received.
 */
@Composable
fun AppButton(
    text: String,
    onClick: () -> Unit,
    modifier: Modifier = Modifier,
    variant: ButtonVariant = ButtonVariant.Primary,
    options: ButtonOptions = ButtonOptions()
) {
    val loading = options.loading
    val colours = buttonColours(variant, options.enabled || loading).let {
        if (options.contentColour.isSpecified) it.copy(content = options.contentColour) else it
    }
    Surface(
        onClick = onClick,
        enabled = options.enabled && !loading,
        modifier = modifier
            .heightIn(min = AppTheme.sizes.control)
            .semantics { role = Role.Button },
        shape = AppTheme.shapes.control.shape(),
        color = colours.container,
        contentColor = colours.content,
        border = colours.border?.let { BorderStroke(AppTheme.sizes.hairline, it) }
    ) {
        Row(
            modifier = Modifier.padding(horizontal = AppTheme.spacing.x5, vertical = AppTheme.spacing.x3),
            horizontalArrangement = Arrangement.spacedBy(AppTheme.spacing.x2, Alignment.CenterHorizontally),
            verticalAlignment = Alignment.CenterVertically
        ) {
            when {
                loading -> CircularProgressIndicator(
                    modifier = Modifier.size(AppTheme.sizes.iconSmall),
                    color = colours.content,
                    strokeWidth = AppTheme.sizes.spinnerStroke
                )

                options.leadingIcon != null -> Icon(
                    imageVector = options.leadingIcon,
                    contentDescription = null,
                    modifier = Modifier.size(AppTheme.sizes.icon)
                )
            }
            Text(text = text, style = MaterialTheme.typography.labelLarge, textAlign = TextAlign.Center)
        }
    }
}

/**
 * How a button is drawn beyond its variant: [loading] keeps its colour, shows a spinner and takes no taps;
 * [contentColour] recolours a text button on a tinted surface (a banner), where the primary would not read.
 */
data class ButtonOptions(
    val enabled: Boolean = true,
    val loading: Boolean = false,
    val leadingIcon: ImageVector? = null,
    val contentColour: Color = Color.Unspecified
)

/** A labelled action a component offers, such as retry. */
data class UiAction(val label: String, val onClick: () -> Unit)

/** An icon action a bar offers, such as back or close. */
data class IconAction(val icon: ImageVector, val label: String, val onClick: () -> Unit)

/** An icon that acts, in a full touch target. */
@Composable
fun AppIconButton(icon: ImageVector, contentDescription: String, onClick: () -> Unit, modifier: Modifier = Modifier) {
    Surface(
        onClick = onClick,
        modifier = modifier.size(AppTheme.spacing.touchTarget),
        shape = AppTheme.shapes.control.shape(),
        color = Color.Transparent,
        contentColor = MaterialTheme.colorScheme.onSurfaceVariant
    ) {
        Box(contentAlignment = Alignment.Center) {
            Icon(
                imageVector = icon,
                contentDescription = contentDescription,
                modifier = Modifier.size(AppTheme.sizes.iconLarge)
            )
        }
    }
}

private data class ButtonColours(val container: Color, val content: Color, val border: Color?)

@Composable
private fun buttonColours(variant: ButtonVariant, enabled: Boolean): ButtonColours {
    val scheme = MaterialTheme.colorScheme
    if (!enabled) {
        val muted = scheme.onSurface.copy(alpha = DISABLED_CONTENT)
        return when (variant) {
            ButtonVariant.Primary -> ButtonColours(scheme.onSurface.copy(alpha = DISABLED_CONTAINER), muted, null)
            ButtonVariant.Secondary -> ButtonColours(Color.Transparent, muted, scheme.outlineVariant)
            ButtonVariant.Text -> ButtonColours(Color.Transparent, muted, null)
        }
    }
    return when (variant) {
        ButtonVariant.Primary -> ButtonColours(scheme.primary, scheme.onPrimary, null)
        ButtonVariant.Secondary -> ButtonColours(scheme.surfaceContainerLowest, scheme.secondary, scheme.outline)
        ButtonVariant.Text -> ButtonColours(Color.Transparent, AppTheme.tokens.accentText, null)
    }
}

private const val DISABLED_CONTENT = 0.38f
private const val DISABLED_CONTAINER = 0.12f
