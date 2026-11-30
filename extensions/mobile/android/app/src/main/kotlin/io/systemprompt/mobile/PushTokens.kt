package io.systemprompt.mobile

/** Where a push token comes from: the provider a build links. */
interface PushTokenSource {
    /** The current FCM token, or null when the provider has none to give. */
    suspend fun token(): String?
}

/**
 * The process's token source. The reference build links no push provider (no messaging SDK is in the version
 * catalog), so it is null and the shell is told this build receives no push; a fork that adds a provider sets
 * it once in [MobileApplication.onCreate].
 */
object PushTokens {
    @Volatile
    var source: PushTokenSource? = null
}
