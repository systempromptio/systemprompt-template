package io.systemprompt.mobile.design

import org.junit.Assert.assertEquals
import org.junit.Assert.assertNotEquals
import org.junit.Assert.assertTrue
import org.junit.Test
import org.w3c.dom.Element
import java.io.File
import javax.xml.parsers.DocumentBuilderFactory

class ColourTokensTest {
    private val generated = File(System.getProperty("theme.generated") ?: error("theme.generated is not set"))
    private val light = resources("values/colors.xml")
    private val dark = resources("values-night/colors.xml")
    private val themes = mapOf("light" to tokens(light), "dark" to tokens(dark))

    @Test
    fun lightAndDarkNameTheSameColours() {
        assertEquals(light.keys, dark.keys)
    }

    @Test
    fun lightAndDarkDiffer() {
        assertNotEquals(themes.getValue("light"), themes.getValue("dark"))
    }

    @Test
    fun everyColourIsOpaque() {
        for ((theme, values) in mapOf("light" to light, "dark" to dark)) {
            for ((name, colour) in values) {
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

    @Test
    fun theDigestStringIsTheOneInTheGeneratedCss() {
        val digest = element("values/theme_digest.xml", "string").textContent.trim()
        val css = generated.resolve("../web").walkTopDown().filter { it.extension == "css" }.toList()
        assertTrue("no generated CSS under ${generated.resolve("../web")}", css.isNotEmpty())
        for (file in css) {
            val header = file.useLines { lines -> lines.take(HEADER_LINES).toList() }
            assertTrue("${file.name} carries another digest", header.any { it.trim() == "digest: $digest */" })
        }
    }

    private fun element(path: String, tag: String): Element =
        DocumentBuilderFactory.newInstance().newDocumentBuilder().parse(generated.resolve(path))
            .getElementsByTagName(tag).item(0) as Element

    private fun resources(path: String): Map<String, Long> {
        val nodes = DocumentBuilderFactory.newInstance().newDocumentBuilder().parse(generated.resolve(path))
            .getElementsByTagName("color")
        return (0 until nodes.length).associate { index ->
            val node = nodes.item(index) as Element
            node.getAttribute("name") to argb(node.textContent.trim())
        }
    }

    private fun argb(hex: String): Long {
        val digits = hex.removePrefix("#")
        val value = digits.toLong(HEX_RADIX)
        return if (digits.length == RGB_DIGITS) value or OPAQUE_ALPHA else value
    }

    private fun tokens(values: Map<String, Long>): ColourTokens {
        val names = R.color::class.java.fields.associate { it.getInt(null) to it.name }
        return ColourTokens.read { id ->
            val name = names[id] ?: error("no colour resource has id $id")
            values[name] ?: error("$name is not generated")
        }
    }

    private companion object {
        const val OPAQUE = 0xFFL
        const val ALPHA_SHIFT = 24
        const val OPAQUE_ALPHA = 0xFF000000L
        const val HEX_RADIX = 16
        const val RGB_DIGITS = 6
        const val HEADER_LINES = 5
        const val BLACK = 0xFF000000
        const val WHITE = 0xFFFFFFFF
        const val MAX_CONTRAST = 21.0
        const val TOLERANCE = 0.001
    }
}
