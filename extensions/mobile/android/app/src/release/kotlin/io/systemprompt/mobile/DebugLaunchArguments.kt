package io.systemprompt.mobile

/** The release build reads no launch arguments: an intent cannot sign it in, lock it or change its version. */
@Suppress("UNUSED_PARAMETER")
fun readLaunchArguments(extra: (String) -> String?): LaunchArguments? = null

/** Whether this build reads launch arguments at all. */
const val READS_LAUNCH_ARGUMENTS = false
