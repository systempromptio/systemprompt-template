package io.systemprompt.mobile

/** The release build reads no launch arguments: an intent cannot sign it in, lock it or change its version. */
// Why: the debug build's reader of the same signature reads the intent; this one must ignore it, so its
// result is fixed by design rather than a constant the caller could use instead.
@Suppress("UNUSED_PARAMETER", "FunctionOnlyReturningConstant")
fun readLaunchArguments(extra: (String) -> String?): LaunchArguments? = null

/** Whether this build reads launch arguments at all. */
const val READS_LAUNCH_ARGUMENTS = false
