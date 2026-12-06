package io.systemprompt.mobile

import kotlinx.coroutines.delay
import kotlinx.coroutines.launch
import uniffi.systemprompt_mobile.App
import uniffi.systemprompt_mobile.KeyTrust
import uniffi.systemprompt_mobile.ManagedConfig
import uniffi.systemprompt_mobile.MobileException
import uniffi.systemprompt_mobile_app.launchSignIn

/**
 * What a test or the screenshot tour starts the app with, so it signs in without typing: the instance, a
 * pairing code, a managed lock, a reported version, and whether the first manifest key is trusted unasked. A
 * signed-out start is the app without its data (`pm clear`): the sealed credential the shell restores from
 * goes only with it.
 * Only the debug build reads them (src/debug's [readLaunchArguments]); the release build's reader returns
 * null whatever the intent holds.
 */
data class LaunchArguments(
    val instance: String? = null,
    val pairingCode: String? = null,
    val lockedInstance: String? = null,
    val appVersion: String? = null,
    val pairing: Boolean = false,
    val trustFirstKey: Boolean = false
) {
    /** The debug lock: [lockedInstance] as the default instance, with no other instance allowed. */
    fun managed(): ManagedConfig? = lockedInstance?.let {
        ManagedConfig(defaultInstance = it, pinnedManifestKey = null, otherInstancesAllowed = false)
    }

    companion object {
        const val INSTANCE = "debug.instance"
        const val PAIRING_CODE = "debug.pairing_code"
        const val LOCKED_INSTANCE = "debug.locked_instance"
        const val APP_VERSION = "debug.app_version"
        const val PATH = "debug.path"
        const val PATH_PAIRING = "pairing"
        const val TRUST_FIRST_KEY = "debug.trust_first_key"

        /** The arguments [extra] holds, or null when it holds none. */
        fun parse(extra: (String) -> String?): LaunchArguments? {
            val arguments = LaunchArguments(
                instance = extra(INSTANCE),
                pairingCode = extra(PAIRING_CODE),
                lockedInstance = extra(LOCKED_INSTANCE),
                appVersion = extra(APP_VERSION),
                pairing = extra(PATH) == PATH_PAIRING,
                trustFirstKey = extra(TRUST_FIRST_KEY) == "true"
            )
            return arguments.takeIf { it != LaunchArguments() }
        }
    }
}

/**
 * What a debug build's launch arguments ask of the process once, however often the activity is created: sign
 * in to their instance through the shell's own steps, and trust the first manifest key when asked.
 */
fun AppHolder.startFrom(arguments: LaunchArguments?) {
    val instance = arguments?.instance ?: return
    launchSignIn(instance, arguments.pairing, arguments.pairingCode)
    if (arguments.trustFirstKey) processScope.launch { trustFirstKey(app) }
}

/**
 * Trusts the key the instance first offers, as a person would on the key-trust prompt, so a tour reaches the
 * shell. Only a debug build's launch arguments ask for it; a changed key is never trusted here.
 */
suspend fun trustFirstKey(app: App) {
    repeat(TRUST_TRIES) {
        val session = try {
            app.session()
        } catch (_: MobileException.NotSignedIn) {
            null
        }
        val trust = session?.state()?.trust
        when {
            session != null && trust is KeyTrust.Prompt -> {
                session.acceptKey()
                return
            }

            trust is KeyTrust.Trusted || trust is KeyTrust.Changed -> return

            else -> delay(TRUST_WAIT_MILLIS)
        }
    }
}

private const val TRUST_TRIES = 300
private const val TRUST_WAIT_MILLIS = 100L
