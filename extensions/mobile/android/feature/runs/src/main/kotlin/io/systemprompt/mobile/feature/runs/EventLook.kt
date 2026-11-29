package io.systemprompt.mobile.feature.runs

import androidx.annotation.PluralsRes
import androidx.annotation.StringRes
import androidx.compose.runtime.Composable
import androidx.compose.ui.graphics.vector.ImageVector
import androidx.compose.ui.res.pluralStringResource
import androidx.compose.ui.res.stringResource
import io.systemprompt.mobile.design.AppIcons

/**
 * How an [EventLine] is drawn: its title (a string with an optional argument, or a plural), the served text
 * beside it, the served text drawn in a fixed-width block (arguments, a result), and its icon.
 */
data class EventLook(
    @param:StringRes val title: Int,
    val titleArgument: String? = null,
    val supporting: String? = null,
    val served: String? = null,
    val icon: ImageVector = AppIcons.Info,
    val count: Int? = null,
    @param:PluralsRes val plural: Int? = null
) {
    @Composable
    fun title(): String = when {
        plural != null && count != null -> pluralStringResource(plural, count, count)
        titleArgument != null -> stringResource(title, titleArgument)
        else -> stringResource(title)
    }
}
