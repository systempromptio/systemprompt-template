package io.systemprompt.mobile.design

import androidx.compose.material3.Typography
import androidx.compose.ui.text.TextStyle
import androidx.compose.ui.text.font.Font
import androidx.compose.ui.text.font.FontFamily
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.text.style.LineHeightStyle
import androidx.compose.ui.unit.em
import androidx.compose.ui.unit.sp
import io.systemprompt.mobile.R

/**
 * One step of the type scale: size and line height in sp, weight (100 to 900) and tracking in em. Data a
 * generator can emit; [toTextStyle] makes it a Compose style.
 */
data class TypeStep(val size: Float, val lineHeight: Float, val weight: Int, val tracking: Float = 0f)

/**
 * The type scale, display to label. The sizes are Material 3's; the weights and the tight tracking of the
 * large steps follow the web product (--sp-font-semibold headings, --sp-tracking-tight -0.02em).
 */
data class TypeTokens(
    val displayLarge: TypeStep = TypeStep(size = 57f, lineHeight = 64f, weight = 600, tracking = -0.02f),
    val displayMedium: TypeStep = TypeStep(size = 45f, lineHeight = 52f, weight = 600, tracking = -0.02f),
    val displaySmall: TypeStep = TypeStep(size = 36f, lineHeight = 44f, weight = 600, tracking = -0.02f),
    val headlineLarge: TypeStep = TypeStep(size = 32f, lineHeight = 40f, weight = 600, tracking = -0.02f),
    val headlineMedium: TypeStep = TypeStep(size = 28f, lineHeight = 36f, weight = 600, tracking = -0.02f),
    val headlineSmall: TypeStep = TypeStep(size = 24f, lineHeight = 32f, weight = 600, tracking = -0.01f),
    val titleLarge: TypeStep = TypeStep(size = 20f, lineHeight = 28f, weight = 600, tracking = -0.01f),
    val titleMedium: TypeStep = TypeStep(size = 16f, lineHeight = 24f, weight = 600),
    val titleSmall: TypeStep = TypeStep(size = 14f, lineHeight = 20f, weight = 600),
    val bodyLarge: TypeStep = TypeStep(size = 16f, lineHeight = 24f, weight = 400),
    val bodyMedium: TypeStep = TypeStep(size = 14f, lineHeight = 20f, weight = 400),
    val bodySmall: TypeStep = TypeStep(size = 12f, lineHeight = 16f, weight = 400),
    val labelLarge: TypeStep = TypeStep(size = 15f, lineHeight = 20f, weight = 600),
    val labelMedium: TypeStep = TypeStep(size = 12f, lineHeight = 16f, weight = 500, tracking = 0.01f),
    val labelSmall: TypeStep = TypeStep(size = 11f, lineHeight = 16f, weight = 600, tracking = 0.05f)
) {
    fun typography(family: FontFamily): Typography = Typography(
        displayLarge = displayLarge.toTextStyle(family),
        displayMedium = displayMedium.toTextStyle(family),
        displaySmall = displaySmall.toTextStyle(family),
        headlineLarge = headlineLarge.toTextStyle(family),
        headlineMedium = headlineMedium.toTextStyle(family),
        headlineSmall = headlineSmall.toTextStyle(family),
        titleLarge = titleLarge.toTextStyle(family),
        titleMedium = titleMedium.toTextStyle(family),
        titleSmall = titleSmall.toTextStyle(family),
        bodyLarge = bodyLarge.toTextStyle(family),
        bodyMedium = bodyMedium.toTextStyle(family),
        bodySmall = bodySmall.toTextStyle(family),
        labelLarge = labelLarge.toTextStyle(family),
        labelMedium = labelMedium.toTextStyle(family),
        labelSmall = labelSmall.toTextStyle(family)
    )
}

fun TypeStep.toTextStyle(family: FontFamily): TextStyle = TextStyle(
    fontFamily = family,
    fontWeight = FontWeight(weight),
    fontSize = size.sp,
    lineHeight = lineHeight.sp,
    letterSpacing = tracking.em,
    lineHeightStyle = LineHeightStyle(
        alignment = LineHeightStyle.Alignment.Center,
        trim = LineHeightStyle.Trim.None
    )
)

/**
 * Inter, the web product's typeface (--sp-font-family), bundled at the four weights the web serves. The
 * files are the web's own woff2 files converted to TrueType; Inter is licensed under the SIL Open Font
 * License 1.1, and the notice travels in each file's name table.
 */
val BrandFontFamily: FontFamily = FontFamily(
    Font(R.font.inter_regular, FontWeight.Normal),
    Font(R.font.inter_medium, FontWeight.Medium),
    Font(R.font.inter_semibold, FontWeight.SemiBold),
    Font(R.font.inter_bold, FontWeight.Bold)
)
