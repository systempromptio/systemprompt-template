package io.systemprompt.mobile

import org.junit.Assert.assertEquals
import org.junit.Assert.assertFalse
import org.junit.Assert.assertNull
import org.junit.Assert.assertTrue
import org.junit.Test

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
    fun anIntentWithoutTheArgumentsIsAnOrdinaryLaunch() {
        assertNull(readLaunchArguments { null })
    }
}
