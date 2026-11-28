package io.systemprompt.mobile.design

import org.junit.Assert.assertEquals
import org.junit.Assert.assertNotEquals
import org.junit.Assert.assertTrue
import org.junit.Test

class ColourTokensTest {
    private val themes = mapOf("light" to ColourTokens.Light, "dark" to ColourTokens.Dark)

    @Test
    fun lightAndDarkDiffer() {
        assertNotEquals(ColourTokens.Light, ColourTokens.Dark)
    }

    @Test
    fun everyColourIsOpaque() {
        for ((theme, tokens) in themes) {
            for ((name, colour) in tokens.allColours()) {
                assertEquals("$theme $name is not opaque", OPAQUE, colour ushr ALPHA_SHIFT)
            }
        }
    }

    @Test
    fun everyPairAComponentDrawsMeetsWcagAa() {
        val failures = themes.flatMap { (theme, tokens) ->
            tokens.contrastPairs()
                .map { pair -> Triple(theme, pair, contrastRatio(pair.foreground, pair.background)) }
                .filter { (_, pair, ratio) -> ratio < pair.minimum }
                .map { (theme, pair, ratio) -> "$theme: ${pair.name} is %.2f:1, needs ${pair.minimum}:1".format(ratio) }
        }
        assertTrue(failures.joinToString("\n"), failures.isEmpty())
    }

    @Test
    fun theContrastOfBlackOnWhiteIsTwentyOne() {
        assertEquals(MAX_CONTRAST, contrastRatio(BLACK, WHITE), TOLERANCE)
        assertEquals(1.0, contrastRatio(WHITE, WHITE), TOLERANCE)
    }

    private fun ColourTokens.allColours(): List<Pair<String, Long>> {
        val roles = ColourTokens::class.java.declaredFields
            .filter { it.type == java.lang.Long.TYPE }
            .map { field ->
                field.isAccessible = true
                field.name to field.getLong(this)
            }
        val statuses = RunStatus.entries.flatMap { status ->
            val colours = this.status.of(status)
            listOf(
                "$status fg" to colours.fg,
                "$status container" to colours.container,
                "$status on" to colours.onContainer
            )
        }
        return roles + statuses
    }

    private companion object {
        const val OPAQUE = 0xFFL
        const val ALPHA_SHIFT = 24
        const val BLACK = 0xFF000000
        const val WHITE = 0xFFFFFFFF
        const val MAX_CONTRAST = 21.0
        const val TOLERANCE = 0.001
    }
}
