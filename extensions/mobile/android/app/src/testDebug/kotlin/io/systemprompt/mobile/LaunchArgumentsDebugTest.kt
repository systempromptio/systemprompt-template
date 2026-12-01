package io.systemprompt.mobile

import org.junit.Assert.assertEquals
import org.junit.Assert.assertFalse
import org.junit.Assert.assertNull
import org.junit.Assert.assertTrue
import org.junit.Test
import uniffi.systemprompt_mobile.ManagedConfig

class LaunchArgumentsDebugTest {
    @Test
    fun theDebugBuildReadsTheInstanceAndThePairingCode() {
        val extras = mapOf(
            LaunchArguments.INSTANCE to "http://127.0.0.1:8765",
            LaunchArguments.PAIRING_CODE to "PAIR-SHELL-01"
        )
        assertTrue(READS_LAUNCH_ARGUMENTS)
        assertEquals(
            LaunchArguments(instance = "http://127.0.0.1:8765", pairingCode = "PAIR-SHELL-01"),
            readLaunchArguments { extras[it] }
        )
    }

    @Test
    fun theDebugBuildTrustsTheFirstKeyOnlyWhenAskedWithTrue() {
        val asked = mapOf(
            LaunchArguments.INSTANCE to "http://127.0.0.1:8765",
            LaunchArguments.TRUST_FIRST_KEY to "true"
        )
        assertTrue(readLaunchArguments { asked[it] }?.trustFirstKey == true)
        val other = asked + (LaunchArguments.TRUST_FIRST_KEY to "yes")
        assertFalse(readLaunchArguments { other[it] }?.trustFirstKey == true)
    }

    @Test
    fun theDebugLockIsAManagedConfigurationThatAllowsNoOtherInstance() {
        val extras = mapOf(LaunchArguments.LOCKED_INSTANCE to "http://127.0.0.1:8765")
        assertEquals(
            ManagedConfig(
                defaultInstance = "http://127.0.0.1:8765",
                pinnedManifestKey = null,
                otherInstancesAllowed = false
            ),
            readLaunchArguments { extras[it] }?.managed()
        )
        assertNull(LaunchArguments(instance = "http://127.0.0.1:8765").managed())
    }

    @Test
    fun theDebugBuildStartsSignedOutOnlyWhenAskedWithTrue() {
        val asked = mapOf(LaunchArguments.SIGNED_OUT to "true")
        assertEquals(LaunchArguments(signedOut = true), readLaunchArguments { asked[it] })
        val other = mapOf(LaunchArguments.SIGNED_OUT to "yes")
        assertNull(readLaunchArguments { other[it] })
    }

    @Test
    fun anIntentWithoutTheArgumentsIsAnOrdinaryLaunch() {
        assertNull(readLaunchArguments { null })
    }
}
