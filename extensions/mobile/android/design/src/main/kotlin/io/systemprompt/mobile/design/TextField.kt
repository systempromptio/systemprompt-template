package io.systemprompt.mobile.design

import androidx.compose.foundation.BorderStroke
import androidx.compose.foundation.background
import androidx.compose.foundation.border
import androidx.compose.foundation.interaction.MutableInteractionSource
import androidx.compose.foundation.interaction.collectIsFocusedAsState
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.heightIn
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.text.BasicTextField
import androidx.compose.foundation.text.KeyboardActions
import androidx.compose.foundation.text.KeyboardOptions
import androidx.compose.material3.Icon
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.runtime.getValue
import androidx.compose.runtime.remember
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.graphics.SolidColor
import androidx.compose.ui.graphics.vector.ImageVector
import androidx.compose.ui.semantics.contentDescription
import androidx.compose.ui.semantics.error
import androidx.compose.ui.semantics.semantics

/**
 * A text field with its label above it and a helper or an error line below it: one line, or up to
 * [FieldOptions.maxLines] lines that grow as the text wraps. A field whose label is not shown still announces it.
 */
@Composable
fun AppTextField(
    value: String,
    onValueChange: (String) -> Unit,
    label: String,
    modifier: Modifier = Modifier,
    options: FieldOptions = FieldOptions()
) {
    val scheme = MaterialTheme.colorScheme
    val interaction = remember { MutableInteractionSource() }
    val focused by interaction.collectIsFocusedAsState()
    val error = options.error
    Column(modifier = modifier, verticalArrangement = Arrangement.spacedBy(AppTheme.spacing.x2)) {
        if (options.labelVisible) {
            Text(text = label, style = MaterialTheme.typography.titleSmall, color = scheme.onSurface)
        }
        BasicTextField(
            value = value,
            onValueChange = onValueChange,
            modifier = options.inputModifier
                .fillMaxWidth()
                .semantics {
                    contentDescription = label
                    if (error != null) error(error)
                },
            enabled = options.enabled,
            singleLine = options.maxLines == 1,
            maxLines = options.maxLines,
            textStyle = MaterialTheme.typography.bodyLarge.copy(color = scheme.onSurface),
            cursorBrush = SolidColor(scheme.primary),
            keyboardOptions = options.keyboardOptions,
            keyboardActions = options.keyboardActions,
            interactionSource = interaction,
            decorationBox = { input ->
                FieldFrame(empty = value.isEmpty(), focused = focused, options = options, input = input)
            }
        )
        when {
            error != null -> Text(
                text = error,
                style = MaterialTheme.typography.bodySmall,
                color = scheme.error,
                modifier = options.errorModifier
            )

            options.helper != null -> Text(
                text = options.helper,
                style = MaterialTheme.typography.bodySmall,
                color = scheme.onSurfaceVariant
            )
        }
    }
}

@Composable
private fun FieldFrame(empty: Boolean, focused: Boolean, options: FieldOptions, input: @Composable () -> Unit) {
    val scheme = MaterialTheme.colorScheme
    val edge = when {
        options.error != null -> BorderStroke(AppTheme.sizes.focusStroke, scheme.error)
        focused -> BorderStroke(AppTheme.sizes.focusStroke, AppTheme.tokens.brand)
        else -> BorderStroke(AppTheme.sizes.hairline, scheme.outline)
    }
    val shape = AppTheme.shapes.control.shape()
    Row(
        modifier = Modifier
            .heightIn(min = AppTheme.sizes.control)
            .background(scheme.surfaceContainerLowest, shape)
            .border(edge, shape)
            .padding(horizontal = AppTheme.spacing.x4, vertical = AppTheme.spacing.x3),
        horizontalArrangement = Arrangement.spacedBy(AppTheme.spacing.x3),
        verticalAlignment = Alignment.CenterVertically
    ) {
        options.leadingIcon?.let {
            Icon(
                imageVector = it,
                contentDescription = null,
                tint = scheme.onSurfaceVariant,
                modifier = Modifier.size(AppTheme.sizes.icon)
            )
        }
        Box(modifier = Modifier.weight(1f), contentAlignment = Alignment.CenterStart) {
            if (empty && options.placeholder != null) {
                Text(
                    text = options.placeholder,
                    style = MaterialTheme.typography.bodyLarge,
                    color = scheme.onSurfaceVariant
                )
            }
            input()
        }
    }
}

/**
 * What a text field shows around its value. [inputModifier] reaches the editable node itself (a test tag goes
 * there); [errorModifier] reaches the error line. An [error] replaces the [helper]. [maxLines] above one makes a
 * field that wraps (a message composer); [labelVisible] false draws no label line where the field's place says
 * what it is, and the label is still its content description.
 */
data class FieldOptions(
    val placeholder: String? = null,
    val helper: String? = null,
    val error: String? = null,
    val leadingIcon: ImageVector? = null,
    val enabled: Boolean = true,
    val keyboardOptions: KeyboardOptions = KeyboardOptions.Default,
    val keyboardActions: KeyboardActions = KeyboardActions.Default,
    val inputModifier: Modifier = Modifier,
    val errorModifier: Modifier = Modifier,
    val maxLines: Int = 1,
    val labelVisible: Boolean = true
)
