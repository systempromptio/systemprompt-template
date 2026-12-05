package io.systemprompt.mobile

import android.content.Context
import android.net.ConnectivityManager
import android.net.NetworkCapabilities
import androidx.test.ext.junit.runners.AndroidJUnit4
import kotlinx.coroutines.runBlocking
import org.junit.Assert.assertEquals
import org.junit.Assert.assertTrue
import org.junit.Assume.assumeTrue
import org.junit.Test
import org.junit.runner.RunWith
import uniffi.systemprompt_mobile.MobileException

/**
 * The shared library's transport policy, through discovery (risk 18): the
 * system certificate verifier is initialised and accepts a publicly trusted
 * host, rejects a self-signed one, and plain HTTP is refused except to
 * loopback and the development hosts the debug build lists in its
 * CleartextPolicy.
 */
@RunWith(AndroidJUnit4::class)
class TlsPolicyTest {
    private val instances get() = TestInstance.app.instances()

    private suspend fun discoveryFailure(address: String): Throwable? =
        runCatching { instances.discover(address) }.exceptionOrNull()

    @Test
    fun aPubliclyTrustedHostPassesTheSystemVerifier() = runBlocking {
        val connectivity =
            TestInstance.application.getSystemService(Context.CONNECTIVITY_SERVICE) as ConnectivityManager
        val capabilities = connectivity.getNetworkCapabilities(connectivity.activeNetwork)
        assumeTrue(
            "the emulator has no validated network",
            capabilities?.hasCapability(NetworkCapabilities.NET_CAPABILITY_VALIDATED) == true
        )

        val failure = discoveryFailure(PUBLIC_HOST)

        // Why: the host is no instance, so discovery fails, but only after the
        // handshake: a refused certificate would read as CertificateRefused (or Network).
        assertTrue(
            "the TLS handshake with $PUBLIC_HOST failed: $failure",
            failure !is MobileException.Network && failure !is MobileException.CertificateRefused
        )
        TestInstance.log("tls: $PUBLIC_HOST verified; discovery then ended in $failure")
    }

    @Test
    fun aSelfSignedCertificateIsRejected() = runBlocking {
        assertEquals(TestInstance.DISPLAY_NAME, instances.discover(TestInstance.address).displayName)

        val failure = discoveryFailure(TestInstance.selfSigned)

        // Why: the library names a refused certificate (CertificateRefused); a transport that cannot tell reads as
        // Network. Either is a refusal; only a discovery past the handshake would mean it was accepted.
        assertTrue(
            "a self-signed host was accepted: $failure",
            failure is MobileException.CertificateRefused || failure is MobileException.Network
        )
        TestInstance.log("tls: ${TestInstance.selfSigned} refused with $failure")
    }

    @Test
    fun plainHttpIsRefusedOutsideTheDevelopmentException() = runBlocking {
        val failure = discoveryFailure(PLAIN_PUBLIC_HOST)

        assertTrue("plain HTTP to a public host was not refused: $failure", failure is MobileException.CleartextRefused)
        assertEquals(TestInstance.DISPLAY_NAME, instances.discover(TestInstance.address).displayName)
        TestInstance.log("tls: $PLAIN_PUBLIC_HOST refused with $failure; ${TestInstance.address} admitted")
    }

    private companion object {
        const val PUBLIC_HOST = "https://example.com"
        const val PLAIN_PUBLIC_HOST = "http://example.com"
    }
}
