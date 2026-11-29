package io.systemprompt.mobile

/** The debug build reads the launch arguments a test or the screenshot tour starts it with. */
fun readLaunchArguments(extra: (String) -> String?): LaunchArguments? = LaunchArguments.parse(extra)

/** Whether this build reads launch arguments at all. */
const val READS_LAUNCH_ARGUMENTS = true
