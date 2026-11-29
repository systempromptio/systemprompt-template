package io.systemprompt.mobile.feature.api

import org.junit.Assert.assertEquals
import org.junit.Assert.assertTrue
import org.junit.Test

class ScreensTest {
    /** Every route pattern [Routes] defines, read from its constants so a new one cannot be left out. */
    private val patterns: Set<String> = Routes::class.java.declaredFields
        .filter { java.lang.reflect.Modifier.isStatic(it.modifiers) && it.type == String::class.java }
        .filter { it.name != "EXTRA_ROUTE" && it.name != "INSTANCE" }
        .map { it.get(null) as String }
        .toSet()

    @Test
    fun everyRouteDrawsAtLeastOneScreen() {
        assertEquals(patterns, Screens.byRoute.keys)
        Screens.byRoute.forEach { (route, screens) -> assertTrue(route, screens.isNotEmpty()) }
    }

    @Test
    fun everyScreenIsNamedFeatureDotScreen() {
        val named = Regex("^[a-z_]+\\.[a-z_]+$")
        (Screens.byRoute.values.flatten() + Screens.signIn).forEach { assertTrue(it, named.matches(it)) }
        Screens.signIn.forEach { assertTrue(it, it.startsWith("sign_in.")) }
    }
}
