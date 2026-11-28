package io.systemprompt.mobile.design

/**
 * Every colour the app draws with, as opaque ARGB values, for one theme.
 *
 * The roles are Material 3's colour roles, plus the brand mark's own pair and
 * the run statuses. The values are derived by hand from the web product's
 * --sp- tokens (storage/files/css/admin/01-tokens-primitives.css and
 * 01-tokens-semantic.css): each OKLCH value converted to sRGB, with the
 * lightness fitted where a role needs more contrast than the web token gives.
 * The comment above each value names the token it came from and the OKLCH
 * value converted. A build step will generate this data from the product's
 * brand and theme declarations; the shape stays, the values move.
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
    /** The brand mark's tile: the brand red in both themes. */
    val brand: Long,
    val onBrand: Long,
    val status: StatusPalette
) {
    companion object {
        val Light = ColourTokens(
            // --sp-accent-fill oklch(0.535 0.200 29); oklch(0.535 0.2 29)
            primary = 0xFFC72219,
            // --sp-primitive-brand-50 (--sp-text-on-accent); oklch(0.972 0.006 95)
            onPrimary = 0xFFF7F6F1,
            // --sp-accent-dim over --sp-bg-surface, fitted; oklch(0.935 0.035 29)
            primaryContainer = 0xFFFEE2DE,
            // --sp-accent-text oklch(0.495 0.180 29), darkened for the tint; oklch(0.42 0.16 29)
            onPrimaryContainer = 0xFF90120D,
            // --sp-accent hue 29, lightened for an inverse surface; oklch(0.76 0.13 29)
            inversePrimary = 0xFFF98F81,
            // --sp-primitive-brand-600; oklch(0.264 0 0)
            secondary = 0xFF252525,
            // --sp-primitive-brand-50; oklch(0.972 0.006 95)
            onSecondary = 0xFFF7F6F1,
            // --sp-primitive-brand-200; oklch(0.891 0 0)
            secondaryContainer = 0xFFDBDBDB,
            // --sp-primitive-brand-700 (--sp-text-primary); oklch(0.196 0 0)
            onSecondaryContainer = 0xFF151515,
            // --sp-sso-brand oklch(0.663 0.147 235), fitted for text; oklch(0.5 0.12 235)
            tertiary = 0xFF006C97,
            // --sp-primitive-white; oklch(1 0 0)
            onTertiary = 0xFFFFFFFF,
            // --sp-sso-brand hue 235, tint; oklch(0.935 0.03 235)
            tertiaryContainer = 0xFFD7EDFB,
            // --sp-sso-brand hue 235, dark; oklch(0.36 0.09 235)
            onTertiaryContainer = 0xFF01435F,
            // --sp-primitive-red-500 oklch(0.637 0.208 25), fitted for text; oklch(0.505 0.18 25)
            error = 0xFFB5242A,
            // --sp-primitive-white; oklch(1 0 0)
            onError = 0xFFFFFFFF,
            // --sp-primitive-red-500 hue 25, tint; oklch(0.94 0.032 25)
            errorContainer = 0xFFFFE4E1,
            // --sp-primitive-red-500 hue 25, dark; oklch(0.4 0.15 25)
            onErrorContainer = 0xFF861118,
            // --sp-bg-base = --sp-primitive-brand-100; oklch(0.95 0.004 80)
            background = 0xFFF0EEEB,
            // --sp-text-primary = --sp-primitive-brand-700; oklch(0.196 0 0)
            onBackground = 0xFF151515,
            // --sp-bg-base = --sp-primitive-brand-100; oklch(0.95 0.004 80)
            surface = 0xFFF0EEEB,
            // --sp-text-primary = --sp-primitive-brand-700; oklch(0.196 0 0)
            onSurface = 0xFF151515,
            // --sp-primitive-brand-200; oklch(0.891 0 0)
            surfaceVariant = 0xFFDBDBDB,
            // --sp-text-secondary = --sp-primitive-brand-500; oklch(0.407 0 0)
            onSurfaceVariant = 0xFF494949,
            // --sp-accent-fill; oklch(0.535 0.2 29)
            surfaceTint = 0xFFC72219,
            // --sp-primitive-brand-700; oklch(0.196 0 0)
            inverseSurface = 0xFF151515,
            // --sp-primitive-brand-50; oklch(0.972 0.006 95)
            inverseOnSurface = 0xFFF7F6F1,
            // --sp-primitive-brand-400; oklch(0.548 0 0)
            outline = 0xFF717171,
            // --sp-border-default = --sp-primitive-brand-200; oklch(0.891 0 0)
            outlineVariant = 0xFFDBDBDB,
            // --sp-primitive-black; oklch(0 0 0)
            scrim = 0xFF000000,
            // --sp-bg-canvas = --sp-primitive-brand-50; oklch(0.972 0.006 95)
            surfaceBright = 0xFFF7F6F1,
            // --sp-primitive-brand-100, dimmed; oklch(0.9 0.004 80)
            surfaceDim = 0xFFDFDEDB,
            // --sp-bg-surface = --sp-primitive-white; oklch(1 0 0)
            surfaceContainerLowest = 0xFFFFFFFF,
            // --sp-primitive-brand-50; oklch(0.972 0.006 95)
            surfaceContainerLow = 0xFFF7F6F1,
            // between brand-100 and brand-200; oklch(0.935 0.004 80)
            surfaceContainer = 0xFFEBE9E6,
            // between brand-100 and brand-200; oklch(0.915 0.003 80)
            surfaceContainerHigh = 0xFFE4E3E1,
            // --sp-primitive-brand-200; oklch(0.891 0 0)
            surfaceContainerHighest = 0xFFDBDBDB,
            // --sp-accent-fill; oklch(0.535 0.2 29), the same in both themes
            brand = 0xFFC72219,
            // --sp-text-on-accent = --sp-primitive-brand-50; oklch(0.972 0.006 95)
            onBrand = 0xFFF7F6F1,
            status = StatusPalette(
                running = StatusColours(
                    // --sp-primitive-blue-500 oklch(0.623 0.214 259); oklch(0.5 0.15 259)
                    fg = 0xFF2760B7,
                    // --sp-primitive-blue-500 oklch(0.623 0.214 259); oklch(0.94 0.04 259)
                    container = 0xFFE0ECFE,
                    // --sp-primitive-blue-500 oklch(0.623 0.214 259); oklch(0.38 0.12 259)
                    onContainer = 0xFF143F81
                ),
                waiting = StatusColours(
                    // --sp-primitive-amber-400 oklch(0.76 0.16 75); oklch(0.5 0.15 75)
                    fg = 0xFF855904,
                    // --sp-primitive-amber-400 oklch(0.76 0.16 75); oklch(0.94 0.04 75)
                    container = 0xFFFBE8CE,
                    // --sp-primitive-amber-400 oklch(0.76 0.16 75); oklch(0.38 0.12 75)
                    onContainer = 0xFF5B3B00
                ),
                succeeded = StatusColours(
                    // --sp-primitive-green-500 oklch(0.727 0.194 149); oklch(0.5 0.15 149)
                    fg = 0xFF037832,
                    // --sp-primitive-green-500 oklch(0.727 0.194 149); oklch(0.94 0.04 149)
                    container = 0xFFDAF3DD,
                    // --sp-primitive-green-500 oklch(0.727 0.194 149); oklch(0.38 0.12 149)
                    onContainer = 0xFF02511F
                ),
                failed = StatusColours(
                    // --sp-primitive-red-500 oklch(0.637 0.208 25); oklch(0.5 0.15 25)
                    fg = 0xFFA83634,
                    // --sp-primitive-red-500 oklch(0.637 0.208 25); oklch(0.94 0.04 25)
                    container = 0xFFFFE4E1,
                    // --sp-primitive-red-500 oklch(0.637 0.208 25); oklch(0.38 0.12 25)
                    onContainer = 0xFF751F1F
                ),
                denied = StatusColours(
                    // --sp-primitive-accent-purple oklch(0.68 0.18 300); oklch(0.5 0.15 300)
                    fg = 0xFF724AAB,
                    // --sp-primitive-accent-purple oklch(0.68 0.18 300); oklch(0.94 0.04 300)
                    container = 0xFFEEE7FE,
                    // --sp-primitive-accent-purple oklch(0.68 0.18 300); oklch(0.38 0.12 300)
                    onContainer = 0xFF4D2F77
                )
            )
        )

        val Dark = ColourTokens(
            // --sp-accent hue 29, lightened for a dark ground; oklch(0.72 0.15 29)
            primary = 0xFFF47C6C,
            // --sp-accent hue 29, deep; oklch(0.24 0.08 29)
            onPrimary = 0xFF3D0A06,
            // --sp-accent-fill, darkened; oklch(0.38 0.13 29)
            primaryContainer = 0xFF791A13,
            // --sp-accent hue 29, pale; oklch(0.92 0.04 29)
            onPrimaryContainer = 0xFFFEDBD5,
            // --sp-accent-text; oklch(0.495 0.18 29)
            inversePrimary = 0xFFB1221A,
            // --sp-primitive-brand-200; oklch(0.891 0 0)
            secondary = 0xFFDBDBDB,
            // --sp-primitive-brand-700; oklch(0.196 0 0)
            onSecondary = 0xFF151515,
            // --sp-primitive-brand-600, lifted; oklch(0.3 0 0)
            secondaryContainer = 0xFF2E2E2E,
            // --sp-primitive-brand-100; oklch(0.95 0.004 80)
            onSecondaryContainer = 0xFFF0EEEB,
            // --sp-sso-brand hue 235, light; oklch(0.78 0.1 235)
            tertiary = 0xFF74C2EE,
            // --sp-sso-brand hue 235, deep; oklch(0.25 0.06 235)
            onTertiary = 0xFF012537,
            // --sp-sso-brand hue 235, dark; oklch(0.33 0.08 235)
            tertiaryContainer = 0xFF003A54,
            // --sp-sso-brand hue 235, pale; oklch(0.92 0.03 235)
            onTertiaryContainer = 0xFFD2E8F6,
            // --sp-primitive-red-400 oklch(0.70 0.17 20), lifted; oklch(0.74 0.14 22)
            error = 0xFFF68482,
            // --sp-primitive-red-500 hue 25, deep; oklch(0.25 0.08 25)
            onError = 0xFF400C0C,
            // --sp-primitive-red-500 hue 25, dark; oklch(0.3 0.09 25)
            errorContainer = 0xFF521615,
            // --sp-primitive-red-500 hue 25, pale; oklch(0.91 0.045 25)
            onErrorContainer = 0xFFFED6D2,
            // --sp-primitive-brand-800; oklch(0.15 0 0)
            background = 0xFF0B0B0B,
            // --sp-primitive-brand-50; oklch(0.972 0.006 95)
            onBackground = 0xFFF7F6F1,
            // --sp-primitive-brand-800; oklch(0.15 0 0)
            surface = 0xFF0B0B0B,
            // --sp-primitive-brand-50; oklch(0.972 0.006 95)
            onSurface = 0xFFF7F6F1,
            // --sp-primitive-brand-600; oklch(0.264 0 0)
            surfaceVariant = 0xFF252525,
            // --sp-primitive-brand-300; oklch(0.775 0 0)
            onSurfaceVariant = 0xFFB6B6B6,
            // dark primary; oklch(0.72 0.15 29)
            surfaceTint = 0xFFF47C6C,
            // --sp-primitive-brand-100; oklch(0.95 0.004 80)
            inverseSurface = 0xFFF0EEEB,
            // --sp-primitive-brand-700; oklch(0.196 0 0)
            inverseOnSurface = 0xFF151515,
            // between brand-400 and brand-300; oklch(0.6 0 0)
            outline = 0xFF808080,
            // --sp-primitive-brand-600, lifted; oklch(0.33 0 0)
            outlineVariant = 0xFF353535,
            // --sp-primitive-black; oklch(0 0 0)
            scrim = 0xFF000000,
            // --sp-primitive-brand-600, lifted; oklch(0.3 0 0)
            surfaceBright = 0xFF2E2E2E,
            // --sp-primitive-brand-800; oklch(0.15 0 0)
            surfaceDim = 0xFF0B0B0B,
            // --sp-primitive-brand-900; oklch(0.117 0 0)
            surfaceContainerLowest = 0xFF050505,
            // between brand-800 and brand-700; oklch(0.175 0 0)
            surfaceContainerLow = 0xFF101010,
            // --sp-primitive-brand-700; oklch(0.196 0 0)
            surfaceContainer = 0xFF151515,
            // between brand-700 and brand-600; oklch(0.225 0 0)
            surfaceContainerHigh = 0xFF1C1C1C,
            // --sp-primitive-brand-600; oklch(0.264 0 0)
            surfaceContainerHighest = 0xFF252525,
            // --sp-accent-fill; oklch(0.535 0.2 29), the same in both themes
            brand = 0xFFC72219,
            // --sp-text-on-accent = --sp-primitive-brand-50; oklch(0.972 0.006 95)
            onBrand = 0xFFF7F6F1,
            status = StatusPalette(
                running = StatusColours(
                    // --sp-primitive-blue-500 oklch(0.623 0.214 259); oklch(0.78 0.12 259)
                    fg = 0xFF8CB9FF,
                    // --sp-primitive-blue-500 oklch(0.623 0.214 259); oklch(0.29 0.06 259)
                    container = 0xFF182B49,
                    // --sp-primitive-blue-500 oklch(0.623 0.214 259); oklch(0.91 0.05 259)
                    onContainer = 0xFFD1E3FE
                ),
                waiting = StatusColours(
                    // --sp-primitive-amber-400 oklch(0.76 0.16 75); oklch(0.78 0.12 75)
                    fg = 0xFFE4AC59,
                    // --sp-primitive-amber-400 oklch(0.76 0.16 75); oklch(0.29 0.06 75)
                    container = 0xFF3C2601,
                    // --sp-primitive-amber-400 oklch(0.76 0.16 75); oklch(0.91 0.05 75)
                    onContainer = 0xFFF5DDBD
                ),
                succeeded = StatusColours(
                    // --sp-primitive-green-500 oklch(0.727 0.194 149); oklch(0.78 0.12 149)
                    fg = 0xFF7ECD8D,
                    // --sp-primitive-green-500 oklch(0.727 0.194 149); oklch(0.29 0.06 149)
                    container = 0xFF12331A,
                    // --sp-primitive-green-500 oklch(0.727 0.194 149); oklch(0.91 0.05 149)
                    onContainer = 0xFFCBEBD0
                ),
                failed = StatusColours(
                    // --sp-primitive-red-500 oklch(0.637 0.208 25); oklch(0.78 0.12 25)
                    fg = 0xFFFB9890,
                    // --sp-primitive-red-500 oklch(0.637 0.208 25); oklch(0.29 0.06 25)
                    container = 0xFF451E1C,
                    // --sp-primitive-red-500 oklch(0.637 0.208 25); oklch(0.91 0.05 25)
                    onContainer = 0xFFFFD6D2
                ),
                denied = StatusColours(
                    // --sp-primitive-accent-purple oklch(0.68 0.18 300); oklch(0.78 0.12 300)
                    fg = 0xFFC3A5F9,
                    // --sp-primitive-accent-purple oklch(0.68 0.18 300); oklch(0.29 0.06 300)
                    container = 0xFF302445,
                    // --sp-primitive-accent-purple oklch(0.68 0.18 300); oklch(0.91 0.05 300)
                    onContainer = 0xFFE6DAFE
                )
            )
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
