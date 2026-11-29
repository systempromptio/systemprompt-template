package io.systemprompt.mobile.design

import java.io.File
import javax.xml.parsers.DocumentBuilderFactory
import org.junit.Assert.assertEquals
import org.junit.Assert.assertNotEquals
import org.junit.Assert.assertTrue
import org.junit.Test
import org.w3c.dom.Element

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
    fun everyPairAComponentDrawsMeetsWcagAaOrItsWaiver() {
        val waivers = mapOf("light" to waivers("values"), "dark" to waivers("values-night"))
        val failures = themes.flatMap { (theme, tokens) ->
            tokens.contrastPairs().mapNotNull { pair ->
                val ratio = contrastRatio(pair.foreground, pair.background)
                val waiver = waivers.getValue(theme)
                    .firstOrNull { it.foreground == pair.foreground && it.background == pair.background }
                val shown = "$theme: ${pair.name} is %.2f:1".format(ratio)
                when {
                    waiver == null && ratio < pair.minimum -> "$shown, needs ${pair.minimum}:1 and has no waiver"
                    waiver == null -> null
                    ratio >= pair.minimum -> "$shown and passes; the waiver ${waiver.pair} is stale"
                    ratio < waiver.floor - ROUNDING -> "$shown, under the floor ${waiver.floor} of ${waiver.pair}"
                    else -> null
                }
            }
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
        val webRoot = generated.resolve(WEB_ROOT).normalize()
        val css = webRoot.walkTopDown().filter { it.extension == "css" && isGenerated(it) }.toList()
        assertTrue("no generated CSS under $webRoot", css.isNotEmpty())
        for (file in css) {
            val header = file.useLines { lines -> lines.take(HEADER_LINES).toList() }
            assertTrue("${file.name} carries another digest", header.any { it.trim() == "digest: $digest */" })
        }
    }

    private fun isGenerated(file: File): Boolean =
        file.useLines { lines -> lines.firstOrNull().orEmpty().startsWith(GENERATED) }

    private fun element(path: String, tag: String): Element =
        DocumentBuilderFactory.newInstance().newDocumentBuilder().parse(generated.resolve(path))
            .getElementsByTagName(tag).item(0) as Element

    private fun waivers(dir: String): List<ContrastWaiver> {
        val items = DocumentBuilderFactory.newInstance().newDocumentBuilder()
            .parse(generated.resolve("$dir/theme_waivers.xml")).getElementsByTagName("item")
        return (0 until items.length).map { index -> waiver(items.item(index).textContent.trim()) }
    }

    // Each item reads "<fg role> <bg role> <floor> <fg hex> <bg hex>".
    private fun waiver(item: String): ContrastWaiver {
        val fields = item.split(" ")
        assertEquals("waiver item \"$item\"", WAIVER_FIELDS, fields.size)
        return ContrastWaiver(
            pair = "${fields[FG_ROLE]} on ${fields[BG_ROLE]}",
            foreground = argb(fields[FG_HEX]),
            background = argb(fields[BG_HEX]),
            floor = fields[FLOOR].toDouble()
        )
    }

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

        // Why: theme.generated is extensions/ui/generated/android; themegen
        // writes the web token files in place under storage/files/css.
        const val WEB_ROOT = "../../../../storage/files/css"
        const val GENERATED = "/* Generated by themegen."
        const val BLACK = 0xFF000000
        const val WHITE = 0xFFFFFFFF
        const val MAX_CONTRAST = 21.0
        const val TOLERANCE = 0.001
        const val WAIVER_FIELDS = 5
        const val FG_ROLE = 0
        const val BG_ROLE = 1
        const val FLOOR = 2
        const val FG_HEX = 3
        const val BG_HEX = 4

        // Why: the theme records each floor to two decimals.
        const val ROUNDING = 0.005
    }
}
