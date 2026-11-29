package io.systemprompt.mobile

import uniffi.systemprompt_mobile.SignInInterface
import uniffi.systemprompt_mobile.SignInPath

/**
 * What a test or the screenshot tour starts the app with, so it signs in without typing: the instance, a
 * pairing code, a managed lock and a reported version. Only the debug build reads them (src/debug's
 * [readLaunchArguments]); the release build's reader returns null whatever the intent holds.
 */
data class LaunchArguments(
    val instance: String? = null,
    val pairingCode: String? = null,
    val lockedInstance: String? = null,
    val appVersion: String? = null,
    val pairing: Boolean = false
) {
    companion object {
        const val INSTANCE = "debug.instance"
        const val PAIRING_CODE = "debug.pairing_code"
        const val LOCKED_INSTANCE = "debug.locked_instance"
        const val APP_VERSION = "debug.app_version"
        const val PATH = "debug.path"
        const val PATH_PAIRING = "pairing"

        /** The arguments [extra] holds, or null when it holds none. */
        fun parse(extra: (String) -> String?): LaunchArguments? {
            val arguments = LaunchArguments(
                instance = extra(INSTANCE),
                pairingCode = extra(PAIRING_CODE),
                lockedInstance = extra(LOCKED_INSTANCE),
                appVersion = extra(APP_VERSION),
                pairing = extra(PATH) == PATH_PAIRING
            )
            return arguments.takeIf { it != LaunchArguments() }
        }
    }
}

/**
 * Drives the sign-in the way a person would, with the launch arguments in place of typing: the address, then
 * the pairing-code path, then the code. Each step is the library's action; nothing is decided here.
 */
suspend fun signInWith(signIn: SignInInterface, arguments: LaunchArguments) {
    val instance = arguments.instance ?: return
    signIn.enterAddress(instance)
    if (arguments.pairing || arguments.pairingCode != null) signIn.choosePath(SignInPath.PAIRING_CODE)
    arguments.pairingCode?.let { signIn.pairingCode(it) }
}
