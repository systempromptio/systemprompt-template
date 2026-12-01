package io.systemprompt.mobile

import org.junit.Assert.assertFalse
import org.junit.Assert.assertNull
import org.junit.Test

/** The release build has no launch arguments: every one a debug build reads is ignored. */
class LaunchArgumentsReleaseTest {
    @Test
    fun theReleaseBuildIgnoresEveryLaunchArgument() {
        val extras = mapOf(
            LaunchArguments.INSTANCE to "http://127.0.0.1:8765",
            LaunchArguments.PAIRING_CODE to "PAIR-SHELL-01",
            LaunchArguments.LOCKED_INSTANCE to "http://127.0.0.1:8765",
            LaunchArguments.APP_VERSION to "0.0.1",
            LaunchArguments.PATH to LaunchArguments.PATH_PAIRING,
            LaunchArguments.TRUST_FIRST_KEY to "true",
            LaunchArguments.SIGNED_OUT to "true"
        )
        assertFalse(READS_LAUNCH_ARGUMENTS)
        assertNull(readLaunchArguments { extras[it] })
    }
}
