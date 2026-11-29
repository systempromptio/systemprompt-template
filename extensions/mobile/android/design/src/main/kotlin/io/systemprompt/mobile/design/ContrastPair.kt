package io.systemprompt.mobile.design

import kotlin.math.max
import kotlin.math.min
import kotlin.math.pow

/** A foreground drawn on a background by a component, and the WCAG contrast ratio it must reach. */
data class ContrastPair(val name: String, val foreground: Long, val background: Long, val minimum: Double)

/** WCAG 2 contrast between two opaque ARGB colours, from 1.0 to 21.0. */
fun contrastRatio(first: Long, second: Long): Double {
    val a = relativeLuminance(first)
    val b = relativeLuminance(second)
    return (max(a, b) + FLARE) / (min(a, b) + FLARE)
}

private fun relativeLuminance(argb: Long): Double {
    fun channel(shift: Int): Double {
        val value = ((argb shr shift) and CHANNEL_MASK).toDouble() / CHANNEL_MAX
        return if (value <= LINEAR_KNEE) value / LINEAR_SLOPE else ((value + GAMMA_OFFSET) / GAMMA_SCALE).pow(GAMMA)
    }
    return RED_WEIGHT * channel(RED_SHIFT) + GREEN_WEIGHT * channel(GREEN_SHIFT) + BLUE_WEIGHT * channel(BLUE_SHIFT)
}

/** AA for body text. */
const val CONTRAST_TEXT = 4.5

/** AA for large text, icons and the edges of controls. */
const val CONTRAST_NON_TEXT = 3.0

/**
 * A pair the theme ships under its minimum: [floor] is the lowest ratio the theme's waiver accepts. The list is
 * the theme's own (themegen writes it to the generated theme_waivers resource), never typed here.
 */
data class ContrastWaiver(val pair: String, val foreground: Long, val background: Long, val floor: Double)

/**
 * Every foreground and background pair the components in this directory draw. A component that draws a new
 * pair adds it here, so the contrast test covers it in both themes.
 */
fun ColourTokens.contrastPairs(): List<ContrastPair> {
    val text = listOf(
        "onPrimary on primary (filled button)" to (onPrimary to primary),
        "onPrimaryContainer on primaryContainer (avatar, selected tab)" to (onPrimaryContainer to primaryContainer),
        "onSecondary on secondary" to (onSecondary to secondary),
        "onSecondaryContainer on secondaryContainer (avatar)" to (onSecondaryContainer to secondaryContainer),
        "onTertiaryContainer on tertiaryContainer (avatar)" to (onTertiaryContainer to tertiaryContainer),
        "onError on error" to (onError to error),
        "onErrorContainer on errorContainer (sync banner, error state)" to (onErrorContainer to errorContainer),
        "onSurface on surface (screen text)" to (onSurface to surface),
        "onSurface on surfaceContainerLowest (card, field text)" to (onSurface to surfaceContainerLowest),
        "onSurface on surfaceContainerLow (sheet, bars)" to (onSurface to surfaceContainerLow),
        "onSurface on surfaceContainerHighest" to (onSurface to surfaceContainerHighest),
        "onSurface on surfaceContainerHigh (information notice)" to (onSurface to surfaceContainerHigh),
        "onSurfaceVariant on surface (supporting text)" to (onSurfaceVariant to surface),
        "onSurfaceVariant on surfaceContainerLowest (card supporting text)" to
            (onSurfaceVariant to surfaceContainerLowest),
        "onSurfaceVariant on surfaceContainerLow (bar labels)" to (onSurfaceVariant to surfaceContainerLow),
        "accentText on surface (text button)" to (accentText to surface),
        "accentText on surfaceContainerLowest (text button in a card)" to (accentText to surfaceContainerLowest),
        "secondary on surface (secondary button)" to (secondary to surface),
        "error on surface (field error)" to (error to surface),
        "error on surfaceContainerLowest" to (error to surfaceContainerLowest),
        "inverseOnSurface on inverseSurface" to (inverseOnSurface to inverseSurface),
        "onBrand on brand (brand mark)" to (onBrand to brand)
    ).map { (name, colours) -> ContrastPair(name, colours.first, colours.second, CONTRAST_TEXT) }
    val edges = listOf(
        "outline on surface (field and button edge)" to (outline to surface),
        "outline on surfaceContainerLowest" to (outline to surfaceContainerLowest),
        "primary on surfaceContainerLowest (focused field edge)" to (primary to surfaceContainerLowest)
    ).map { (name, colours) -> ContrastPair(name, colours.first, colours.second, CONTRAST_NON_TEXT) }
    val statuses = RunStatus.entries.flatMap { status ->
        val colours = this.status.of(status)
        listOf(
            ContrastPair("$status fg on surface", colours.fg, surface, CONTRAST_TEXT),
            ContrastPair("$status fg on surfaceContainerLowest", colours.fg, surfaceContainerLowest, CONTRAST_TEXT),
            ContrastPair(
                "$status onContainer on container (chip)",
                colours.onContainer,
                colours.container,
                CONTRAST_TEXT
            ),
            ContrastPair("$status fg dot on container (chip)", colours.fg, colours.container, CONTRAST_NON_TEXT)
        )
    }
    return text + edges + statuses
}

private const val CHANNEL_MASK = 0xFFL
private const val CHANNEL_MAX = 255.0
private const val RED_SHIFT = 16
private const val GREEN_SHIFT = 8
private const val BLUE_SHIFT = 0
private const val RED_WEIGHT = 0.2126
private const val GREEN_WEIGHT = 0.7152
private const val BLUE_WEIGHT = 0.0722
private const val LINEAR_KNEE = 0.04045
private const val LINEAR_SLOPE = 12.92
private const val GAMMA_OFFSET = 0.055
private const val GAMMA_SCALE = 1.055
private const val GAMMA = 2.4
private const val FLARE = 0.05
