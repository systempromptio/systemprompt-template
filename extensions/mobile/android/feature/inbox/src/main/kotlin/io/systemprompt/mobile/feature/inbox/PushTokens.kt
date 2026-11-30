package io.systemprompt.mobile.feature.inbox

import uniffi.systemprompt_mobile.PushProvider

/** A push token the operating system gave this app, and the provider that issued it. */
data class PushToken(val provider: PushProvider, val value: String)

/**
 * Where the app obtains its push token from the operating system. The token is handed to the shared library
 * (Inbox.registerPushToken), which sends it to the instance and never hands it back.
 */
interface PushTokenSource {
    /** The current token, or null when the provider has none to give. */
    suspend fun token(): PushToken?
}

/**
 * The process's token source. The reference build links no push provider (no messaging SDK is in the version
 * catalog), so it is null and the feed says that this build cannot receive push; a fork that adds a provider
 * sets it once at start, and the instrumented tests set one that hands over a scripted token.
 */
object PushTokens {
    @Volatile
    var source: PushTokenSource? = null
}
