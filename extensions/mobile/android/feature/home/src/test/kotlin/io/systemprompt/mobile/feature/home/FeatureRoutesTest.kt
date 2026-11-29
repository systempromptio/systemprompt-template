package io.systemprompt.mobile.feature.home

import io.systemprompt.mobile.feature.api.Routes
import org.junit.Assert.assertEquals
import org.junit.Test
import uniffi.systemprompt_mobile.Feature

/** Builds with any feature set: a disabled feature's route names it and leads back to it. */
class FeatureRoutesTest {
    @Test
    fun aDisabledFeatureHasARouteBackToItsName() {
        Feature.entries.forEach { feature ->
            assertEquals(feature, featureOfRoute(feature.routeName()))
        }
        assertEquals("disabled/documents", Routes.disabled(Feature.DOCUMENTS.routeName()))
    }
}
