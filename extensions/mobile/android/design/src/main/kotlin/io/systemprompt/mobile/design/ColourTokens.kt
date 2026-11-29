package io.systemprompt.mobile.design

/**
 * Every colour the app draws with, as opaque ARGB values, for one theme.
 *
 * The roles are Material 3's colour roles, plus the brand colour (the focused field edge) and the run statuses. The values are
 * the colour resources themegen writes to extensions/ui/generated/android (light in values/, dark in
 * values-night/), which the build adds as a resource directory of this module; the mapping from each resource
 * to the theme is themegen's (tools/themegen/src/android.rs).
 */
data class ColourTokens(
    val primary: Long,
    val onPrimary: Long,
    val primaryContainer: Long,
    val onPrimaryContainer: Long,
    val inversePrimary: Long,
    val secondary: Long,
    val onSecondary: Long,
    val secondaryContainer: Long,
    val onSecondaryContainer: Long,
    val tertiary: Long,
    val onTertiary: Long,
    val tertiaryContainer: Long,
    val onTertiaryContainer: Long,
    val error: Long,
    val onError: Long,
    val errorContainer: Long,
    val onErrorContainer: Long,
    val background: Long,
    val onBackground: Long,
    val surface: Long,
    val onSurface: Long,
    val surfaceVariant: Long,
    val onSurfaceVariant: Long,
    val surfaceTint: Long,
    val inverseSurface: Long,
    val inverseOnSurface: Long,
    val outline: Long,
    val outlineVariant: Long,
    val scrim: Long,
    val surfaceBright: Long,
    val surfaceDim: Long,
    val surfaceContainerLowest: Long,
    val surfaceContainerLow: Long,
    val surfaceContainer: Long,
    val surfaceContainerHigh: Long,
    val surfaceContainerHighest: Long,
    val brand: Long,
    val onBrand: Long,
    /** Accent-coloured text (a text button's label): the theme's text.accent, which reads on every surface. */
    val accentText: Long,
    val status: StatusPalette
) {
    companion object {
        /** The tokens from the generated colour resources, each read by [colour] for one theme. */
        fun read(colour: (Int) -> Long): ColourTokens = ColourTokens(
            primary = colour(R.color.theme_primary),
            onPrimary = colour(R.color.theme_on_primary),
            primaryContainer = colour(R.color.theme_primary_container),
            onPrimaryContainer = colour(R.color.theme_on_primary_container),
            inversePrimary = colour(R.color.theme_inverse_primary),
            secondary = colour(R.color.theme_secondary),
            onSecondary = colour(R.color.theme_on_secondary),
            secondaryContainer = colour(R.color.theme_secondary_container),
            onSecondaryContainer = colour(R.color.theme_on_secondary_container),
            tertiary = colour(R.color.theme_tertiary),
            onTertiary = colour(R.color.theme_on_tertiary),
            tertiaryContainer = colour(R.color.theme_tertiary_container),
            onTertiaryContainer = colour(R.color.theme_on_tertiary_container),
            error = colour(R.color.theme_error),
            onError = colour(R.color.theme_on_error),
            errorContainer = colour(R.color.theme_error_container),
            onErrorContainer = colour(R.color.theme_on_error_container),
            background = colour(R.color.theme_background),
            onBackground = colour(R.color.theme_on_background),
            surface = colour(R.color.theme_surface),
            onSurface = colour(R.color.theme_on_surface),
            surfaceVariant = colour(R.color.theme_surface_variant),
            onSurfaceVariant = colour(R.color.theme_on_surface_variant),
            surfaceTint = colour(R.color.theme_surface_tint),
            inverseSurface = colour(R.color.theme_inverse_surface),
            inverseOnSurface = colour(R.color.theme_inverse_on_surface),
            outline = colour(R.color.theme_outline),
            outlineVariant = colour(R.color.theme_outline_variant),
            scrim = colour(R.color.theme_scrim),
            surfaceBright = colour(R.color.theme_surface_bright),
            surfaceDim = colour(R.color.theme_surface_dim),
            surfaceContainerLowest = colour(R.color.theme_surface_container_lowest),
            surfaceContainerLow = colour(R.color.theme_surface_container_low),
            surfaceContainer = colour(R.color.theme_surface_container),
            surfaceContainerHigh = colour(R.color.theme_surface_container_high),
            surfaceContainerHighest = colour(R.color.theme_surface_container_highest),
            brand = colour(R.color.theme_brand),
            onBrand = colour(R.color.theme_on_brand),
            accentText = colour(R.color.theme_accent_text),
            status = StatusPalette.read(colour)
        )
    }
}

/** A run status drawn as text or an icon on a surface (fg), or as a filled chip (container, onContainer). */
data class StatusColours(val fg: Long, val container: Long, val onContainer: Long)

/** The colours of every run status. */
data class StatusPalette(
    val running: StatusColours,
    val waiting: StatusColours,
    val succeeded: StatusColours,
    val failed: StatusColours,
    val denied: StatusColours
) {
    companion object {
        /** The status colours from the generated colour resources, each read by [colour] for one theme. */
        fun read(colour: (Int) -> Long): StatusPalette = StatusPalette(
            running = StatusColours(
                fg = colour(R.color.theme_status_running_fg),
                container = colour(R.color.theme_status_running_container),
                onContainer = colour(R.color.theme_status_running_on_container)
            ),
            waiting = StatusColours(
                fg = colour(R.color.theme_status_waiting_fg),
                container = colour(R.color.theme_status_waiting_container),
                onContainer = colour(R.color.theme_status_waiting_on_container)
            ),
            succeeded = StatusColours(
                fg = colour(R.color.theme_status_succeeded_fg),
                container = colour(R.color.theme_status_succeeded_container),
                onContainer = colour(R.color.theme_status_succeeded_on_container)
            ),
            failed = StatusColours(
                fg = colour(R.color.theme_status_failed_fg),
                container = colour(R.color.theme_status_failed_container),
                onContainer = colour(R.color.theme_status_failed_on_container)
            ),
            denied = StatusColours(
                fg = colour(R.color.theme_status_denied_fg),
                container = colour(R.color.theme_status_denied_container),
                onContainer = colour(R.color.theme_status_denied_on_container)
            )
        )
    }

    fun of(status: RunStatus): StatusColours = when (status) {
        RunStatus.Running -> running
        RunStatus.Waiting -> waiting
        RunStatus.Succeeded -> succeeded
        RunStatus.Failed -> failed
        RunStatus.Denied -> denied
    }
}

/** The states a run, a task or an approval is shown in. */
enum class RunStatus { Running, Waiting, Succeeded, Failed, Denied }
