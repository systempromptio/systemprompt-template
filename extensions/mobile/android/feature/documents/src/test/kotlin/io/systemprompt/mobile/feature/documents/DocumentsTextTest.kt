package io.systemprompt.mobile.feature.documents

import java.time.Instant
import java.time.ZoneId
import java.util.Locale
import org.junit.Assert.assertEquals
import org.junit.Assert.assertFalse
import org.junit.Assert.assertNull
import org.junit.Assert.assertTrue
import org.junit.Test
import uniffi.systemprompt_mobile.CertificateRefusal
import uniffi.systemprompt_mobile.FeatureFault
import uniffi.systemprompt_mobile.TransportFailure

class DocumentsTextTest {
    @Test
    fun anInstantIsShownToTheMinuteInTheDevicesZone() {
        val text = formatInstant(Instant.parse("2026-11-28T09:30:59Z"), ZoneId.of("Europe/London"), Locale.UK)
        assertTrue(text, text.contains("09:30"))
        assertFalse(text, text.contains(":59"))
    }

    @Test
    fun aServedInstantIsReadWithItsOffsetAndTextThatIsNotOneIsNot() {
        assertEquals(Instant.parse("2026-11-28T09:30:00Z"), servedInstant("2026-11-28T09:30:00Z"))
        assertEquals(Instant.parse("2026-11-28T08:30:00Z"), servedInstant("2026-11-28T09:30:00+01:00"))
        assertNull(servedInstant("yesterday"))
    }

    @Test
    fun aSizeIsDrawnInTheLargestUnitBelowItsAmount() {
        assertEquals(SizeAmount(SizeUnit.Bytes, 512.0), sizeAmount(512u))
        assertEquals(SizeAmount(SizeUnit.Kilobytes, 2.0), sizeAmount(2048u))
        assertEquals(SizeAmount(SizeUnit.Megabytes, 1.5), sizeAmount(1_572_864u))
        assertEquals(SizeUnit.Gigabytes, sizeAmount(3_221_225_472u).unit)
    }

    @Test
    fun onlyAConnectionThatDidNotReachTheInstanceIsOffline() {
        assertTrue(FeatureFault.Network(TransportFailure.Connect).isOffline())
        assertFalse(FeatureFault.Network(TransportFailure.Certificate(CertificateRefusal.UNTRUSTED)).isOffline())
        assertFalse(FeatureFault.PolicyDenied.isOffline())
    }
}
