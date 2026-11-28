package io.systemprompt.mobile.design

import android.app.Activity
import androidx.compose.foundation.isSystemInDarkTheme
import androidx.compose.material3.ColorScheme
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.Shapes
import androidx.compose.material3.darkColorScheme
import androidx.compose.material3.lightColorScheme
import androidx.compose.runtime.Composable
import androidx.compose.runtime.CompositionLocalProvider
import androidx.compose.runtime.Immutable
import androidx.compose.runtime.ReadOnlyComposable
import androidx.compose.runtime.SideEffect
import androidx.compose.runtime.staticCompositionLocalOf
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.platform.LocalView
import androidx.core.view.WindowCompat

/** A run status's colours, ready to draw. */
@Immutable
data class StatusColourSet(val fg: Color, val container: Color, val onContainer: Color)

/** What the theme carries beyond Material's colour scheme, typography and shapes. */
@Immutable
data class AppTokens(
    val colours: ColourTokens,
    val spacing: Spacing = Spacing(),
    val sizes: Sizes = Sizes(),
    val shapes: ShapeTokens = ShapeTokens(),
    val elevation: Elevation = Elevation(),
    val type: TypeTokens = TypeTokens()
) {
    val brand: Color get() = Color(colours.brand)
    val onBrand: Color get() = Color(colours.onBrand)

    fun status(status: RunStatus): StatusColourSet = colours.status.of(status).let {
        StatusColourSet(fg = Color(it.fg), container = Color(it.container), onContainer = Color(it.onContainer))
    }
}

val LocalAppTokens = staticCompositionLocalOf<AppTokens> { error("AppTheme is not applied") }

/** The app's tokens, read inside [AppTheme]. */
object AppTheme {
    val tokens: AppTokens
        @Composable @ReadOnlyComposable
        get() = LocalAppTokens.current

    val spacing: Spacing
        @Composable @ReadOnlyComposable
        get() = LocalAppTokens.current.spacing

    val sizes: Sizes
        @Composable @ReadOnlyComposable
        get() = LocalAppTokens.current.sizes

    val shapes: ShapeTokens
        @Composable @ReadOnlyComposable
        get() = LocalAppTokens.current.shapes

    val elevation: Elevation
        @Composable @ReadOnlyComposable
        get() = LocalAppTokens.current.elevation
}

/**
 * The app's theme: the brand's colours for the system's light or dark setting, Inter at the brand's type
 * scale, the brand's corners, and the system bars' icons set to read on the theme's surface.
 */
@Composable
fun AppTheme(darkTheme: Boolean = isSystemInDarkTheme(), content: @Composable () -> Unit) {
    val colours = if (darkTheme) ColourTokens.Dark else ColourTokens.Light
    val tokens = AppTokens(colours = colours)
    val view = LocalView.current
    if (!view.isInEditMode) {
        SideEffect {
            val window = (view.context as? Activity)?.window ?: return@SideEffect
            WindowCompat.getInsetsController(window, view).apply {
                isAppearanceLightStatusBars = !darkTheme
                isAppearanceLightNavigationBars = !darkTheme
            }
        }
    }
    CompositionLocalProvider(LocalAppTokens provides tokens) {
        MaterialTheme(
            colorScheme = colours.colorScheme(darkTheme),
            typography = tokens.type.typography(BrandFontFamily),
            shapes = tokens.shapes.material(),
            content = content
        )
    }
}

private fun ShapeTokens.material(): Shapes = Shapes(
    extraSmall = small.shape(),
    small = control.shape(),
    medium = card.shape(),
    large = large.shape(),
    extraLarge = large.shape()
)

private fun ColourTokens.colorScheme(dark: Boolean): ColorScheme {
    val base = if (dark) darkColorScheme() else lightColorScheme()
    return base.copy(
        primary = Color(primary),
        onPrimary = Color(onPrimary),
        primaryContainer = Color(primaryContainer),
        onPrimaryContainer = Color(onPrimaryContainer),
        inversePrimary = Color(inversePrimary),
        secondary = Color(secondary),
        onSecondary = Color(onSecondary),
        secondaryContainer = Color(secondaryContainer),
        onSecondaryContainer = Color(onSecondaryContainer),
        tertiary = Color(tertiary),
        onTertiary = Color(onTertiary),
        tertiaryContainer = Color(tertiaryContainer),
        onTertiaryContainer = Color(onTertiaryContainer),
        error = Color(error),
        onError = Color(onError),
        errorContainer = Color(errorContainer),
        onErrorContainer = Color(onErrorContainer),
        background = Color(background),
        onBackground = Color(onBackground),
        surface = Color(surface),
        onSurface = Color(onSurface),
        surfaceVariant = Color(surfaceVariant),
        onSurfaceVariant = Color(onSurfaceVariant),
        surfaceTint = Color(surfaceTint),
        inverseSurface = Color(inverseSurface),
        inverseOnSurface = Color(inverseOnSurface),
        outline = Color(outline),
        outlineVariant = Color(outlineVariant),
        scrim = Color(scrim),
        surfaceBright = Color(surfaceBright),
        surfaceDim = Color(surfaceDim),
        surfaceContainerLowest = Color(surfaceContainerLowest),
        surfaceContainerLow = Color(surfaceContainerLow),
        surfaceContainer = Color(surfaceContainer),
        surfaceContainerHigh = Color(surfaceContainerHigh),
        surfaceContainerHighest = Color(surfaceContainerHighest)
    )
}
