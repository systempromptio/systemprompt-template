package io.systemprompt.mobile.design

import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.ui.unit.Dp
import androidx.compose.ui.unit.dp

/**
 * The spacing scale: the web product's --sp-space-1 to --sp-space-16 (0.25rem steps, 1rem = 16dp). A gap,
 * a padding or an offset is one of these; nothing else.
 */
data class Spacing(
    /** --sp-space-1 */
    val x1: Dp = 4.dp,
    /** --sp-space-2 */
    val x2: Dp = 8.dp,
    /** --sp-space-3 */
    val x3: Dp = 12.dp,
    /** --sp-space-4 */
    val x4: Dp = 16.dp,
    /** --sp-space-5: the screen gutter on a phone. */
    val x5: Dp = 20.dp,
    /** --sp-space-6 */
    val x6: Dp = 24.dp,
    /** --sp-space-8 */
    val x8: Dp = 32.dp,
    /** --sp-space-10 */
    val x10: Dp = 40.dp,
    /** --sp-space-12 */
    val x12: Dp = 48.dp,
    /** --sp-space-16 */
    val x16: Dp = 64.dp,
    /** The smallest box anything tappable is given (Android's 48dp touch target). */
    val touchTarget: Dp = 48.dp,
    /** The widest a column of content grows on a tablet or a phone held sideways. */
    val contentMaxWidth: Dp = 560.dp
)

/** The fixed sizes the components draw at: icons, avatars, control heights and strokes. */
data class Sizes(
    val iconSmall: Dp = 16.dp,
    val icon: Dp = 20.dp,
    val iconLarge: Dp = 24.dp,
    val statusDot: Dp = 8.dp,
    val avatarSmall: Dp = 32.dp,
    val avatar: Dp = 40.dp,
    val avatarLarge: Dp = 56.dp,
    val emptyIllustration: Dp = 72.dp,
    /** A button or a field: a touch target and a little more, so a label at 2x font scale still breathes. */
    val control: Dp = 52.dp,
    val listRow: Dp = 56.dp,
    val topBar: Dp = 64.dp,
    val bottomBar: Dp = 72.dp,
    val navIndicatorWidth: Dp = 56.dp,
    val navIndicatorHeight: Dp = 32.dp,
    val sheetHandleWidth: Dp = 36.dp,
    val sheetHandleHeight: Dp = 4.dp,
    val hairline: Dp = 1.dp,
    /** The space above and below a filter pill's label, so a pill is one text line and a little more. */
    val pillInset: Dp = 2.dp,
    val focusStroke: Dp = 2.dp,
    val spinnerStroke: Dp = 2.dp
)

/**
 * One corner set in dp, clockwise from top-start. The brand's corners are asymmetric: the top-end corner is
 * cut tighter than the other three (--sp-corners-*), which is what makes a card read as the product's.
 */
data class Corners(val topStart: Dp, val topEnd: Dp, val bottomEnd: Dp, val bottomStart: Dp) {
    fun shape(): RoundedCornerShape = RoundedCornerShape(topStart, topEnd, bottomEnd, bottomStart)
}

/** The shapes the components are cut from. */
data class ShapeTokens(
    /** Chips and badges: --sp-corners-sm (0.375rem 0.125rem). */
    val small: Corners = Corners(6.dp, 2.dp, 6.dp, 6.dp),
    /** Buttons, fields and list rows: between --sp-corners-sm and -md. */
    val control: Corners = Corners(12.dp, 4.dp, 12.dp, 12.dp),
    /** Cards, banners and avatars: --sp-corners-md (1.125rem 0.375rem). */
    val card: Corners = Corners(18.dp, 6.dp, 18.dp, 18.dp),
    /** Large surfaces: --sp-corners-lg (1.5rem 0.5rem). */
    val large: Corners = Corners(24.dp, 8.dp, 24.dp, 24.dp),
    /** A bottom sheet: --sp-corners-lg on its top edge only. */
    val sheet: Corners = Corners(24.dp, 8.dp, 0.dp, 0.dp)
)

/** Elevation in dp: tonal level of a surface, and the shadow it casts where one is wanted. */
data class Elevation(
    val level0: Dp = 0.dp,
    val level1: Dp = 1.dp,
    val level2: Dp = 3.dp,
    val level3: Dp = 6.dp,
    val level4: Dp = 8.dp
)
