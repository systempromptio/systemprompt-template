package io.systemprompt.mobile.feature.api

import org.junit.Assert.assertEquals
import org.junit.Assert.assertNull
import org.junit.Test

class RoutesTest {
    @Test
    fun aBuiltRouteMatchesItsPatternAndCarriesItsArgument() {
        val route = Routes.approval("call-approve-1")
        assertEquals("approvals/request/call-approve-1", route)
        assertEquals("call-approve-1", Routes.match(Routes.APPROVAL, route)?.get("callId"))
    }

    @Test
    fun anArgumentWithASlashSurvivesTheRoundTrip() {
        val route = Routes.run("a/b%c")
        assertEquals("a/b%c", Routes.match(Routes.RUN, route)?.get("contextId"))
    }

    @Test
    fun aRouteOfAnotherShapeDoesNotMatch() {
        assertNull(Routes.match(Routes.APPROVAL, Routes.RUNS))
        assertNull(Routes.match(Routes.APPROVAL, "approvals/request/"))
        assertEquals(RouteArguments(), Routes.match(Routes.HOME, Routes.HOME))
    }
}
